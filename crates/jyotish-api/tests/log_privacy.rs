//! No email address or raw key reaches the request log. In its own test
//! binary: `tracing` caches per-callsite interest process-wide, so a test running
//! in parallel without a subscriber could hide the lines this one captures.

mod common;

use axum::body::Body;
use axum::http::{Request, Response};
use common::*;
use jyotish_api::db::Db;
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
    mail: Arc<CaptureMailer>,
}

fn harness() -> Harness {
    let db = Arc::new(Db::open_in_memory().unwrap());
    let mail = Arc::new(CaptureMailer::default());
    let config = Config { require_keys: true, trust_proxy_header: Some("x-test-ip".into()), ..Config::default() };
    let app = app_with(config, Some(db.clone()), Arc::new(FixedClock(AtomicI64::new(NOON))), mail.clone());
    Harness { app, mail }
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

fn key_in(body: &str) -> String {
    body.split_whitespace().find(|w| jyotish_api::keys::looks_like_key(w)).expect("a key in the email").to_string()
}

/// A `tracing` writer into a shared buffer.
#[derive(Clone, Default)]
struct Buf(Arc<std::sync::Mutex<Vec<u8>>>);
impl std::io::Write for Buf {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn no_address_or_key_reaches_the_log() {
    let buf = Buf::default();
    let writer = buf.clone();
    let sub = tracing_subscriber::fmt().with_writer(move || writer.clone()).with_ansi(false).finish();
    let _guard = tracing::subscriber::set_default(sub);
    let h = harness();
    go(&h, signup(json!({ "email": "secret@example.com" }), "1.1.1.1")).await;
    let key = key_in(&nth_mail(&h, 1).await.unwrap().2);
    go(&h, chart(&key)).await;
    let log = String::from_utf8(buf.0.lock().unwrap().clone()).unwrap();
    assert!(log.contains("POST /v1/chart"), "the log is being captured: {log}");
    assert!(!log.contains("secret@example.com"), "{log}");
    assert!(!log.contains(&key), "{log}");
}
