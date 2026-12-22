//! The Stripe webhook: verified events upgrade and downgrade keys.

mod common;

use axum::body::Body;
use axum::http::{Request, Response};
use common::*;
use jyotish_api::db::{Db, Tier};
use jyotish_api::mail::CaptureMailer;
use jyotish_api::{app_with, billing, keys, Clock, Config};
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;

const NOW: i64 = 1_797_854_400;
const SECRET: &str = "whsec_test";

struct Fixed;
impl Clock for Fixed {
    fn now(&self) -> i64 {
        NOW
    }
}

struct Harness {
    app: axum::Router,
    db: Arc<Db>,
    mail: Arc<CaptureMailer>,
}

fn harness_with(secret: Option<&str>) -> Harness {
    let db = Arc::new(Db::open_in_memory().unwrap());
    let mail = Arc::new(CaptureMailer::default());
    let config = Config {
        require_keys: true,
        trust_proxy_header: Some("x-test-ip".into()),
        stripe_webhook_secret: secret.map(String::from),
        billing_portal_url: "https://billing.stripe.com/p/login/test".into(),
        ..Config::default()
    };
    let app = app_with(config, Some(db.clone()), Arc::new(Fixed), mail.clone());
    Harness { app, db, mail }
}

fn harness() -> Harness {
    harness_with(Some(SECRET))
}

async fn go(h: &Harness, req: Request<Body>) -> Response<Body> {
    tower::ServiceExt::oneshot(h.app.clone(), req).await.unwrap()
}

/// A signed webhook delivery of `event`.
fn delivery(event: &Value) -> Request<Body> {
    let body = event.to_string();
    let sig = format!("t={NOW},v1={}", billing::sign(SECRET, NOW, body.as_bytes()));
    let mut req = Request::post("/v1/billing/stripe")
        .header("content-type", "application/json")
        .header("stripe-signature", sig)
        .body(Body::from(body))
        .unwrap();
    req.headers_mut().insert("x-test-ip", "3.3.3.3".parse().unwrap());
    req
}

fn checkout(id: &str, email: &str, sub: &str, created: i64) -> Value {
    json!({ "id": id, "type": "checkout.session.completed", "created": created, "data": { "object": {
        "object": "checkout.session", "mode": "subscription", "customer": "cus_1", "subscription": sub,
        "customer_details": { "email": email } } } })
}

fn sub_event(id: &str, kind: &str, sub: &str, status: &str, created: i64) -> Value {
    json!({ "id": id, "type": kind, "created": created,
            "data": { "object": { "object": "subscription", "id": sub, "customer": "cus_1", "status": status } } })
}

fn chart(key: &str) -> Request<Body> {
    let mut req = post("/v1/chart", &json!({ "birth": einstein() }));
    req.headers_mut().insert("authorization", format!("Bearer {key}").parse().unwrap());
    req
}

async fn limit_of(h: &Harness, key: &str) -> String {
    go(h, chart(key)).await.headers()["x-ratelimit-limit"].to_str().unwrap().to_string()
}

fn mails(h: &Harness) -> Vec<(String, String, String)> {
    h.mail.0.lock().unwrap().clone()
}

async fn ok(h: &Harness, event: &Value) {
    let res = go(h, delivery(event)).await;
    assert_eq!(res.status(), 200, "{event}");
    // Upgrades and emails happen on a blocking thread; let them land.
    tokio::time::sleep(Duration::from_millis(50)).await;
}

#[tokio::test]
async fn no_secret_no_endpoint() {
    let h = harness_with(None);
    assert_eq!(go(&h, delivery(&checkout("evt_1", "a@example.com", "sub_1", NOW))).await.status(), 404);
}

