//! Every calculation endpoint returns exactly what the service function (the
//! code the desktop app runs) returns for the same input.

mod common;

use common::*;
use jyotish_service as svc;
use serde_json::{json, Value};

fn de<T: serde::de::DeserializeOwned>(v: Value) -> T {
    serde_json::from_value(v).unwrap()
}
fn val<T: serde::Serialize>(v: T) -> Value {
    serde_json::to_value(v).unwrap()
}

/// Berlin, 1 Jan 2026 noon: the moment for transits and progressions.
fn at() -> Value {
    json!({ "year": 2026, "month": 1, "day": 1, "hour": 12, "minute": 0, "second": 0,
            "timezone": "Europe/Berlin", "latitude": 52.52, "longitude": 13.405 })
}
fn dasha_opts() -> Value {
    let seed = svc::list_dashas().into_iter().find(|d| d.name == "Vimshottari").unwrap().seed;
    json!({ "startingPoint": "Moon", "varga": "D1", "seed": seed, "backward": false })
}

#[tokio::test]
async fn every_endpoint_matches_the_service() {
    let b = einstein();
    let bi = einstein_input;
    let first_maha = svc::get_dasha(bi(), "Vimshottari".into(), de(dasha_opts())).unwrap().remove(0);
    let search = json!({ "body": "Sun", "kind": "sign", "target": "Aries", "startDate": "2026-01-01",
                         "endDate": "2026-12-31", "ayanamsa": "Lahiri", "node": "Mean" });
    let cases: Vec<(&str, Value, Value)> = vec![
        (
            "/v1/chart/mixed",
            json!({ "birth": b, "base": "D9", "sub": "D10" }),
            val(svc::mixed_chart(bi(), "D9".into(), "D10".into()).unwrap()),
        ),
        ("/v1/transit", json!({ "natal": b, "at": at() }), val(svc::transit_chart(bi(), de(at())).unwrap())),
        (
            "/v1/progression",
            json!({ "birth": b, "at": at(), "opts": { "kind": "solar" } }),
            val(svc::progressed_chart(bi(), de(at()), de(json!({ "kind": "solar" }))).unwrap()),
        ),
        (
            "/v1/lagna-transit",
            json!({ "birth": b, "varga": "D9" }),
            val(svc::lagna_transit(bi(), "D9".into(), None).unwrap()),
        ),
        ("/v1/tithi-pravesha", json!({ "birth": b, "year": 2026 }), val(svc::tithi_pravesha(bi(), 2026).unwrap())),
        (
            "/v1/tajaka",
            json!({ "birth": b, "year": 2026 }),
            val(svc::tajaka_chart(bi(), 2026, None, None).unwrap()),
        ),
        (
            "/v1/dasha",
            json!({ "birth": b, "dasha": "Vimshottari", "opts": dasha_opts() }),
            val(svc::get_dasha(bi(), "Vimshottari".into(), de(dasha_opts())).unwrap()),
        ),
        (
            "/v1/dasha/expand",
            json!({ "birth": b, "dasha": "Vimshottari", "opts": dasha_opts(), "spanStart": first_maha.span_start,
                    "spanEnd": first_maha.span_end, "lord": first_maha.lord }),
            val(svc::expand_dasha(
                bi(),
                "Vimshottari".into(),
                de(dasha_opts()),
                first_maha.span_start,
                first_maha.span_end,
                first_maha.lord.clone(),
            )
            .unwrap()),
        ),
        (
            "/v1/dasha/conditional",
            json!({ "birth": b, "varga": "D1" }),
            val(svc::assess_conditional_dashas(bi(), "D1".into(), None).unwrap()),
        ),
        (
            "/v1/rasi-dasha",
            json!({ "birth": b, "system": "Narayana" }),
            val(svc::get_rasi_dasha(bi(), "Narayana".into(), None, None, None, None).unwrap()),
        ),
        (
            "/v1/rasi-dasha/strengths",
            json!({ "birth": b, "system": "Narayana" }),
            val(svc::rasi_dasha_strengths(bi(), "Narayana".into(), None).unwrap()),
        ),
        ("/v1/patyayini", json!({ "birth": b }), val(svc::get_patyayini(bi(), None).unwrap())),
        ("/v1/shadbala", json!({ "birth": b }), val(svc::get_shadbala(bi()).unwrap())),
        (
            "/v1/yogas",
            json!({ "birth": b, "varga": "D9" }),
            val(svc::get_yogas(bi(), Some("D9".into()), None).unwrap()),
        ),
        (
            "/v1/yogas",
            json!({ "birth": b, "houses": "both" }),
            val(svc::get_yogas(bi(), None, Some("both".into())).unwrap()),
        ),
        (
            "/v1/bhava-chalit",
            json!({ "birth": b, "varga": "D1" }),
            val(svc::get_bhava_chalit(bi(), "D1".into()).unwrap()),
        ),
        ("/v1/chakras", json!({ "birth": b }), val(svc::get_chakras(bi()).unwrap())),
        ("/v1/graha-details", json!({ "birth": b }), val(svc::graha_details(bi()).unwrap())),
        ("/v1/pushkara", json!({ "birth": b }), val(svc::pushkara_table(bi(), None).unwrap())),
        ("/v1/node-span", json!({ "birth": b }), val(svc::node_span(bi()).unwrap())),
        ("/v1/deities", json!({ "birth": b }), val(svc::deities(bi(), None).unwrap())),
        ("/v1/ephemeris-search", search.clone(), val(svc::search_ephemeris(de(search)).unwrap())),
        (
            "/v1/dst-check",
            json!({ "timezone": "Europe/Berlin", "year": 1980, "month": 4, "day": 6, "hour": 2, "minute": 30 }),
            val(svc::check_dst_warning("Europe/Berlin".into(), 1980, 4, 6, 2, 30, 0, None)),
        ),
    ];
    for (path, body, want) in cases {
        let (status, got) = call(path, &body).await;
        assert_eq!(status, 200, "{path}: {got}");
        assert_eq!(got, want, "{path}");
    }
}

