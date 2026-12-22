//! Stripe billing: verify webhook signatures and apply subscription events to
//! the key store.

use hmac::{Hmac, Mac};
use sha2::Sha256;
use subtle::ConstantTimeEq;

/// How far a signature's timestamp may be from now, in seconds.
const TOLERANCE: i64 = 300;

/// The `v1` signature of `body` at time `t`: hex HMAC-SHA256 of `"{t}.{body}"`.
pub fn sign(secret: &str, t: i64, body: &[u8]) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC takes any key length");
    mac.update(format!("{t}.").as_bytes());
    mac.update(body);
    mac.finalize().into_bytes().iter().map(|b| format!("{b:02x}")).collect()
}

/// Check a `Stripe-Signature` header (`t=…,v1=…[,v1=…]`) for `body`: any
/// `v1` must match, compared in constant time, and `t` must be within five
/// minutes of `now`.
pub fn verify(secret: &str, header: &str, body: &[u8], now: i64) -> Result<(), String> {
    let mut t = None;
    let mut sigs = Vec::new();
    for part in header.split(',') {
        match part.trim().split_once('=') {
            Some(("t", v)) => t = v.parse::<i64>().ok(),
            Some(("v1", v)) => sigs.push(v.to_string()),
            _ => {}
        }
    }
    let t = t.ok_or("The Stripe-Signature header has no timestamp.")?;
    if sigs.is_empty() {
        return Err("The Stripe-Signature header has no v1 signature.".into());
    }
    if (now - t).abs() > TOLERANCE {
        return Err("The Stripe signature's timestamp is too far from now.".into());
    }
    let expected = sign(secret, t, body);
    if sigs.iter().any(|s| s.as_bytes().ct_eq(expected.as_bytes()).into()) {
        Ok(())
    } else {
        Err("The Stripe signature doesn't match.".into())
    }
}

/// `POST /v1/billing/stripe`: verify the delivery, record the event once,
/// and apply it. Answers 200 once handled (an event that can't be applied is
/// logged, not retried), 400 for a bad signature or body, 404 when billing
/// isn't configured.
pub(crate) async fn webhook(
    axum::extract::State(state): axum::extract::State<crate::AppState>,
    req: axum::extract::Request,
) -> axum::response::Response {
    use axum::http::StatusCode;
    use axum::response::IntoResponse;
    let (Some(keys), Some(secret)) = (state.keys.clone(), state.config.stripe_webhook_secret.clone()) else {
        return crate::error(StatusCode::NOT_FOUND, "No such endpoint; see /v1/options and the docs.");
    };
    let signature = req.headers().get("stripe-signature").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let Ok(body) = axum::body::to_bytes(req.into_body(), state.config.max_body).await else {
        return crate::error(StatusCode::PAYLOAD_TOO_LARGE, "The request body is too large.");
    };
    let now = keys.clock.now();
    if let Err(msg) = verify(&secret, &signature, &body, now) {
        return crate::error(StatusCode::BAD_REQUEST, msg);
    }
    let Ok(event) = serde_json::from_slice::<serde_json::Value>(&body) else {
        return crate::error(StatusCode::BAD_REQUEST, "The event isn't valid JSON.");
    };
    let Some(id) = event["id"].as_str().map(String::from) else {
        return crate::error(StatusCode::BAD_REQUEST, "The event has no id.");
    };
    let config = state.config.clone();
    let done = tokio::task::spawn_blocking(move || -> Result<(), String> {
        if !keys.db.record_event(&id, now)? {
            return Ok(());
        }
        // A failure un-records the event and answers 500, so Stripe retries.
        apply(&keys, &config, &event).inspect_err(|_| {
            if let Err(e) = keys.db.forget_event(&id) {
                tracing::error!("un-recording a failed billing event: {e}");
            }
        })
    })
    .await;
    match done {
        Ok(Ok(())) => axum::Json(serde_json::json!({ "received": true })).into_response(),
        Ok(Err(e)) => {
            tracing::error!("billing event failed (Stripe will retry): {e}");
            crate::error(StatusCode::INTERNAL_SERVER_ERROR, "The event couldn't be applied; please retry.")
        }
        Err(e) => {
            tracing::error!("billing event panicked: {e}");
            crate::error(StatusCode::INTERNAL_SERVER_ERROR, "The event couldn't be applied; please retry.")
        }
    }
}