#[tokio::test]
async fn bad_signature_is_400() {
    let h = harness();
    let mut req = delivery(&checkout("evt_1", "a@example.com", "sub_1", NOW));
    req.headers_mut().insert("stripe-signature", format!("t={NOW},v1={}", "00".repeat(32)).parse().unwrap());
    let (status, body) = json_of(go(&h, req).await).await;
    assert_eq!(status, 400);
    assert!(body["error"].is_string());
    let mut req = delivery(&checkout("evt_1", "a@example.com", "sub_1", NOW));
    req.headers_mut().remove("stripe-signature");
    assert_eq!(go(&h, req).await.status(), 400);
}

#[tokio::test]
async fn checkout_upgrades_an_existing_key() {
    let h = harness();
    let key = h.db.create_key("a@example.com", Tier::Free, true, NOW).unwrap();
    ok(&h, &checkout("evt_1", "a@example.com", "sub_1", NOW)).await;
    assert_eq!(limit_of(&h, &key).await, "50000");
    let m = mails(&h);
    assert_eq!(m.len(), 1);
    assert!(m[0].2.contains(&keys::prefix(&key)) && !m[0].2.contains(&key), "{}", m[0].2);
    assert!(m[0].2.contains("https://billing.stripe.com/p/login/test"));
}

#[tokio::test]
async fn checkout_for_a_new_address_emails_a_premium_key() {
    let h = harness();
    ok(&h, &checkout("evt_1", "new@example.com", "sub_1", NOW)).await;
    let m = mails(&h);
    assert_eq!(m.len(), 1);
    assert_eq!(m[0].0, "new@example.com");
    let key = m[0].2.split_whitespace().find(|w| keys::looks_like_key(w)).expect("a key in the email").to_string();
    assert_eq!(limit_of(&h, &key).await, "50000");
}

#[tokio::test]
async fn checkout_matches_the_key_case_insensitively() {
    let h = harness();
    let key = h.db.create_key("a@example.com", Tier::Free, true, NOW).unwrap();
    ok(&h, &checkout("evt_1", " A@Example.COM ", "sub_1", NOW)).await;
    assert_eq!(limit_of(&h, &key).await, "50000");
}

#[tokio::test]
async fn cancel_unpaid_and_deleted_downgrade() {
    for (kind, status) in [
        ("customer.subscription.updated", "canceled"),
        ("customer.subscription.updated", "unpaid"),
        ("customer.subscription.updated", "incomplete_expired"),
        ("customer.subscription.deleted", "canceled"),
    ] {
        let h = harness();
        let key = h.db.create_key("a@example.com", Tier::Free, true, NOW).unwrap();
        ok(&h, &checkout("evt_1", "a@example.com", "sub_1", NOW - 100)).await;
        ok(&h, &sub_event("evt_2", kind, "sub_1", status, NOW - 50)).await;
        assert_eq!(limit_of(&h, &key).await, "1000", "{kind} {status}");
        assert_eq!(mails(&h).len(), 2, "{kind} {status}: an upgrade and a downgrade email");
    }
}

#[tokio::test]
async fn past_due_changes_nothing() {
    let h = harness();
    let key = h.db.create_key("a@example.com", Tier::Free, true, NOW).unwrap();
    ok(&h, &checkout("evt_1", "a@example.com", "sub_1", NOW - 100)).await;
    ok(&h, &sub_event("evt_2", "customer.subscription.updated", "sub_1", "past_due", NOW - 50)).await;
    assert_eq!(limit_of(&h, &key).await, "50000");
    assert_eq!(mails(&h).len(), 1);
}

#[tokio::test]
async fn reactivation_upgrades_again() {
    let h = harness();
    let key = h.db.create_key("a@example.com", Tier::Free, true, NOW).unwrap();
    ok(&h, &checkout("evt_1", "a@example.com", "sub_1", NOW - 100)).await;
    ok(&h, &sub_event("evt_2", "customer.subscription.updated", "sub_1", "unpaid", NOW - 50)).await;
    ok(&h, &sub_event("evt_3", "customer.subscription.updated", "sub_1", "active", NOW - 10)).await;
    assert_eq!(limit_of(&h, &key).await, "50000");
}