#[tokio::test]
async fn search_range_is_capped() {
    let body = json!({ "body": "Sun", "kind": "sign", "target": "Aries", "startDate": "2000-01-01",
                       "endDate": "2030-01-01", "ayanamsa": "Lahiri", "node": "Mean" });
    let (status, got) = call("/v1/ephemeris-search", &body).await;
    assert_eq!(status, 400, "{got}");
    assert!(got["error"].as_str().unwrap().contains("10 years"));
}

#[tokio::test]
async fn expand_refuses_sub_day_spans() {
    let body = json!({ "birth": einstein(), "dasha": "Vimshottari", "opts": dasha_opts(),
                       "spanStart": 10.0, "spanEnd": 10.001, "lord": "Venus" });
    let (status, got) = call("/v1/dasha/expand", &body).await;
    assert_eq!(status, 400, "{got}");
}

#[tokio::test]
async fn a_nested_seed_birth_is_validated_too() {
    let mut opts = dasha_opts();
    let mut seed = einstein();
    seed["ayanamsa"] = json!("Lahri");
    opts["seedBirth"] = seed;
    let (status, got) =
        call("/v1/dasha", &json!({ "birth": einstein(), "dasha": "Vimshottari", "opts": opts })).await;
    assert_eq!(status, 400, "{got}");
}

#[tokio::test]
async fn concurrent_mixed_ayanamsas_match_serial() {
    let names = ["Lahiri", "Raman", "Tropical"];
    let birth_with = |a: &str| {
        let mut b = einstein();
        b["ayanamsa"] = json!(a);
        b
    };
    let serial: Vec<Value> = names.iter().map(|a| val(svc::cast_chart(de(birth_with(a))).unwrap())).collect();
    // 40 at once is more than the default 4 running + 32 waiting.
    let app = jyotish_api::app(jyotish_api::Config { max_queue: 64, ..Default::default() });
    let mut tasks = Vec::new();
    for i in 0..40 {
        let app = app.clone();
        let body = json!({ "birth": birth_with(names[i % 3]) });
        tasks.push(tokio::spawn(async move {
            let res = tower::ServiceExt::oneshot(app, post("/v1/chart", &body)).await.unwrap();
            (i, json_of(res).await)
        }));
    }
    for t in tasks {
        let (i, (status, got)) = t.await.unwrap();
        assert_eq!(status, 200);
        assert_eq!(got, serial[i % 3], "request {i} ({})", names[i % 3]);
    }
}
