//! The jyotish-rs web API: the desktop app's calculations as JSON endpoints.
//!
//! Every calculation endpoint runs the same `jyotish-service` function the
//! app runs, so the two always agree. Requests are validated strictly here (a
//! misspelt option is a 400, where the app's own input is trusted), and each
//! calculation runs on a blocking thread behind a concurrency cap and timeout.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::extract::{DefaultBodyLimit, Request};
use axum::http::{header, HeaderName, HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use serde::Serialize;
use serde_json::json;
use tokio::sync::Semaphore;
use tower_http::cors::{Any, CorsLayer};

pub mod admin;
pub mod billing;
pub mod db;
pub mod keys;
pub mod mail;
mod quota;
mod routes;
mod signup;
pub mod validate;

/// Where the server's source code is (AGPL §13).
pub const SOURCE_URL: &str = "https://github.com/koa137/jyotish-rs";

/// Server settings, from the environment (see [`Config::from_env`]).
#[derive(Clone, Debug)]
pub struct Config {
    /// The Swiss Ephemeris `.se1` directory; without it, the built-in Moshier
    /// ephemeris is used.
    pub ephe_path: Option<String>,
    /// Largest request body, in bytes.
    pub max_body: usize,
    /// How long a request may take before it gets a 503.
    pub timeout: Duration,
    /// Longest ephemeris search, in years.
    pub max_search_years: u32,
    /// Calculations running at once.
    pub max_concurrent: usize,
    /// Requests allowed to wait for a calculation slot; beyond this, 503.
    pub max_queue: usize,
    /// Require API keys and enforce quotas (the hosted server). Off by
    /// default, so a self-hosted server needs no keys or database.
    pub require_keys: bool,
    /// The key database (SQLite file).
    pub db_path: String,
    /// Requests per UTC day without a key, per client IP.
    pub anon_per_day: u32,
    pub free_per_day: u32,
    pub free_per_min: u32,
    pub premium_per_day: u32,
    pub premium_per_min: u32,
    /// A request header holding the real client IP, trusted only when set
    /// (e.g. `CF-Connecting-IP` behind Cloudflare).
    pub trust_proxy_header: Option<String>,
    /// Where people get a free key (named in the no-key limit message).
    pub signup_url: String,
    /// The From address of key emails.
    pub email_from: String,
    /// Resend's API key; without it, key emails are printed to stdout.
    pub resend_api_key: Option<String>,
    /// Stripe's webhook signing secret; without it there's no billing webhook.
    pub stripe_webhook_secret: Option<String>,
    /// Stripe's customer-portal login link, given in billing emails.
    pub billing_portal_url: String,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            ephe_path: None,
            max_body: 64 * 1024,
            timeout: Duration::from_secs(10),
            max_search_years: 10,
            max_concurrent: 4,
            max_queue: 32,
            require_keys: false,
            db_path: "jyotish-api.db".into(),
            anon_per_day: 5,
            free_per_day: 1000,
            free_per_min: 60,
            premium_per_day: 50_000,
            premium_per_min: 600,
            trust_proxy_header: None,
            signup_url: "https://jyotish-rs.org/api".into(),
            email_from: "jyotish-rs API <api@jyotish-rs.org>".into(),
            resend_api_key: None,
            stripe_webhook_secret: None,
            billing_portal_url: String::new(),
        }
    }
}

