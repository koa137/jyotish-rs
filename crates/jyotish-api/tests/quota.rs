//! Quotas: the no-key allowance, free and premium keys, and their edges.

mod common;

use axum::body::Body;
use axum::http::{Request, Response};
use common::*;
use jyotish_api::db::{Db, Tier};
use jyotish_api::mail::CaptureMailer;
use jyotish_api::{app_with, Clock, Config};
use serde_json::json;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;

/// 2026-12-21 12:00 UTC.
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
    clock: Arc<FixedClock>,
}

fn keyed_config() -> Config {
    Config { require_keys: true, trust_proxy_header: Some("x-test-ip".into()), ..Config::default() }
}

fn harness(config: Config) -> Harness {
    harness_on(config, Arc::new(Db::open_in_memory().unwrap()))
}

fn harness_on(config: Config, db: Arc<Db>) -> Harness {
    let clock = Arc::new(FixedClock(AtomicI64::new(NOON)));
    let app = app_with(config, Some(db.clone()), clock.clone(), Arc::new(CaptureMailer::default()));
    Harness { app, db, clock }
}

fn chart(ip: &str, key: Option<&str>) -> Request<Body> {
    let mut req = post("/v1/chart", &json!({ "birth": einstein() }));
    req.headers_mut().insert("x-test-ip", ip.parse().unwrap());
    if let Some(k) = key {
        req.headers_mut().insert("authorization", format!("Bearer {k}").parse().unwrap());
    }
    req
}

async fn go(h: &Harness, req: Request<Body>) -> Response<Body> {
    tower::ServiceExt::oneshot(h.app.clone(), req).await.unwrap()
}

fn header(res: &Response<Body>, name: &str) -> Option<String> {
    res.headers().get(name).map(|v| v.to_str().unwrap().to_string())
}

#[tokio::test]
async fn keys_off_changes_nothing() {
    let app = jyotish_api::app(Config::default());
    for _ in 0..20 {
        let res = tower::ServiceExt::oneshot(app.clone(), post("/v1/chart", &json!({ "birth": einstein() })))
            .await
            .unwrap();
        assert_eq!(res.status(), 200);
        assert!(res.headers().get("x-ratelimit-limit").is_none());
    }
    let res =
        tower::ServiceExt::oneshot(app, post("/v1/keys", &json!({ "email": "a@example.com" }))).await.unwrap();
    assert_eq!(res.status(), 404);
}

#[tokio::test]
async fn anonymous_gets_five_a_day() {
    let h = harness(keyed_config());
    for left in (0..5).rev() {
        let res = go(&h, chart("1.2.3.4", None)).await;
        assert_eq!(res.status(), 200);
        assert_eq!(header(&res, "x-ratelimit-limit").as_deref(), Some("5"));
        assert_eq!(header(&res, "x-ratelimit-remaining"), Some(left.to_string()));
        assert_eq!(header(&res, "x-ratelimit-reset").as_deref(), Some("43200"));
    }
    let res = go(&h, chart("1.2.3.4", None)).await;
    assert_eq!(res.status(), 429);
    assert_eq!(header(&res, "retry-after").as_deref(), Some("43200"));
    let (_, body) = json_of(res).await;
    assert!(body["error"].as_str().unwrap().contains("https://jyotish-rs.org/api"), "{body}");
    assert_eq!(go(&h, chart("5.6.7.8", None)).await.status(), 200);
}

#[tokio::test]
async fn ipv6_is_grouped_by_64() {
    let h = harness(keyed_config());
    for i in 0..5 {
        assert_eq!(go(&h, chart(&format!("2001:db8:1:2::{i}"), None)).await.status(), 200);
    }
    assert_eq!(go(&h, chart("2001:db8:1:2:ffff::9", None)).await.status(), 429);
    assert_eq!(go(&h, chart("2001:db8:1:3::1", None)).await.status(), 200);
}

