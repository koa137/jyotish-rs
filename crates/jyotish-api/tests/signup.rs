//! Sign-up: emailed keys, replacement keys, and what it never reveals.

mod common;

use axum::body::Body;
use axum::http::{Request, Response};
use common::*;
use http_body_util::BodyExt;
use jyotish_api::db::{Db, Tier};
use jyotish_api::mail::CaptureMailer;
use jyotish_api::{app_with, Clock, Config};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;
use std::time::Duration;

const NOON: i64 = 1_797_854_400;

struct FixedClock(AtomicI64);
impl Clock for FixedClock {
    fn now(&self) -> i64 {
        self.0.load(Ordering::SeqCst)
    }
}

struct Harness {
    app: axum::Router,
    db: Arc<Db>,
    mail: Arc<CaptureMailer>,
}

fn harness() -> Harness {
    let db = Arc::new(Db::open_in_memory().unwrap());
    let mail = Arc::new(CaptureMailer::default());
    let config = Config { require_keys: true, trust_proxy_header: Some("x-test-ip".into()), ..Config::default() };
    let app = app_with(config, Some(db.clone()), Arc::new(FixedClock(AtomicI64::new(NOON))), mail.clone());
    Harness { app, db, mail }
}

fn signup(body: Value, ip: &str) -> Request<Body> {
    let mut req = post("/v1/keys", &body);
    req.headers_mut().insert("x-test-ip", ip.parse().unwrap());
    req
}

fn chart(key: &str) -> Request<Body> {
    let mut req = post("/v1/chart", &json!({ "birth": einstein() }));
    req.headers_mut().insert("authorization", format!("Bearer {key}").parse().unwrap());
    req
}

async fn go(h: &Harness, req: Request<Body>) -> Response<Body> {
    tower::ServiceExt::oneshot(h.app.clone(), req).await.unwrap()
}

/// Wait (briefly) for the n-th email; sending happens in the background.
async fn nth_mail(h: &Harness, n: usize) -> Option<(String, String, String)> {
    for _ in 0..100 {
        if let Some(m) = h.mail.0.lock().unwrap().get(n - 1).cloned() {
            return Some(m);
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    None
}

/// No n-th email arrives within a short wait.
async fn no_nth_mail(h: &Harness, n: usize) {
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(h.mail.0.lock().unwrap().len() < n, "an email was sent");
}

fn key_in(body: &str) -> String {
    body.split_whitespace().find(|w| jyotish_api::keys::looks_like_key(w)).expect("a key in the email").to_string()
}

#[tokio::test]
async fn signup_emails_a_working_key() {
    let h = harness();
    let res = go(&h, signup(json!({ "email": " A@Example.com " }), "1.1.1.1")).await;
    assert_eq!(res.status(), 202);
    let (to, subject, body) = nth_mail(&h, 1).await.unwrap();
    assert_eq!(to, "a@example.com");
    assert!(subject.contains("API key"));
    assert!(body.contains("Authorization: Bearer") && body.contains("docs/API.md"), "{body}");
    let key = key_in(&body);
    let res = go(&h, chart(&key)).await;
    assert_eq!(res.status(), 200);
    assert_eq!(res.headers()["x-ratelimit-limit"], "1000");
}

#[tokio::test]
async fn pending_key_activates_and_inherits_tier_and_count() {
    let h = harness();
    let old = h.db.create_key("a@example.com", Tier::Premium, true, NOON).unwrap();
    for _ in 0..2 {
        assert_eq!(go(&h, chart(&old)).await.status(), 200);
    }
    assert_eq!(go(&h, signup(json!({ "email": "a@example.com" }), "1.1.1.1")).await.status(), 202);
    let new = key_in(&nth_mail(&h, 1).await.unwrap().2);
    // The old key keeps working until the new one is used.
    assert_eq!(go(&h, chart(&old)).await.status(), 200);
    let res = go(&h, chart(&new)).await;
    assert_eq!(res.status(), 200);
    assert_eq!(res.headers()["x-ratelimit-limit"], "50000");
    assert_eq!(res.headers()["x-ratelimit-remaining"], (50_000 - 4).to_string().as_str());
    assert_eq!(go(&h, chart(&old)).await.status(), 401);
}

#[tokio::test]
async fn signup_response_is_identical_for_new_and_known_addresses() {
    let h = harness();
    h.db.create_key("known@example.com", Tier::Free, true, NOON).unwrap();
    let mut seen = Vec::new();
    for email in ["known@example.com", "new@example.com"] {
        let res = go(&h, signup(json!({ "email": email }), "1.1.1.1")).await;
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        seen.push((status, bytes));
    }
    assert_eq!(seen[0], seen[1]);
}

#[tokio::test]
async fn signup_limits_and_honeypot_hold() {
    let h = harness();
    for _ in 0..3 {
        assert_eq!(go(&h, signup(json!({ "email": "a@example.com" }), "1.1.1.1")).await.status(), 202);
    }
    assert!(nth_mail(&h, 3).await.is_some());
    assert_eq!(go(&h, signup(json!({ "email": "a@example.com" }), "1.1.1.1")).await.status(), 202);
    no_nth_mail(&h, 4).await;

    // Five sign-ups from one IP (two more here, after the three above), then none.
    for e in ["b@example.com", "c@example.com"] {
        go(&h, signup(json!({ "email": e }), "1.1.1.1")).await;
    }
    assert!(nth_mail(&h, 5).await.is_some());
    assert_eq!(go(&h, signup(json!({ "email": "d@example.com" }), "1.1.1.1")).await.status(), 202);
    no_nth_mail(&h, 6).await;

    let res = go(&h, signup(json!({ "email": "e@example.com", "website": "spam" }), "2.2.2.2")).await;
    assert_eq!(res.status(), 202);
    no_nth_mail(&h, 6).await;
}

#[tokio::test]
async fn bad_signup_bodies_are_400() {
    let h = harness();
    for body in [
        json!({ "email": "not-an-email" }),
        json!({ "email": "a@b" }),
        json!({ "email": "a@example.com", "x": 1 }),
    ] {
        let (status, got) = json_of(go(&h, signup(body.clone(), "1.1.1.1")).await).await;
        assert_eq!(status, 400, "{body}");
        assert!(got["error"].is_string());
    }
    let mut req =
        Request::post("/v1/keys").header("content-type", "application/json").body(Body::from("{nope")).unwrap();
    req.headers_mut().insert("x-test-ip", "1.1.1.1".parse().unwrap());
    assert_eq!(go(&h, req).await.status(), 400);
}

#[tokio::test]
async fn a_premium_plus_replacement_key_keeps_its_limits() {
    let h = harness();
    let old = h.db.create_key("c@example.com", Tier::PremiumPlus, true, NOON).unwrap();
    h.db.set_limits(&jyotish_api::keys::prefix(&old), 250_000, 2_000).unwrap();
    go(&h, signup(json!({ "email": "c@example.com" }), "1.1.1.1")).await;
    let body = nth_mail(&h, 1).await.unwrap().2;
    assert!(body.contains("250000") && body.contains("2000"), "{body}");
    let res = go(&h, chart(&key_in(&body))).await;
    assert_eq!(res.headers()["x-ratelimit-limit"], "250000");
}