impl Config {
    /// Read `JYOTISH_EPHE_PATH`, `JYOTISH_MAX_BODY`, `JYOTISH_TIMEOUT_SECS`,
    /// `JYOTISH_MAX_SEARCH_YEARS`, `JYOTISH_MAX_CONCURRENT` and
    /// `JYOTISH_MAX_QUEUE`, and for keys `JYOTISH_REQUIRE_KEYS`, `JYOTISH_DB`,
    /// `JYOTISH_ANON_PER_DAY`, `JYOTISH_FREE_PER_DAY`, `JYOTISH_FREE_PER_MIN`,
    /// `JYOTISH_PREMIUM_PER_DAY`, `JYOTISH_PREMIUM_PER_MIN`,
    /// `JYOTISH_TRUST_PROXY_HEADER`, `JYOTISH_SIGNUP_URL`, `JYOTISH_EMAIL_FROM`
    /// and `RESEND_API_KEY`; anything absent or unparsable keeps its default.
    pub fn from_env() -> Self {
        fn var<T: std::str::FromStr>(name: &str) -> Option<T> {
            std::env::var(name).ok()?.trim().parse().ok()
        }
        fn text(name: &str) -> Option<String> {
            std::env::var(name).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
        }
        let d = Config::default();
        Config {
            ephe_path: std::env::var("JYOTISH_EPHE_PATH").ok().filter(|s| !s.is_empty()),
            max_body: var("JYOTISH_MAX_BODY").unwrap_or(d.max_body),
            timeout: var("JYOTISH_TIMEOUT_SECS").map(Duration::from_secs).unwrap_or(d.timeout),
            max_search_years: var("JYOTISH_MAX_SEARCH_YEARS").unwrap_or(d.max_search_years),
            max_concurrent: var::<usize>("JYOTISH_MAX_CONCURRENT").unwrap_or(d.max_concurrent).max(1),
            max_queue: var("JYOTISH_MAX_QUEUE").unwrap_or(d.max_queue),
            require_keys: std::env::var("JYOTISH_REQUIRE_KEYS")
                .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes")),
            db_path: text("JYOTISH_DB").unwrap_or(d.db_path),
            anon_per_day: var("JYOTISH_ANON_PER_DAY").unwrap_or(d.anon_per_day),
            free_per_day: var("JYOTISH_FREE_PER_DAY").unwrap_or(d.free_per_day),
            free_per_min: var("JYOTISH_FREE_PER_MIN").unwrap_or(d.free_per_min),
            premium_per_day: var("JYOTISH_PREMIUM_PER_DAY").unwrap_or(d.premium_per_day),
            premium_per_min: var("JYOTISH_PREMIUM_PER_MIN").unwrap_or(d.premium_per_min),
            trust_proxy_header: text("JYOTISH_TRUST_PROXY_HEADER"),
            signup_url: text("JYOTISH_SIGNUP_URL").unwrap_or(d.signup_url),
            email_from: text("JYOTISH_EMAIL_FROM").unwrap_or(d.email_from),
            resend_api_key: text("RESEND_API_KEY"),
            stripe_webhook_secret: text("STRIPE_WEBHOOK_SECRET"),
            billing_portal_url: text("JYOTISH_BILLING_PORTAL_URL").unwrap_or(d.billing_portal_url),
        }
    }
}

/// The current time, in Unix seconds (a seam so tests can move time).
pub trait Clock: Send + Sync {
    fn now(&self) -> i64;
}

/// The system clock.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> i64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
    }
}

/// Shared server state: the config, the calculation slots, and (when keys
/// are required) the key store and quota counters.
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    slots: Arc<Semaphore>,
    waiting: Arc<AtomicUsize>,
    pub(crate) keys: Option<Arc<quota::Keys>>,
}

impl AppState {
    pub fn new(config: Config) -> Self {
        AppState {
            slots: Arc::new(Semaphore::new(config.max_concurrent)),
            waiting: Arc::new(AtomicUsize::new(0)),
            config: Arc::new(config),
            keys: None,
        }
    }
}

/// A JSON error response: `{"error": message}`.
pub fn error(status: StatusCode, message: impl Into<String>) -> Response {
    (status, Json(json!({ "error": message.into() }))).into_response()
}

/// The server is busy: 503 with `Retry-After`.
fn busy(message: &str) -> Response {
    let mut res = error(StatusCode::SERVICE_UNAVAILABLE, message);
    res.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from_static("1"));
    res
}

/// A place in the queue for a calculation slot, given back when dropped —
/// including when the client disconnects and its request future is dropped.
struct QueuePlace(Arc<AtomicUsize>);

impl Drop for QueuePlace {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Run one calculation: wait for a slot (or 503 straight away if too many
/// are already waiting), run `f` on a blocking thread, and answer 200 with
/// its result, 400 with its error message, 500 if it panicked, or 503 if the
/// wait and the calculation together outlast the timeout. A timed-out
/// calculation still finishes in the background and keeps its slot until it
/// does, so runaway work can't pile up.
pub async fn run_calc<T, F>(state: &AppState, f: F) -> Response
where
    T: Serialize + Send + 'static,
    F: FnOnce() -> Result<T, String> + Send + 'static,
{
    let deadline = tokio::time::Instant::now() + state.config.timeout;
    let permit = match state.slots.clone().try_acquire_owned() {
        Ok(p) => p,
        Err(_) => {
            if state.waiting.fetch_add(1, Ordering::SeqCst) >= state.config.max_queue {
                state.waiting.fetch_sub(1, Ordering::SeqCst);
                return busy("The server is busy; try again shortly.");
            }
            let _place = QueuePlace(state.waiting.clone());
            match tokio::time::timeout_at(deadline, state.slots.clone().acquire_owned()).await {
                Ok(Ok(p)) => p,
                _ => return busy("The server is busy; try again shortly."),
            }
        }
    };
    let task = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))
    });
    match tokio::time::timeout_at(deadline, task).await {
        Err(_) => busy("The calculation took too long."),
        Ok(Err(_)) | Ok(Ok(Err(_))) => {
            tracing::error!("calculation panicked");
            error(StatusCode::INTERNAL_SERVER_ERROR, "Internal error in the calculation.")
        }
        Ok(Ok(Ok(Err(msg)))) => error(StatusCode::BAD_REQUEST, msg),
        Ok(Ok(Ok(Ok(value)))) => Json(value).into_response(),
    }
}

