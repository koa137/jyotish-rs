//! Regressions for the stage 2 review's findings.

mod common;

use axum::http::Request;
use common::*;
use jyotish_api::db::{Db, Tier};
use jyotish_api::mail::CaptureMailer;
use jyotish_api::{app_with, Clock, Config};
use serde_json::json;
use std::sync::Arc;

struct Fixed;
impl Clock for Fixed {
    fn now(&self) -> i64 {
        1_797_854_400
    }
}

fn keyed() -> (axum::Router, Arc<Db>) {
    let db = Arc::new(Db::open_in_memory().unwrap());
    let config = Config { require_keys: true, trust_proxy_header: Some("x-test-ip".into()), ..Config::default() };
    (app_with(config, Some(db.clone()), Arc::new(Fixed), Arc::new(CaptureMailer::default())), db)
}

#[tokio::test]
async fn browsers_may_send_a_key_and_read_the_limits() {
    let (app, _) = keyed();
    let req = Request::builder()
        .method("OPTIONS")
        .uri("/v1/chart")
        .header("origin", "https://example.com")
        .header("access-control-request-method", "POST")
        .header("access-control-request-headers", "authorization,content-type")
        .body(axum::body::Body::empty())
        .unwrap();
    let res = tower::ServiceExt::oneshot(app.clone(), req).await.unwrap();
    let allowed = res.headers()["access-control-allow-headers"].to_str().unwrap().to_ascii_lowercase();
    assert!(allowed.contains("authorization"), "{allowed}");
    let mut req = get("/v1/cities?q=ulm");
    req.headers_mut().insert("origin", "https://example.com".parse().unwrap());
    let res = tower::ServiceExt::oneshot(app, req).await.unwrap();
    let exposed = res.headers()["access-control-expose-headers"].to_str().unwrap().to_ascii_lowercase();
    for h in ["x-ratelimit-limit", "x-ratelimit-remaining", "x-ratelimit-reset", "retry-after"] {
        assert!(exposed.contains(h), "{exposed}");
    }
}

#[tokio::test]
async fn the_bearer_scheme_is_case_insensitive() {
    let (app, db) = keyed();
    let key = db.create_key("a@example.com", Tier::Free, true, 1_797_854_400).unwrap();
    let mut req = post("/v1/chart", &json!({ "birth": einstein() }));
    req.headers_mut().insert("authorization", format!("bearer {key}").parse().unwrap());
    let res = tower::ServiceExt::oneshot(app, req).await.unwrap();
    assert_eq!(res.status(), 200);
    assert_eq!(res.headers()["x-ratelimit-limit"], "1000");
}

#[test]
fn a_keyed_server_without_an_email_service_warns() {
    let warnings = jyotish_api::startup_warnings(&Config { require_keys: true, ..Config::default() });
    assert!(warnings.iter().any(|w| w.contains("RESEND_API_KEY")), "{warnings:?}");
    let ok = Config { require_keys: true, resend_api_key: Some("re_x".into()), ..Config::default() };
    assert!(jyotish_api::startup_warnings(&ok).is_empty());
    assert!(jyotish_api::startup_warnings(&Config::default()).is_empty());
}