#[tokio::test]
async fn premium_plus_is_never_changed() {
    let h = harness();
    let key = h.db.create_key("c@example.com", Tier::PremiumPlus, true, NOW).unwrap();
    h.db.set_limits(&keys::prefix(&key), 123_456, 999).unwrap();
    ok(&h, &checkout("evt_1", "c@example.com", "sub_1", NOW - 100)).await;
    ok(&h, &sub_event("evt_2", "customer.subscription.deleted", "sub_1", "canceled", NOW - 50)).await;
    assert_eq!(limit_of(&h, &key).await, "123456");
    assert!(mails(&h).is_empty());
}

#[tokio::test]
async fn duplicate_events_are_ignored() {
    let h = harness();
    h.db.create_key("a@example.com", Tier::Free, true, NOW).unwrap();
    let e = checkout("evt_1", "a@example.com", "sub_1", NOW);
    ok(&h, &e).await;
    ok(&h, &e).await;
    assert_eq!(mails(&h).len(), 1);
}

#[tokio::test]
async fn stale_events_do_not_undo_newer_ones() {
    let h = harness();
    let key = h.db.create_key("a@example.com", Tier::Free, true, NOW).unwrap();
    ok(&h, &checkout("evt_1", "a@example.com", "sub_1", NOW - 100)).await;
    ok(&h, &sub_event("evt_3", "customer.subscription.deleted", "sub_1", "canceled", NOW - 10)).await;
    // An older "active" update delivered late.
    ok(&h, &sub_event("evt_2", "customer.subscription.updated", "sub_1", "active", NOW - 50)).await;
    assert_eq!(limit_of(&h, &key).await, "1000");
}

#[tokio::test]
async fn non_subscription_checkouts_are_ignored() {
    let h = harness();
    let key = h.db.create_key("a@example.com", Tier::Free, true, NOW).unwrap();
    let mut one_off = checkout("evt_1", "a@example.com", "sub_1", NOW);
    one_off["data"]["object"]["mode"] = json!("payment");
    ok(&h, &one_off).await;
    let mut no_email = checkout("evt_2", "", "sub_2", NOW);
    no_email["data"]["object"]["customer_details"] = json!({});
    ok(&h, &no_email).await;
    ok(&h, &json!({ "id": "evt_3", "type": "invoice.paid", "created": NOW, "data": { "object": {} } })).await;
    assert_eq!(limit_of(&h, &key).await, "1000");
    assert!(mails(&h).is_empty());
}

#[tokio::test]
async fn unknown_subscription_is_a_quiet_200() {
    let h = harness();
    ok(&h, &sub_event("evt_1", "customer.subscription.deleted", "sub_nope", "canceled", NOW)).await;
    assert!(mails(&h).is_empty());
}

#[tokio::test]
async fn the_webhook_isnt_counted() {
    let h = harness();
    for i in 0..10 {
        ok(
            &h,
            &json!({ "id": format!("evt_{i}"), "type": "invoice.paid", "created": NOW, "data": { "object": {} } }),
        )
        .await;
    }
    for _ in 0..5 {
        let mut req = post("/v1/chart", &json!({ "birth": einstein() }));
        req.headers_mut().insert("x-test-ip", "3.3.3.3".parse().unwrap());
        assert_eq!(go(&h, req).await.status(), 200);
    }
}

/// A mailer that fails while `failing` is set, and records what it sends.
#[derive(Default)]
struct FlakyMailer {
    failing: std::sync::atomic::AtomicBool,
    sent: std::sync::Mutex<Vec<(String, String, String)>>,
}
impl jyotish_api::mail::Mailer for FlakyMailer {
    fn send(&self, to: &str, subject: &str, body: &str) -> Result<(), String> {
        if self.failing.load(std::sync::atomic::Ordering::SeqCst) {
            return Err("mail service down".into());
        }
        self.sent.lock().unwrap().push((to.into(), subject.into(), body.into()));
        Ok(())
    }
}

