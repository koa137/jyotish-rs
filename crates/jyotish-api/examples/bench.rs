//! Time each endpoint's calculation on Einstein's chart (release build, with
//! the bundled Swiss Ephemeris files): `cargo run --release -p jyotish-api --example bench`.
//! Prints a markdown table of median times over 20 runs.

use jyotish_service as svc;
use serde_json::{json, Value};
use std::time::Instant;

fn de<T: serde::de::DeserializeOwned>(v: Value) -> T {
    serde_json::from_value(v).unwrap()
}

fn time<T, E: std::fmt::Debug>(runs: usize, mut f: impl FnMut() -> Result<T, E>) -> f64 {
    let mut ms: Vec<f64> = (0..runs)
        .map(|_| {
            let t = Instant::now();
            std::hint::black_box(f().expect("the calculation succeeds"));
            t.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
    ms[runs / 2]
}

fn main() {
    let ephe = concat!(env!("CARGO_MANIFEST_DIR"), "/../../desktop/src-tauri/ephe");
    jyotish_ephemeris::set_ephemeris_path(ephe);
    let birth = || -> svc::BirthInput {
        de(json!({ "year": 1879, "month": 3, "day": 14, "hour": 11, "minute": 30, "second": 0,
                   "timezone": "Europe/Berlin", "latitude": 48.3984, "longitude": 9.9916 }))
    };
    let at = || -> svc::TransitAt {
        de(json!({ "year": 2026, "month": 1, "day": 1, "hour": 12, "minute": 0,
                   "timezone": "Europe/Berlin", "latitude": 52.52, "longitude": 13.405 }))
    };
    let seed = svc::list_dashas().into_iter().find(|d| d.name == "Vimshottari").unwrap().seed;
    let opts = || -> svc::DashaOpts {
        de(json!({ "startingPoint": "Moon", "varga": "D1", "seed": seed, "backward": false }))
    };
    let maha = svc::get_dasha(birth(), "Vimshottari".into(), opts()).unwrap().remove(0);
    let search = |years: i32| -> svc::EphemerisSearchInput {
        de(json!({ "body": "Moon", "kind": "nakshatra", "target": "Ashwini", "startDate": "2000-01-01",
                   "endDate": format!("{}-01-01", 2000 + years), "ayanamsa": "Lahiri", "node": "Mean" }))
    };
    let rows: Vec<(&str, f64)> = vec![
        ("/v1/chart", time(20, || svc::cast_chart(birth()))),
        ("/v1/chart/mixed", time(20, || svc::mixed_chart(birth(), "D9".into(), "D10".into()))),
        ("/v1/transit", time(20, || svc::transit_chart(birth(), at()))),
        ("/v1/progression", time(20, || svc::progressed_chart(birth(), at(), de(json!({ "kind": "solar" }))))),
        ("/v1/lagna-transit", time(20, || svc::lagna_transit(birth(), "D9".into(), None))),
        ("/v1/tithi-pravesha", time(20, || svc::tithi_pravesha(birth(), 2026))),
        ("/v1/tajaka", time(20, || svc::tajaka_chart(birth(), 2026, None, None))),
        ("/v1/dasha", time(20, || svc::get_dasha(birth(), "Vimshottari".into(), opts()))),
        (
            "/v1/dasha/expand",
            time(20, || {
                svc::expand_dasha(
                    birth(),
                    "Vimshottari".into(),
                    opts(),
                    maha.span_start,
                    maha.span_end,
                    maha.lord.clone(),
                )
            }),
        ),
        ("/v1/dasha/conditional", time(20, || svc::assess_conditional_dashas(birth(), "D1".into(), None))),
        ("/v1/rasi-dasha", time(20, || svc::get_rasi_dasha(birth(), "Narayana".into(), None, None, None, None))),
        ("/v1/rasi-dasha/strengths", time(20, || svc::rasi_dasha_strengths(birth(), "Narayana".into(), None))),
        ("/v1/patyayini", time(20, || svc::get_patyayini(birth(), None))),
        ("/v1/shadbala", time(20, || svc::get_shadbala(birth()))),
        ("/v1/yogas", time(20, || svc::get_yogas(birth(), None, None))),
        ("/v1/bhava-chalit", time(20, || svc::get_bhava_chalit(birth(), "D1".into()))),
        ("/v1/chakras", time(20, || svc::get_chakras(birth()))),
        ("/v1/graha-details", time(20, || svc::graha_details(birth()))),
        ("/v1/pushkara", time(20, || svc::pushkara_table(birth(), None))),
        ("/v1/node-span", time(20, || svc::node_span(birth()))),
        ("/v1/deities", time(20, || svc::deities(birth(), None))),
        ("/v1/ephemeris-search (1 year, Moon)", time(5, || svc::search_ephemeris(search(1)))),
        ("/v1/ephemeris-search (10 years, Moon)", time(3, || svc::search_ephemeris(search(10)))),
    ];
    println!("| Endpoint | Median time |\n| --- | --- |");
    for (name, ms) in rows {
        println!("| `{name}` | {ms:.2} ms |");
    }
}