/// Finish every response: link the source, and turn the framework's own
/// plain-text errors (a bad query string, an oversize body, a wrong method)
/// into the API's `{"error": ...}` JSON.
async fn finish(req: Request, next: Next) -> Response {
    let res = next.run(req).await;
    let is_json = res
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("application/json"));
    let mut res = if (res.status().is_client_error() || res.status().is_server_error()) && !is_json {
        let status = res.status();
        let text = axum::body::to_bytes(res.into_body(), 64 * 1024).await.unwrap_or_default();
        let text = String::from_utf8_lossy(&text).trim().to_string();
        let text = if text.is_empty() { status.canonical_reason().unwrap_or("Error").to_string() } else { text };
        error(status, text)
    } else {
        res
    };
    res.headers_mut().insert(
        header::LINK,
        HeaderValue::from_str(&format!("<{SOURCE_URL}>; rel=\"source\"")).expect("a valid header"),
    );
    res
}

/// One log line per request: method, path, status and duration. Never the
/// body (it holds people's birth details) or the query string.
async fn log_request(req: Request, next: Next) -> Response {
    let (method, path) = (req.method().clone(), req.uri().path().to_string());
    let start = Instant::now();
    let res = next.run(req).await;
    let key = res.extensions().get::<quota::KeyPrefix>().map(|k| format!(" key={}", k.0)).unwrap_or_default();
    tracing::info!("{method} {path} {} {:.1}ms{key}", res.status().as_u16(), start.elapsed().as_secs_f64() * 1e3);
    res
}

/// Problems with the configuration worth logging at startup.
pub fn startup_warnings(config: &Config) -> Vec<String> {
    let mut w = Vec::new();
    if config.require_keys && config.resend_api_key.is_none() {
        w.push(
            "Keys are required but RESEND_API_KEY isn't set: key emails (with their addresses and keys) \
             are printed to stdout instead of sent."
                .to_string(),
        );
    }
    w
}

/// The API router. With `require_keys`, it opens the key database at
/// `db_path` (exiting if it can't) and emails keys through Resend, or prints
/// them without `RESEND_API_KEY`.
pub fn app(config: Config) -> Router {
    let (db, mailer): (Option<Arc<db::Db>>, Arc<dyn mail::Mailer>) = if config.require_keys {
        let db = db::Db::open(&config.db_path)
            .unwrap_or_else(|e| panic!("can't open the key database {}: {e}", config.db_path));
        (Some(Arc::new(db)), mail::from_config(&config))
    } else {
        (None, Arc::new(mail::StdoutMailer))
    };
    app_with(config, db, Arc::new(SystemClock), mailer)
}

/// The API router with an explicit key store, clock and mailer (for tests).
/// The key store is used only when `config.require_keys` is set.
pub fn app_with(
    config: Config,
    db: Option<Arc<db::Db>>,
    clock: Arc<dyn Clock>,
    mailer: Arc<dyn mail::Mailer>,
) -> Router {
    let max_body = config.max_body;
    let mut state = AppState::new(config);
    if state.config.require_keys {
        let db = db.expect("a key database when keys are required");
        state.keys = Some(Arc::new(quota::Keys::new(db, clock, mailer)));
    }
    routes::router()
        .fallback(|| async { error(StatusCode::NOT_FOUND, "No such endpoint; see /v1/options and the docs.") })
        .method_not_allowed_fallback(|| async {
            error(StatusCode::METHOD_NOT_ALLOWED, "Wrong method for this endpoint (calculations are POST).")
        })
        // Only matched routes are counted: a stray path (a browser's favicon,
        // a scanner's /.env) or a wrong method never uses up a quota.
        .route_layer(middleware::from_fn_with_state(state.clone(), quota::check))
        .with_state(state)
        .layer(DefaultBodyLimit::max(max_body))
        .layer(middleware::from_fn(finish))
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                // `*` doesn't cover Authorization, so name it; and let browser
                // apps read their remaining quota.
                .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION])
                .expose_headers([
                    header::RETRY_AFTER,
                    HeaderName::from_static("x-ratelimit-limit"),
                    HeaderName::from_static("x-ratelimit-remaining"),
                    HeaderName::from_static("x-ratelimit-reset"),
                ]),
        )
        .layer(middleware::from_fn(log_request))
}