#[tokio::test]
async fn a_failed_new_key_email_is_retried_by_stripe() {
    let db = Arc::new(Db::open_in_memory().unwrap());
    let mail = Arc::new(FlakyMailer::default());
    mail.failing.store(true, std::sync::atomic::Ordering::SeqCst);
    let config = Config { require_keys: true, stripe_webhook_secret: Some(SECRET.into()), ..Config::default() };
    let app = app_with(config, Some(db.clone()), Arc::new(Fixed), mail.clone());
    let event = checkout("evt_1", "new@example.com", "sub_1", NOW);
    let res = tower::ServiceExt::oneshot(app.clone(), delivery(&event)).await.unwrap();
    assert_eq!(res.status(), 500, "Stripe must retry");
    assert!(db.active_key_for("new@example.com").unwrap().is_none(), "the unsent key is revoked");
    mail.failing.store(false, std::sync::atomic::Ordering::SeqCst);
    let res = tower::ServiceExt::oneshot(app.clone(), delivery(&event)).await.unwrap();
    assert_eq!(res.status(), 200);
    let sent = mail.sent.lock().unwrap().clone();
    assert_eq!(sent.len(), 1);
    let key = sent[0].2.split_whitespace().find(|w| keys::looks_like_key(w)).unwrap().to_string();
    let res = tower::ServiceExt::oneshot(app, chart(&key)).await.unwrap();
    assert_eq!(res.headers()["x-ratelimit-limit"], "50000");
}

#[tokio::test]
async fn a_cancelled_subscription_stays_cancelled_even_in_the_same_second() {
    let h = harness();
    let key = h.db.create_key("a@example.com", Tier::Free, true, NOW).unwrap();
    ok(&h, &checkout("evt_1", "a@example.com", "sub_1", NOW - 100)).await;
    ok(&h, &sub_event("evt_2", "customer.subscription.deleted", "sub_1", "canceled", NOW - 10)).await;
    ok(&h, &sub_event("evt_3", "customer.subscription.updated", "sub_1", "active", NOW - 10)).await;
    assert_eq!(limit_of(&h, &key).await, "1000");
}

#[tokio::test]
async fn cancelling_one_of_two_subscriptions_keeps_premium() {
    let h = harness();
    let key = h.db.create_key("a@example.com", Tier::Free, true, NOW).unwrap();
    ok(&h, &checkout("evt_1", "a@example.com", "sub_month", NOW - 100)).await;
    ok(&h, &checkout("evt_2", "a@example.com", "sub_year", NOW - 90)).await;
    ok(&h, &sub_event("evt_3", "customer.subscription.deleted", "sub_month", "canceled", NOW - 50)).await;
    assert_eq!(limit_of(&h, &key).await, "50000", "the yearly subscription is still paid");
    ok(&h, &sub_event("evt_4", "customer.subscription.deleted", "sub_year", "canceled", NOW - 10)).await;
    assert_eq!(limit_of(&h, &key).await, "1000");
}

#[tokio::test]
async fn a_tampered_delivery_changes_nothing() {
    let h = harness();
    let key = h.db.create_key("a@example.com", Tier::Free, true, NOW).unwrap();
    let body = checkout("evt_1", "a@example.com", "sub_1", NOW).to_string();
    let sig = format!("t={NOW},v1={}", billing::sign(SECRET, NOW, body.as_bytes()));
    let tampered = body.replace("a@example.com", "b@example.com");
    let req =
        Request::post("/v1/billing/stripe").header("stripe-signature", sig).body(Body::from(tampered)).unwrap();
    assert_eq!(go(&h, req).await.status(), 400);
    assert_eq!(limit_of(&h, &key).await, "1000");
    assert!(mails(&h).is_empty());
    // The event wasn't recorded either: a genuine delivery still applies.
    ok(&h, &checkout("evt_1", "a@example.com", "sub_1", NOW)).await;
    assert_eq!(limit_of(&h, &key).await, "50000");
}