#[tokio::test]
async fn health_and_options_are_free() {
    let h = harness(keyed_config());
    for path in ["/v1/health", "/v1/options"] {
        for _ in 0..10 {
            let mut req = get(path);
            req.headers_mut().insert("x-test-ip", "1.2.3.4".parse().unwrap());
            let res = go(&h, req).await;
            assert_eq!(res.status(), 200);
            assert!(res.headers().get("x-ratelimit-limit").is_none());
        }
    }
    for _ in 0..5 {
        assert_eq!(go(&h, chart("1.2.3.4", None)).await.status(), 200);
    }
}

#[tokio::test]
async fn free_key_daily_and_minute_limits() {
    let h = harness(Config { free_per_min: 3, free_per_day: 5, ..keyed_config() });
    let key = h.db.create_key("a@example.com", Tier::Free, true, NOON).unwrap();
    for _ in 0..3 {
        let res = go(&h, chart("1.2.3.4", Some(&key))).await;
        assert_eq!(res.status(), 200);
        assert_eq!(header(&res, "x-ratelimit-limit").as_deref(), Some("5"));
    }
    let res = go(&h, chart("1.2.3.4", Some(&key))).await;
    assert_eq!(res.status(), 429);
    assert!(header(&res, "retry-after").unwrap().parse::<u32>().unwrap() <= 60);
    h.clock.0.fetch_add(61, Ordering::SeqCst);
    for _ in 0..2 {
        assert_eq!(go(&h, chart("1.2.3.4", Some(&key))).await.status(), 200);
    }
    let res = go(&h, chart("1.2.3.4", Some(&key))).await;
    assert_eq!(res.status(), 429);
    let (_, body) = json_of(res).await;
    assert!(body["error"].as_str().unwrap().contains("5"), "{body}");
}

#[tokio::test]
async fn premium_gets_its_own_limits() {
    let h = harness(Config { free_per_day: 1, premium_per_day: 3, ..keyed_config() });
    let key = h.db.create_key("p@example.com", Tier::Premium, true, NOON).unwrap();
    for _ in 0..3 {
        let res = go(&h, chart("1.2.3.4", Some(&key))).await;
        assert_eq!(res.status(), 200);
        assert_eq!(header(&res, "x-ratelimit-limit").as_deref(), Some("3"));
    }
    assert_eq!(go(&h, chart("1.2.3.4", Some(&key))).await.status(), 429);
}

#[tokio::test]
async fn bad_or_revoked_keys_are_401() {
    let h = harness(keyed_config());
    let key = h.db.create_key("a@example.com", Tier::Free, true, NOON).unwrap();
    h.db.revoke(&jyotish_api::keys::prefix(&key), NOON).unwrap();
    let random = jyotish_api::keys::generate();
    for k in [key.as_str(), random.as_str(), "garbage"] {
        let res = go(&h, chart("1.2.3.4", Some(k))).await;
        assert_eq!(res.status(), 401, "{k}");
        let (_, body) = json_of(res).await;
        assert!(body["error"].is_string());
    }
    // None of those used up the no-key allowance.
    for _ in 0..5 {
        assert_eq!(go(&h, chart("1.2.3.4", None)).await.status(), 200);
    }
}

#[tokio::test]
async fn counts_reset_at_utc_midnight() {
    let h = harness(keyed_config());
    for _ in 0..5 {
        go(&h, chart("1.2.3.4", None)).await;
    }
    assert_eq!(go(&h, chart("1.2.3.4", None)).await.status(), 429);
    h.clock.0.store(NOON + 12 * 3600, Ordering::SeqCst); // next midnight
    assert_eq!(go(&h, chart("1.2.3.4", None)).await.status(), 200);
}

