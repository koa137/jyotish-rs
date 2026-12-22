//! The `/v1` endpoints.

use axum::body::Bytes;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Map, Value};

use crate::validate;
use crate::{error, run_calc, AppState, SOURCE_URL};
use jyotish_service as svc;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/health", get(health))
        .route("/v1/options", get(options))
        .route("/v1/cities", get(cities))
        .route("/v1/chart", post(chart))
}

async fn health() -> Json<Value> {
    Json(json!({ "status": "ok", "version": env!("CARGO_PKG_VERSION"), "source": SOURCE_URL }))
}

async fn options() -> Json<Value> {
    let calc_prefs: Vec<Value> = svc::CALC_PREFS
        .iter()
        .map(|(group, key, label, choices, default)| {
            json!({
                "group": group, "key": key, "label": label, "default": default,
                "choices": choices.iter().map(|(v, l)| json!({ "value": v, "label": l })).collect::<Vec<_>>(),
            })
        })
        .collect();
    Json(json!({
        "ayanamsas": svc::AYANAMSA_NAMES,
        "nodes": ["Mean", "True", "Custom:<0-1000>"],
        "karakaSchemes": [8, 7, 2, 3],
        "calendars": ["Gregorian", "Julian"],
        "sexes": ["Male", "Female"],
        "calcPrefs": calc_prefs,
        "vargaMethods": svc::list_varga_methods(),
        "dashas": svc::list_dashas(),
        "rasiDashas": svc::list_rasi_dashas(),
        "nakshatras": svc::list_nakshatras(),
        "deities": svc::deity_options(),
    }))
}

#[derive(Deserialize)]
struct CityQuery {
    q: String,
    limit: Option<usize>,
}

async fn cities(Query(q): Query<CityQuery>) -> Json<Vec<svc::CityDto>> {
    Json(svc::search_cities(q.q, Some(q.limit.unwrap_or(8).min(50))))
}

/// The validated `birth` (or another key holding birth details) of a body.
pub(crate) fn birth_of(map: &Map<String, Value>, key: &str) -> Result<svc::BirthInput, String> {
    validate::birth(map.get(key).ok_or_else(|| format!("\"{key}\" is required."))?)
}

/// Unwrap a request check, or answer 400 with its message.
macro_rules! check {
    ($e:expr) => {
        match $e {
            Ok(v) => v,
            Err(msg) => return error(StatusCode::BAD_REQUEST, msg),
        }
    };
}

async fn chart(State(s): State<AppState>, body: Bytes) -> Response {
    let map = check!(validate::body(&body, &["birth"]));
    let birth = check!(birth_of(&map, "birth"));
    run_calc(&s, move || svc::cast_chart(birth)).await
}
