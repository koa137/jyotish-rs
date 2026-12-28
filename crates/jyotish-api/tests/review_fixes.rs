//! Regressions for the final review's findings.

mod common;

use axum::http::Request;
use common::*;
use jyotish_api::{run_calc, AppState, Config};
use serde_json::{json, Value};
use std::time::{Duration, Instant};

#[tokio::test]
async fn a_dropped_queued_request_frees_its_queue_place() {
    let state = AppState::new(Config { max_concurrent: 1, max_queue: 1, ..Config::default() });
    let busy = {
        let state = state.clone();
        tokio::spawn(async move {
            run_calc(&state, || {
                std::thread::sleep(Duration::from_millis(500));
                Ok(1)
            })
            .await
        })
    };
    tokio::time::sleep(Duration::from_millis(50)).await;
    // A client that gives up while queued: its future is dropped.
    let _ = tokio::time::timeout(Duration::from_millis(20), run_calc(&state, || Ok(2))).await;
    // Its place must be free again: this one queues and succeeds.
    let res = run_calc(&state, || Ok(3)).await;
    assert_eq!(res.status(), 200);
    busy.await.unwrap();
}

#[tokio::test]
async fn one_deadline_covers_waiting_and_calculating() {
    let state =
        AppState::new(Config { max_concurrent: 1, timeout: Duration::from_millis(300), ..Config::default() });
    let slow = || {
        std::thread::sleep(Duration::from_millis(250));
        Ok(1)
    };
    let first = {
        let state = state.clone();
        tokio::spawn(async move { run_calc(&state, slow).await })
    };
    tokio::time::sleep(Duration::from_millis(20)).await;
    let start = Instant::now();
    let res = run_calc(&state, slow).await;
    assert!(start.elapsed() < Duration::from_millis(400), "took {:?}", start.elapsed());
    assert_eq!(res.status(), 503);
    first.await.unwrap();
}

/// Each body must be refused with a 400.
async fn refused(cases: Vec<(&str, Value)>) {
    for (path, body) in cases {
        let (status, got) = call(path, &body).await;
        assert_eq!(status, 400, "{path} {body}: {got}");
        assert!(got["error"].is_string());
    }
}

fn dasha_opts() -> Value {
    let seed = jyotish_service::list_dashas().into_iter().find(|d| d.name == "Vimshottari").unwrap().seed;
    json!({ "startingPoint": "Moon", "varga": "D1", "seed": seed, "backward": false })
}
fn at() -> Value {
    json!({ "year": 2026, "month": 1, "day": 1, "hour": 12, "minute": 0,
            "timezone": "Europe/Berlin", "latitude": 52.52, "longitude": 13.405 })
}
fn with(mut v: Value, k: &str, x: Value) -> Value {
    v[k] = x;
    v
}

#[tokio::test]
async fn typos_and_nonsense_in_nested_options_are_refused() {
    let b = einstein();
    refused(vec![
        ("/v1/tajaka", json!({ "birth": b, "year": 2026, "opts": { "motoin": "mean" } })),
        ("/v1/tajaka", json!({ "birth": b, "year": 2026, "opts": { "motion": "maen" } })),
        ("/v1/tajaka", json!({ "birth": b, "year": 2026, "opts": { "solarYear": "lunar" } })),
        ("/v1/tajaka", json!({ "birth": b, "year": 2026, "opts": { "muntha": "x" } })),
        (
            "/v1/dasha",
            json!({ "birth": b, "dasha": "Vimshottari", "opts": with(dasha_opts(), "antarOrdr", json!(3)) }),
        ),
        ("/v1/progression", json!({ "birth": b, "at": at(), "opts": { "kind": "solar", "vraga": "D9" } })),
        ("/v1/transit", json!({ "natal": b, "at": with(at(), "ayanamsa", json!("Raman")) })),
        ("/v1/rasi-dasha", json!({ "birth": b, "system": "Narayana", "overrides": { "strat": 3 } })),
        ("/v1/rasi-dasha", json!({ "birth": b, "system": "Narayana", "overrides": { "start": 99 } })),
        ("/v1/rasi-dasha", json!({ "birth": b, "system": "Narayana", "overrides": { "stronger": [99] } })),
        (
            "/v1/rasi-dasha",
            json!({ "birth": b, "system": "Narayana", "grahaOptions": { "taraDefinition": "bogus" } }),
        ),
        ("/v1/rasi-dasha", json!({ "birth": b, "system": "Narayana", "grahaOptions": { "taraSesham": "bogus" } })),
        ("/v1/dasha/conditional", json!({ "birth": b, "varga": "D1", "houseRule": "bogus" })),
        ("/v1/yogas", json!({ "birth": b, "houses": "bogus" })),
    ])
    .await;
}

#[tokio::test]
async fn impossible_places_times_and_numbers_are_refused() {
    let b = einstein();
    let dst = json!({ "timezone": "Europe/Berlin", "year": 1980, "month": 4, "day": 6, "hour": 2, "minute": 30 });
    refused(vec![
        ("/v1/transit", json!({ "natal": b, "at": with(at(), "latitude", json!(500)) })),
        (
            "/v1/progression",
            json!({ "birth": b, "at": with(at(), "longitude", json!(9000)), "opts": { "kind": "solar" } }),
        ),
        ("/v1/dst-check", with(dst.clone(), "timezone", json!("Bogus/X"))),
        ("/v1/dst-check", with(dst.clone(), "month", json!(13))),
        ("/v1/dst-check", with(dst.clone(), "hour", json!(99))),
        ("/v1/dst-check", with(dst.clone(), "year", json!(2147483647))),
        ("/v1/dst-check", with(dst, "calendar", json!("Bogus"))),
        ("/v1/tajaka", json!({ "birth": b, "year": 2147483647 })),
        ("/v1/tajaka", json!({ "birth": b, "year": 2026, "month": 13 })),
        ("/v1/tithi-pravesha", json!({ "birth": b, "year": 2147483647 })),
        (
            "/v1/dasha/expand",
            json!({ "birth": b, "dasha": "Vimshottari", "opts": dasha_opts(),
                                     "spanStart": -1e308, "spanEnd": 1e308, "lord": "Venus" }),
        ),
        ("/v1/rasi-dasha", json!({ "birth": b, "system": "Narayana", "annualDays": 0 })),
        ("/v1/patyayini", json!({ "birth": b, "annualDays": -1 })),
        ("/v1/patyayini", json!({ "birth": b, "annualDays": 1e300 })),
        (
            "/v1/dasha",
            json!({ "birth": b, "dasha": "Vimshottari", "opts": with(dasha_opts(), "annualDays", json!(0)) }),
        ),
    ])
    .await;
}

#[tokio::test]
async fn framework_errors_are_json_too() {
    let (status, body) = json_of(send(Config::default(), get("/v1/cities?limit=5")).await).await;
    assert_eq!(status, 400);
    assert!(body["error"].is_string(), "{body}");
    let big = json!({ "birth": einstein(), "pad": "x".repeat(65 * 1024) });
    let (status, body) = json_of(send(Config::default(), post("/v1/chart", &big)).await).await;
    assert_eq!(status, 413);
    assert!(body["error"].is_string(), "{body}");
    let req = Request::get("/v1/chart").body(axum::body::Body::empty()).unwrap();
    let (status, body) = json_of(send(Config::default(), req).await).await;
    assert_eq!(status, 405);
    assert!(body["error"].is_string(), "{body}");
}
