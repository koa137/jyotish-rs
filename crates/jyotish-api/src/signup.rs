//! `POST /v1/keys`: sign up with an email address and get a free key by
//! email.
//!
//! The answer is always the same `202`, sent before any lookup, whether the
//! address is new, known, over its limit or caught by the honeypot, so the
//! endpoint can't be used to learn who has signed up. A known address gets a
//! *pending* key that replaces its current one on first use (keeping its
//! tier), so a stranger typing your address can't break your working key.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::extract::{ConnectInfo, Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

use crate::db::Tier;
use crate::quota::{client_ip, Keys};
use crate::{error, keys, validate, AppState, Config};

const PER_ADDRESS_PER_DAY: u32 = 3;
const PER_IP_PER_DAY: u32 = 5;

/// Whether `s` has an email address's shape: one `@`, a dot in the domain,
/// no spaces, at most 254 characters.
pub(crate) fn looks_like_email(s: &str) -> bool {
    let Some((local, domain)) = s.split_once('@') else { return false };
    s.len() <= 254
        && !local.is_empty()
        && !domain.contains('@')
        && !s.chars().any(char::is_whitespace)
        && domain.split('.').count() >= 2
        && domain.split('.').all(|p| !p.is_empty())
}

pub(crate) async fn signup(State(state): State<AppState>, req: Request) -> Response {
    let peer = req.extensions().get::<ConnectInfo<SocketAddr>>().map(|c| c.0);
    let headers = req.headers().clone();
    let Ok(body) = axum::body::to_bytes(req.into_body(), state.config.max_body).await else {
        return error(StatusCode::PAYLOAD_TOO_LARGE, "The request body is too large.");
    };
    let Some(keys) = state.keys.clone() else {
        return error(StatusCode::NOT_FOUND, "No such endpoint; see /v1/options and the docs.");
    };
    let map = match validate::body(&body, &["email", "website"]) {
        Ok(m) => m,
        Err(msg) => return error(StatusCode::BAD_REQUEST, msg),
    };
    let email = map.get("email").and_then(|v| v.as_str()).unwrap_or("").trim().to_lowercase();
    if !looks_like_email(&email) {
        return error(StatusCode::BAD_REQUEST, "That doesn't look like an email address.");
    }
    let honeypot = map.get("website").and_then(|v| v.as_str()).is_some_and(|w| !w.trim().is_empty());
    if !honeypot {
        let ip = client_ip(&state.config, &headers, peer);
        let config = state.config.clone();
        // Cheap guards before any database work: a per-IP rate and a cap on
        // sign-ups in progress. Either way the answer is the same 202.
        let permit = keys.signup_tasks.clone().try_acquire_owned().ok();
        if let (Some(permit), true) = (permit, keys.signup_gate.allow(&ip, keys.clock.now())) {
            // Everything else happens after the answer, so its timing can't
            // tell a known address from a new one.
            tokio::task::spawn_blocking(move || {
                let _permit = permit;
                if let Err(e) = issue(&keys, &config, &email, &ip) {
                    tracing::error!("sign-up failed: {e}");
                }
            });
        }
    }
    (StatusCode::ACCEPTED, Json(json!({ "message": "Check your email for your API key." }))).into_response()
}

/// Apply the sign-up limits, then create and email a key.
fn issue(keys: &Arc<Keys>, config: &Config, email: &str, ip: &str) -> Result<(), String> {
    let now = keys.clock.now();
    let since = now - now.rem_euclid(86_400);
    let (ip_hash, email_hash) = (keys::hash(ip), keys::hash(email));
    if keys.db.signups_since(Some(&ip_hash), None, since)? >= PER_IP_PER_DAY
        || keys.db.signups_since(None, Some(&email_hash), since)? >= PER_ADDRESS_PER_DAY
    {
        return Ok(());
    }
    keys.db.record_signup(&ip_hash, &email_hash, now)?;
    let known = keys.db.active_key_for(email)?;
    let key = keys.db.create_key(email, Tier::Free, known.is_none(), now)?;
    let tier = known.map(|k| k.tier).unwrap_or(Tier::Free);
    keys.mailer.send(email, "Your jyotish-rs API key", &message(config, &key, tier))
}

/// The key email.
fn message(config: &Config, key: &str, tier: Tier) -> String {
    let (per_day, per_min) = match tier {
        Tier::Free => (config.free_per_day, config.free_per_min),
        Tier::Premium => (config.premium_per_day, config.premium_per_min),
    };
    format!(
        "Here is your jyotish-rs API key:\n\n    {key}\n\n\
         Send it with every request, like this:\n\n    \
         curl -H \"Authorization: Bearer {key}\" https://api.jyotish-rs.org/v1/health\n\n\
         It allows {per_day} requests a day and {per_min} a minute.\n\
         The docs: https://github.com/koa137/jyotish-rs/blob/main/docs/API.md\n\n\
         Lost it? Sign up again with this address at {}; the new key replaces \
         the old one when you first use it.\n",
        config.signup_url
    )
}

/// Sign-up POSTs one IP may make in a minute before they're ignored (still
/// answered 202): a cheap guard in front of the database work.
const POSTS_PER_IP_PER_MINUTE: u32 = 10;
/// Sign-ups processed at once; more are ignored while these finish.
pub(crate) const SIGNUP_TASKS: usize = 4;

/// Per-IP sign-up POSTs in the current minute, in memory.
#[derive(Default)]
pub(crate) struct SignupGate(std::sync::Mutex<(i64, std::collections::HashMap<String, u32>)>);

impl SignupGate {
    /// Count a sign-up POST from `ip` at `now`; false once the IP has made
    /// its quota this minute.
    pub(crate) fn allow(&self, ip: &str, now: i64) -> bool {
        let minute = now.div_euclid(60);
        let mut g = self.0.lock().unwrap_or_else(|p| p.into_inner());
        if minute > g.0 {
            *g = (minute, std::collections::HashMap::new());
        }
        let n = g.1.entry(ip.to_string()).or_insert(0);
        *n += 1;
        *n <= POSTS_PER_IP_PER_MINUTE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_up_posts_are_gated_per_ip_per_minute() {
        let gate = SignupGate::default();
        for _ in 0..10 {
            assert!(gate.allow("1.1.1.1", 600));
        }
        assert!(!gate.allow("1.1.1.1", 659));
        assert!(gate.allow("2.2.2.2", 659));
        assert!(gate.allow("1.1.1.1", 660));
    }
}