#[tokio::test]
async fn untrusted_proxy_header_is_ignored() {
    let h = harness(Config { trust_proxy_header: None, ..keyed_config() });
    for i in 0..5 {
        let mut req = chart(&format!("9.9.9.{i}"), None);
        req.headers_mut().insert("cf-connecting-ip", format!("8.8.8.{i}").parse().unwrap());
        assert_eq!(go(&h, req).await.status(), 200);
    }
    let mut req = chart("9.9.9.99", None);
    req.headers_mut().insert("cf-connecting-ip", "8.8.8.99".parse().unwrap());
    assert_eq!(go(&h, req).await.status(), 429);
}

#[tokio::test]
async fn concurrent_requests_cannot_overshoot_the_quota() {
    let h = harness(Config { free_per_day: 3, free_per_min: 1000, ..keyed_config() });
    let key = h.db.create_key("a@example.com", Tier::Free, true, NOON).unwrap();
    for _ in 0..2 {
        assert_eq!(go(&h, chart("1.2.3.4", Some(&key))).await.status(), 200);
    }
    let mut tasks = Vec::new();
    for _ in 0..20 {
        let app = h.app.clone();
        let req = chart("1.2.3.4", Some(&key));
        tasks.push(tokio::spawn(async move { tower::ServiceExt::oneshot(app, req).await.unwrap().status() }));
    }
    let mut ok = 0;
    for t in tasks {
        if t.await.unwrap() == 200 {
            ok += 1;
        }
    }
    assert_eq!(ok, 1);
}

#[tokio::test]
async fn counts_survive_a_restart() {
    let dir = std::env::temp_dir().join(format!("jyotish-api-quota-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("keys.db");
    let path = path.to_str().unwrap();
    let config = Config { free_per_day: 5, ..keyed_config() };
    let key = {
        let h = harness_on(config.clone(), Arc::new(Db::open(path).unwrap()));
        let key = h.db.create_key("a@example.com", Tier::Free, true, NOON).unwrap();
        for _ in 0..3 {
            assert_eq!(go(&h, chart("1.2.3.4", Some(&key))).await.status(), 200);
        }
        key
    };
    let h = harness_on(config, Arc::new(Db::open(path).unwrap()));
    for _ in 0..2 {
        assert_eq!(go(&h, chart("1.2.3.4", Some(&key))).await.status(), 200);
    }
    assert_eq!(go(&h, chart("1.2.3.4", Some(&key))).await.status(), 429);
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn premium_plus_uses_the_keys_own_limits() {
    let h = harness(Config { premium_per_day: 1000, ..keyed_config() });
    let key = h.db.create_key("c@example.com", Tier::PremiumPlus, true, NOON).unwrap();
    h.db.set_limits(&jyotish_api::keys::prefix(&key), 3, 100).unwrap();
    for _ in 0..3 {
        let res = go(&h, chart("1.2.3.4", Some(&key))).await;
        assert_eq!(res.status(), 200);
        assert_eq!(header(&res, "x-ratelimit-limit").as_deref(), Some("3"));
    }
    assert_eq!(go(&h, chart("1.2.3.4", Some(&key))).await.status(), 429);
}

#[tokio::test]
async fn only_real_endpoints_are_counted() {
    let h = harness(keyed_config());
    for path in ["/favicon.ico", "/robots.txt", "/.env", "/v1/nope", "/wp-login.php"] {
        let mut req = get(path);
        req.headers_mut().insert("x-test-ip", "1.2.3.4".parse().unwrap());
        let res = go(&h, req).await;
        assert_eq!(res.status(), 404, "{path}");
        assert!(res.headers().get("x-ratelimit-limit").is_none(), "{path}");
    }
    // A wrong method on a real path isn't counted either.
    let mut req = get("/v1/chart");
    req.headers_mut().insert("x-test-ip", "1.2.3.4".parse().unwrap());
    assert_eq!(go(&h, req).await.status(), 405);
    for _ in 0..5 {
        assert_eq!(go(&h, chart("1.2.3.4", None)).await.status(), 200);
    }
}
