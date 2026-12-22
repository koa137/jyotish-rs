//! Who is calling, and whether they still have requests left today.
//!
//! With keys required, every request except health, options and sign-up is
//! counted: by API key (`Authorization: Bearer jrs_…`), per address, against
//! its tier's daily limit (persisted) and per-minute limit (in memory); or,
//! without a key, by client IP against a small daily allowance (in memory, so
//! IPs are never stored). Refused requests (401, 429) aren't counted.

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};

use axum::extract::{ConnectInfo, Request, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::middleware::Next;
use axum::response::Response;

use crate::db::{Db, KeyRow, Tier, ANONYMOUS};
use crate::mail::Mailer;
use crate::{error, keys, AppState, Clock, Config};

/// The key store and the in-memory counters.
pub(crate) struct Keys {
    pub(crate) db: Arc<Db>,
    pub(crate) clock: Arc<dyn Clock>,
    pub(crate) mailer: Arc<dyn Mailer>,
    /// Today's no-key requests per client IP: (day, counts).
    anon: Mutex<(String, HashMap<String, u32>)>,
    /// Per-minute counts per key id: (minute, count).
    minute: Mutex<HashMap<i64, (i64, u32)>>,
    /// The last day the store was pruned.
    pruned: Mutex<String>,
    /// Per-IP sign-up POSTs this minute.
    pub(crate) signup_gate: crate::signup::SignupGate,
    /// Sign-ups being processed.
    pub(crate) signup_tasks: Arc<tokio::sync::Semaphore>,
}

impl Keys {
    pub(crate) fn new(db: Arc<Db>, clock: Arc<dyn Clock>, mailer: Arc<dyn Mailer>) -> Self {
        Keys {
            db,
            clock,
            mailer,
            anon: Mutex::new((String::new(), HashMap::new())),
            minute: Mutex::new(HashMap::new()),
            pruned: Mutex::new(String::new()),
            signup_gate: Default::default(),
            signup_tasks: Arc::new(tokio::sync::Semaphore::new(crate::signup::SIGNUP_TASKS)),
        }
    }
}

/// The calling key's display prefix, for the request log.
#[derive(Clone)]
pub(crate) struct KeyPrefix(pub String);

/// The UTC day (`YYYY-MM-DD`) of Unix time `now`.
pub(crate) fn day_of(now: i64) -> String {
    chrono::DateTime::from_timestamp(now, 0).map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default()
}

/// Seconds from `now` to the next UTC midnight.
fn to_midnight(now: i64) -> i64 {
    86_400 - now.rem_euclid(86_400)
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

/// The client's IP: the trusted proxy header when configured and present,
/// else the connection's peer, IPv6 grouped by /64.
pub(crate) fn client_ip(config: &Config, headers: &HeaderMap, peer: Option<SocketAddr>) -> String {
    let from_header = config
        .trust_proxy_header
        .as_deref()
        .and_then(|h| headers.get(h))
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .and_then(|v| v.trim().parse::<IpAddr>().ok());
    match from_header.or(peer.map(|p| p.ip())) {
        Some(IpAddr::V6(v6)) => {
            let s = v6.segments();
            format!("{:x}:{:x}:{:x}:{:x}::/64", s[0], s[1], s[2], s[3])
        }
        Some(ip) => ip.to_string(),
        None => "0.0.0.0".into(),
    }
}

/// Paths that are never counted (the root only redirects).
fn exempt(path: &str) -> bool {
    matches!(path, "/" | "/v1/health" | "/v1/options" | "/v1/keys" | "/v1/billing/stripe")
}

fn too_many(message: String, retry_after: i64) -> Response {
    let mut res = error(StatusCode::TOO_MANY_REQUESTS, message);
    res.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from(retry_after.max(1)));
    res
}

/// A key's (per day, per minute) limits: its tier's, or a premium+ key's
/// own (falling back to premium's if it somehow has none).
pub(crate) fn limits(config: &Config, tier: Tier, own: Option<(u32, u32)>) -> (u32, u32) {
    match (tier, own) {
        (Tier::PremiumPlus, Some(l)) => l,
        (Tier::Free, _) => (config.free_per_day, config.free_per_min),
        (Tier::Premium | Tier::PremiumPlus, _) => (config.premium_per_day, config.premium_per_min),
    }
}

fn internal(e: String) -> Response {
    tracing::error!("key store: {e}");
    error(StatusCode::INTERNAL_SERVER_ERROR, "Internal error checking the API key.")
}

/// The quota middleware.
pub(crate) async fn check(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let Some(keys) = state.keys.clone() else { return next.run(req).await };
    // Exempt paths, and wrong methods (answered 405 without running), aren't
    // counted. City search is the only counted GET; every other counted
    // endpoint is POST.
    let path = req.uri().path();
    let right_method =
        if path == "/v1/cities" { req.method() == Method::GET } else { req.method() == Method::POST };
    if exempt(path) || !right_method {
        return next.run(req).await;
    }
    let config = &state.config;
    let now = keys.clock.now();
    let day = day_of(now);
    let reset = to_midnight(now);
    {
        let mut pruned = lock(&keys.pruned);
        if *pruned != day {
            let db = keys.db.clone();
            tokio::task::spawn_blocking(move || {
                if let Err(e) = db.prune(now) {
                    tracing::error!("pruning the key store: {e}");
                }
            });
            *pruned = day.clone();
        }
    }

    let auth = req.headers().get(header::AUTHORIZATION).map(|v| v.to_str().unwrap_or("").trim().to_string());
    let (limit, count, prefix) = match auth {
        Some(auth) => {
            let token = match auth.split_once(' ') {
                Some((scheme, rest)) if scheme.eq_ignore_ascii_case("bearer") => rest.trim(),
                _ => auth.as_str(),
            };
            // The key store does disk I/O: keep it off the async workers.
            let (k, c, t, d) = (keys.clone(), state.config.clone(), token.to_string(), day.clone());
            match tokio::task::spawn_blocking(move || keyed(&k, &c, &t, now, &d)).await {
                Ok(Ok(Ok(v))) => v,
                Ok(Ok(Err(refusal))) => return refusal,
                Ok(Err(e)) => return internal(e),
                Err(e) => return internal(e.to_string()),
            }
        }
        None => {
            let peer = req.extensions().get::<ConnectInfo<SocketAddr>>().map(|c| c.0);
            let ip = client_ip(config, req.headers(), peer);
            let count = {
                let mut anon = lock(&keys.anon);
                if anon.0 != day {
                    *anon = (day.clone(), HashMap::new());
                }
                let n = anon.1.entry(ip).or_insert(0);
                if *n >= config.anon_per_day {
                    return too_many(
                        format!(
                            "Free limit reached ({} requests a day without a key). Get a free API key at {}.",
                            config.anon_per_day, config.signup_url
                        ),
                        reset,
                    );
                }
                *n += 1;
                *n
            };
            let (db, d) = (keys.db.clone(), day.clone());
            tokio::task::spawn_blocking(move || {
                if let Err(e) = db.take(ANONYMOUS, &d, u32::MAX) {
                    tracing::error!("counting anonymous usage: {e}");
                }
            });
            (config.anon_per_day, count, None)
        }
    };

    let mut res = next.run(req).await;
    let h = res.headers_mut();
    h.insert("x-ratelimit-limit", HeaderValue::from(limit));
    h.insert("x-ratelimit-remaining", HeaderValue::from(limit.saturating_sub(count)));
    h.insert("x-ratelimit-reset", HeaderValue::from(reset));
    if let Some(p) = prefix {
        res.extensions_mut().insert(KeyPrefix(p));
    }
    res
}

/// Check and count a keyed request: `(daily limit, today's count, prefix)`,
/// or the refusal to send.
#[allow(clippy::type_complexity)]
fn keyed(
    keys: &Keys,
    config: &Config,
    token: &str,
    now: i64,
    day: &str,
) -> Result<Result<(u32, u32, Option<String>), Response>, String> {
    let unknown = || Ok(Err(error(StatusCode::UNAUTHORIZED, "Unknown or revoked API key.")));
    if !keys::looks_like_key(token) {
        return unknown();
    }
    let Some(mut row): Option<KeyRow> = keys.db.find(token)? else { return unknown() };
    if row.revoked_at.is_some() {
        return unknown();
    }
    if row.activated_at.is_none() {
        keys.db.activate(row.id, now)?;
        row = keys.db.find(token)?.ok_or("the key vanished while activating")?;
    }
    let (per_day, per_min) = limits(config, row.tier, row.limits);
    let minute = now.div_euclid(60);
    {
        let mut m = lock(&keys.minute);
        let entry = m.entry(row.id).or_insert((minute, 0));
        if entry.0 != minute {
            *entry = (minute, 0);
        }
        if entry.1 >= per_min {
            return Ok(Err(too_many(
                format!("Rate limit reached ({per_min} requests a minute for this key)."),
                60 - now.rem_euclid(60),
            )));
        }
        entry.1 += 1;
    }
    match keys.db.take(&row.email, day, per_day)? {
        Some(count) => Ok(Ok((per_day, count, Some(row.prefix)))),
        None => {
            // Refused requests don't count toward the minute either.
            if let Some(entry) = lock(&keys.minute).get_mut(&row.id) {
                entry.1 = entry.1.saturating_sub(1);
            }
            Ok(Err(too_many(
                format!("Daily limit reached ({per_day} requests a day for this key); it resets at 00:00 UTC."),
                to_midnight(now),
            )))
        }
    }
}