/// Apply one Stripe event to the key store, emailing the customer about any
/// change. Premium+ keys are never changed.
pub(crate) fn apply(
    keys: &crate::quota::Keys,
    config: &crate::Config,
    event: &serde_json::Value,
) -> Result<(), String> {
    let created = event["created"].as_i64().unwrap_or(0);
    let obj = &event["data"]["object"];
    let s = |v: &serde_json::Value| v.as_str().unwrap_or("").to_string();
    match event["type"].as_str().unwrap_or("") {
        "checkout.session.completed" => {
            let email = obj["customer_details"]["email"]
                .as_str()
                .or(obj["customer_email"].as_str())
                .unwrap_or("")
                .trim()
                .to_lowercase();
            let sub = s(&obj["subscription"]);
            if obj["mode"] != "subscription" || sub.is_empty() || !crate::signup::looks_like_email(&email) {
                return Ok(());
            }
            if keys.db.upsert_subscription(&sub, &s(&obj["customer"]), &email, "active", created)? {
                to_premium(keys, config, &email)?;
            }
        }
        kind @ ("customer.subscription.updated" | "customer.subscription.deleted") => {
            let sub = s(&obj["id"]);
            let status = if kind.ends_with("deleted") { "canceled".to_string() } else { s(&obj["status"]) };
            let Some((email, _, _)) = keys.db.subscription(&sub)? else {
                tracing::warn!("billing event for an unknown subscription {sub}");
                return Ok(());
            };
            if !keys.db.upsert_subscription(&sub, &s(&obj["customer"]), &email, &status, created)? {
                return Ok(());
            }
            match status.as_str() {
                "active" | "trialing" => to_premium(keys, config, &email)?,
                // Another subscription still paid (say, monthly switched to
                // yearly) keeps premium.
                "canceled" | "unpaid" | "incomplete_expired"
                    if !keys.db.has_live_subscription(&email, &sub)? =>
                {
                    to_free(keys, config, &email)?
                }
                _ => {}
            }
        }
        _ => {}
    }
    Ok(())
}

fn manage(config: &crate::Config) -> String {
    if config.billing_portal_url.is_empty() {
        String::new()
    } else {
        format!("\nManage or cancel your subscription: {}\n", config.billing_portal_url)
    }
}

/// Make the address's key premium, or create and email a premium key.
fn to_premium(keys: &crate::quota::Keys, config: &crate::Config, email: &str) -> Result<(), String> {
    use crate::db::Tier;
    let limits =
        format!("It allows {} requests a day and {} a minute.", config.premium_per_day, config.premium_per_min);
    match keys.db.active_key_for(email)? {
        Some(k) if k.tier != Tier::Free => Ok(()),
        Some(k) => {
            keys.db.set_tier(&k.prefix, Tier::Premium, None)?;
            keys.mailer.send(
                email,
                "Your jyotish-rs API key is now premium",
                &format!(
                    "Thanks for subscribing! Your key {}… is now premium. {limits}\n{}",
                    k.prefix,
                    manage(config)
                ),
            )
        }
        None => {
            let key = keys.db.create_key(email, Tier::Premium, true, keys.clock.now())?;
            // If the email can't be sent, the key was never seen: revoke it, so
            // Stripe's retry creates and sends a fresh one.
            let revoke = |e: String| {
                let _ = keys.db.revoke(&crate::keys::prefix(&key), keys.clock.now());
                e
            };
            keys.mailer
                .send(
                    email,
                    "Your jyotish-rs premium API key",
                    &format!(
                        "Thanks for subscribing! Here is your premium jyotish-rs API key:\n\n    {key}\n\n\
                     Send it with every request as: Authorization: Bearer {key}\n{limits}\n\
                     The docs: https://github.com/koa137/jyotish-rs/blob/main/docs/API.md\n{}",
                        manage(config)
                    ),
                )
                .map_err(revoke)
        }
    }
}

/// Put the address's premium key back on the free limits.
fn to_free(keys: &crate::quota::Keys, config: &crate::Config, email: &str) -> Result<(), String> {
    use crate::db::Tier;
    match keys.db.active_key_for(email)? {
        Some(k) if k.tier == Tier::Premium => {
            keys.db.set_tier(&k.prefix, Tier::Free, None)?;
            keys.mailer.send(
                email,
                "Your jyotish-rs subscription has ended",
                &format!(
                    "Your premium subscription has ended, so your key {}… is back on the free limits \
                     ({} requests a day). You can subscribe again at {} any time.\n",
                    k.prefix, config.free_per_day, config.signup_url
                ),
            )
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "whsec_test";
    const BODY: &[u8] = br#"{"id":"evt_1"}"#;

    fn header(t: i64, body: &[u8]) -> String {
        format!("t={t},v1={}", sign(SECRET, t, body))
    }

    #[test]
    fn a_valid_signature_is_accepted() {
        assert!(verify(SECRET, &header(1000, BODY), BODY, 1000).is_ok());
        assert!(verify("whsec_other", &header(1000, BODY), BODY, 1000).is_err());
    }

    #[test]
    fn tampered_body_is_rejected() {
        assert!(verify(SECRET, &header(1000, BODY), br#"{"id":"evt_2"}"#, 1000).is_err());
    }

    #[test]
    fn any_v1_signature_may_match() {
        let h = format!("t=1000,v1={},v1={}", "00".repeat(32), sign(SECRET, 1000, BODY));
        assert!(verify(SECRET, &h, BODY, 1000).is_ok());
        let h = format!("t=1000,v0=abc,v1={}", sign(SECRET, 1000, BODY));
        assert!(verify(SECRET, &h, BODY, 1000).is_ok());
    }

    #[test]
    fn stale_or_future_timestamps_are_rejected() {
        assert!(verify(SECRET, &header(1000, BODY), BODY, 1301).is_err());
        assert!(verify(SECRET, &header(1301, BODY), BODY, 1000).is_err());
        assert!(verify(SECRET, &header(1000, BODY), BODY, 1300).is_ok());
    }

    #[test]
    fn missing_or_malformed_headers_are_rejected() {
        for h in ["", "v1=abcd", "t=1000", "t=x,v1=00", "t=1000,v1=zz"] {
            assert!(verify(SECRET, h, BODY, 1000).is_err(), "{h}");
        }
    }
}
