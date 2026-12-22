mod common;

use axum::http::Request;
use common::*;
use jyotish_api::{run_calc, AppState, Config};
use serde_json::json;
use std::time::Duration;

#[tokio::test]
async fn health_reports_version_and_source() {
    let (status, body) = json_of(send(Config::default(), get("/v1/health")).await).await;
    assert_eq!(status, 200);
    assert_eq!(body["status"], "ok");
    assert_eq!(body["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(body["source"], "https://github.com/koa137/jyotish-rs");
}

#[tokio::test]
async fn options_list_every_choice() {
    let (status, body) = json_of(send(Config::default(), get("/v1/options")).await).await;
    assert_eq!(status, 200);
    let ayanamsas = body["ayanamsas"].as_array().unwrap();
    assert_eq!(ayanamsas.len(), 28);
    assert!(ayanamsas.contains(&json!("Lahiri")));
    assert_eq!(body["calcPrefs"].as_array().unwrap().len(), jyotish_service::CALC_PREFS.len());
    let first = &body["calcPrefs"][0];
    assert!(first["key"].is_string() && first["choices"][0]["label"].is_string() && first["default"].is_number());
    assert_eq!(body["deities"]["vargas"].as_array().unwrap().len(), 14);
    assert!(!body["vargaMethods"].as_array().unwrap().is_empty());
    assert!(!body["dashas"].as_array().unwrap().is_empty());
    assert!(!body["rasiDashas"].as_array().unwrap().is_empty());
    assert_eq!(body["nakshatras"].as_array().unwrap().len(), 27);
}

#[tokio::test]
async fn chart_matches_the_service() {
    let (status, body) = call("/v1/chart", &json!({ "birth": einstein() })).await;
    assert_eq!(status, 200, "{body}");
    let want = serde_json::to_value(jyotish_service::cast_chart(einstein_input()).unwrap()).unwrap();
    assert_eq!(body, want);
}

#[tokio::test]
async fn cities_limit_is_capped() {
    let (status, body) = json_of(send(Config::default(), get("/v1/cities?q=san&limit=500")).await).await;
    assert_eq!(status, 200);
    let n = body.as_array().unwrap().len();
    assert!(n > 0 && n <= 50, "{n}");
}

/// A 400 whose message names `field`.
async fn rejected(birth: serde_json::Value, field: &str) {
    let (status, body) = call("/v1/chart", &json!({ "birth": birth })).await;
    assert_eq!(status, 400, "{field}: {body}");
    let msg = body["error"].as_str().unwrap();
    assert!(msg.contains(field), "{msg:?} should name {field}");
}

#[tokio::test]
async fn rejects_unknown_ayanamsa_node_and_birth_keys() {
    let with = |k: &str, v: serde_json::Value| {
        let mut b = einstein();
        b[k] = v;
        b
    };
    rejected(with("ayanamsa", json!("Lahri")), "ayanamsa").await;
    rejected(with("node", json!("true")), "node").await;
    rejected(with("node", json!("Custom:1500")), "node").await;
    rejected(with("ayanamasa", json!("Lahiri")), "ayanamasa").await;
    rejected(with("calc", json!({ "NoSuchPref": 1 })), "NoSuchPref").await;
    rejected(with("calc", json!({ "TruePositions": 9 })), "TruePositions").await;
    rejected(with("varga_methods", json!({ "D99": 1 })), "D99").await;
    rejected(with("karaka_scheme", json!(5)), "karaka_scheme").await;
    rejected(with("calendar", json!("Hebrew")), "calendar").await;
    rejected(with("sex", json!("M")), "sex").await;
    // Unknown top-level fields are refused too.
    let (status, _) = call("/v1/chart", &json!({ "birth": einstein(), "brith": {} })).await;
    assert_eq!(status, 400);
}

#[tokio::test]
async fn rejects_bad_place_and_time() {
    let with = |k: &str, v: serde_json::Value| {
        let mut b = einstein();
        b[k] = v;
        b
    };
    rejected(with("timezone", json!("Mars/Olympus")), "timezone").await;
    rejected(with("latitude", json!(95.0)), "latitude").await;
    rejected(with("longitude", json!(-181.0)), "longitude").await;
    for bad in [with("month", json!(13)), with("day", json!(31)).clone()] {
        let mut b = bad;
        if b["day"] == 31 {
            b["month"] = json!(2);
        }
        let (status, body) = call("/v1/chart", &json!({ "birth": b })).await;
        assert_eq!(status, 400, "{body}");
    }
    // 02:30 on 31 March 2024 doesn't exist in Berlin (clocks jump 02:00 → 03:00).
    let mut gap = einstein();
    gap["year"] = json!(2024);
    gap["day"] = json!(31);
    gap["hour"] = json!(2);
    let (status, body) = call("/v1/chart", &json!({ "birth": gap })).await;
    assert_eq!(status, 400, "{body}");
    // Malformed JSON.
    let req = Request::post("/v1/chart").header("content-type", "application/json").body("{nope".into()).unwrap();
    let (status, body) = json_of(send(Config::default(), req).await).await;
    assert_eq!(status, 400);
    assert!(body["error"].is_string());
}

#[tokio::test]
async fn out_of_range_dates_do_not_kill_the_server() {
    let config = Config::default();
    let app = jyotish_api::app(config);
    for year in [-20000, 30000] {
        let mut b = einstein();
        b["year"] = json!(year);
        let res =
            tower::ServiceExt::oneshot(app.clone(), post("/v1/chart", &json!({ "birth": b }))).await.unwrap();
        let (status, body) = json_of(res).await;
        assert!(status == 400 || status == 500, "{status}");
        assert!(body["error"].is_string());
    }
    let res = tower::ServiceExt::oneshot(app, post("/v1/chart", &json!({ "birth": einstein() }))).await.unwrap();
    assert_eq!(res.status(), 200);
}

#[tokio::test]
async fn oversize_body_is_refused() {
    let big = json!({ "birth": einstein(), "pad": "x".repeat(65 * 1024) });
    let res = send(Config::default(), post("/v1/chart", &big)).await;
    assert_eq!(res.status(), 413);
}

#[tokio::test]
async fn overload_returns_503_with_retry_after() {
    let state = AppState::new(Config { max_concurrent: 1, max_queue: 0, ..Config::default() });
    let busy = {
        let state = state.clone();
        tokio::spawn(async move {
            run_calc(&state, || {
                std::thread::sleep(Duration::from_millis(400));
                Ok(1)
            })
            .await
        })
    };
    tokio::time::sleep(Duration::from_millis(100)).await;
    let res = run_calc(&state, || Ok(2)).await;
    assert_eq!(res.status(), 503);
    assert!(res.headers().contains_key("retry-after"));
    assert_eq!(busy.await.unwrap().status(), 200);
}

#[tokio::test]
async fn a_slow_calculation_times_out_with_503() {
    let state = AppState::new(Config { timeout: Duration::from_millis(100), ..Config::default() });
    let res = run_calc(&state, || {
        std::thread::sleep(Duration::from_millis(400));
        Ok(1)
    })
    .await;
    assert_eq!(res.status(), 503);
}

#[tokio::test]
async fn a_panicking_calculation_is_a_500() {
    let state = AppState::new(Config::default());
    let res = run_calc(&state, || -> Result<u8, String> { panic!("boom") }).await;
    assert_eq!(res.status(), 500);
}

#[tokio::test]
async fn every_response_links_the_source_and_allows_cors() {
    let req = Request::get("/v1/health")
        .header("origin", "https://example.com")
        .body(axum::body::Body::empty())
        .unwrap();
    let res = send(Config::default(), req).await;
    let link = res.headers()["link"].to_str().unwrap();
    assert_eq!(link, "<https://github.com/koa137/jyotish-rs>; rel=\"source\"");
    assert_eq!(res.headers()["access-control-allow-origin"], "*");
    // Errors carry it too.
    let res = send(Config::default(), get("/v1/nope")).await;
    assert_eq!(res.status(), 404);
    assert!(res.headers().contains_key("link"));
}

#[tokio::test]
async fn the_root_redirects_people_to_sign_up_or_the_docs() {
    let res = send(Config::default(), get("/")).await;
    assert_eq!(res.status(), 307);
    assert_eq!(res.headers()["location"], "https://github.com/koa137/jyotish-rs/blob/main/docs/API.md");
    let keyed =
        Config { require_keys: true, signup_url: "https://jyotish-rs.org/api".into(), ..Config::default() };
    let app = jyotish_api::app_with(
        keyed,
        Some(std::sync::Arc::new(jyotish_api::db::Db::open_in_memory().unwrap())),
        std::sync::Arc::new(jyotish_api::SystemClock),
        std::sync::Arc::new(jyotish_api::mail::CaptureMailer::default()),
    );
    let res = tower::ServiceExt::oneshot(app, get("/")).await.unwrap();
    assert_eq!(res.status(), 307);
    assert_eq!(res.headers()["location"], "https://jyotish-rs.org/api");
    // Not counted against the no-key allowance.
    assert!(res.headers().get("x-ratelimit-limit").is_none());
}
