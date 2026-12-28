//! The `/v1` endpoints.

use axum::body::Bytes;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Map, Value};

use crate::validate::{self, field};
use crate::{error, run_calc, AppState, SOURCE_URL};
use jyotish_service as svc;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(root))
        .route("/v1/health", get(health))
        .route("/v1/options", get(options))
        .route("/v1/cities", get(cities))
        .route("/v1/chart", post(chart))
        .route("/v1/chart/mixed", post(mixed_chart))
        .route("/v1/transit", post(transit))
        .route("/v1/progression", post(progression))
        .route("/v1/lagna-transit", post(lagna_transit))
        .route("/v1/tithi-pravesha", post(tithi_pravesha))
        .route("/v1/tajaka", post(tajaka))
        .route("/v1/dasha", post(dasha))
        .route("/v1/dasha/expand", post(dasha_expand))
        .route("/v1/dasha/conditional", post(dasha_conditional))
        .route("/v1/rasi-dasha", post(rasi_dasha))
        .route("/v1/rasi-dasha/strengths", post(rasi_dasha_strengths))
        .route("/v1/patyayini", post(patyayini))
        .route("/v1/shadbala", post(shadbala))
        .route("/v1/yogas", post(yogas))
        .route("/v1/bhava-chalit", post(bhava_chalit))
        .route("/v1/chakras", post(chakras))
        .route("/v1/graha-details", post(graha_details))
        .route("/v1/pushkara", post(pushkara))
        .route("/v1/node-span", post(node_span))
        .route("/v1/deities", post(deities))
        .route("/v1/ephemeris-search", post(ephemeris_search))
        .route("/v1/dst-check", post(dst_check))
        .route("/v1/keys", post(crate::signup::signup))
        .route("/v1/billing/stripe", post(crate::billing::webhook))
}

/// Where the API docs are.
const DOCS_URL: &str = "https://github.com/koa137/jyotish-rs/blob/main/docs/API.md";

/// A person opening the API in a browser: to the sign-up page on the hosted
/// server (keys on), or to the docs on a self-hosted one.
async fn root(State(s): State<AppState>) -> axum::response::Redirect {
    if s.config.require_keys {
        axum::response::Redirect::temporary(&s.config.signup_url)
    } else {
        axum::response::Redirect::temporary(DOCS_URL)
    }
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

/// Define a POST endpoint: `$keys` are the body's allowed fields, `$birth`
/// the one holding birth details (validated), and `$call` the service call,
/// written with the parsed `birth` and `arg!(name)` for the other fields.
macro_rules! endpoint {
    ($name:ident, [$($key:literal),*], $birth:literal, |$b:ident, $m:ident| $call:expr) => {
        // The immediately-called closure lets `$call` use `?` and early returns.
        #[allow(clippy::redundant_closure_call)]
        async fn $name(State(s): State<AppState>, body: Bytes) -> Response {
            let $m = check!(validate::body(&body, &[$($key),*]));
            let $b = check!(birth_of(&$m, $birth));
            let call = check!((|| -> Result<_, String> { Ok($call) })());
            run_calc(&s, call).await
        }
    };
}

/// A typed field of the body map `$m`.
macro_rules! arg {
    ($m:ident, $name:literal) => {
        field(&$m, $name)?
    };
}

endpoint!(mixed_chart, ["birth", "base", "sub"], "birth", |b, m| {
    let (base, sub) = (arg!(m, "base"), arg!(m, "sub"));
    move || svc::mixed_chart(b, base, sub)
});
endpoint!(transit, ["natal", "at"], "natal", |b, m| {
    validate::at(&m)?;
    let at = arg!(m, "at");
    move || svc::transit_chart(b, at)
});
endpoint!(progression, ["birth", "at", "opts"], "birth", |b, m| {
    validate::at(&m)?;
    validate::progression_opts(&m)?;
    let (at, opts) = (arg!(m, "at"), arg!(m, "opts"));
    move || svc::progressed_chart(b, at, opts)
});
endpoint!(lagna_transit, ["birth", "varga", "base"], "birth", |b, m| {
    let (varga, base) = (arg!(m, "varga"), arg!(m, "base"));
    move || svc::lagna_transit(b, varga, base)
});
endpoint!(tithi_pravesha, ["birth", "year"], "birth", |b, m| {
    let year: i32 = arg!(m, "year");
    validate::year(year as i64)?;
    move || svc::tithi_pravesha(b, year)
});
endpoint!(tajaka, ["birth", "year", "opts", "month"], "birth", |b, m| {
    validate::tajaka(&m)?;
    let (year, opts, month): (i32, _, _) = (arg!(m, "year"), arg!(m, "opts"), arg!(m, "month"));
    validate::year(year as i64)?;
    move || svc::tajaka_chart(b, year, opts, month)
});
endpoint!(dasha, ["birth", "dasha", "opts"], "birth", |b, m| {
    let (dasha, opts) = (arg!(m, "dasha"), dasha_opts(&m)?);
    move || svc::get_dasha(b, dasha, opts)
});
endpoint!(dasha_expand, ["birth", "dasha", "opts", "spanStart", "spanEnd", "lord"], "birth", |b, m| {
    let (dasha, opts, lord) = (arg!(m, "dasha"), dasha_opts(&m)?, arg!(m, "lord"));
    let (start, end): (f64, f64) = (arg!(m, "spanStart"), arg!(m, "spanEnd"));
    // Spans are years from birth; a stateless server can't know the depth,
    // so the shortest period it will divide is a day.
    validate::span(start, end)?;
    move || svc::expand_dasha(b, dasha, opts, start, end, lord)
});
endpoint!(dasha_conditional, ["birth", "varga", "houseRule"], "birth", |b, m| {
    validate::house_rule(&m)?;
    let (varga, rule) = (arg!(m, "varga"), arg!(m, "houseRule"));
    move || svc::assess_conditional_dashas(b, varga, rule)
});
endpoint!(rasi_dasha, ["birth", "system", "annualDays", "overrides", "varga", "grahaOptions"], "birth", |b, m| {
    validate::rasi_dasha(&m)?;
    let (system, days, over) = (arg!(m, "system"), arg!(m, "annualDays"), arg!(m, "overrides"));
    let (varga, graha) = (arg!(m, "varga"), arg!(m, "grahaOptions"));
    move || svc::get_rasi_dasha(b, system, days, over, varga, graha)
});
endpoint!(rasi_dasha_strengths, ["birth", "system", "varga"], "birth", |b, m| {
    let (system, varga) = (arg!(m, "system"), arg!(m, "varga"));
    move || svc::rasi_dasha_strengths(b, system, varga)
});
endpoint!(patyayini, ["birth", "annualDays"], "birth", |b, m| {
    validate::annual_days(m.get("annualDays"))?;
    let days = arg!(m, "annualDays");
    move || svc::get_patyayini(b, days)
});
endpoint!(shadbala, ["birth"], "birth", |b, _m| move || svc::get_shadbala(b));
endpoint!(yogas, ["birth", "varga", "houses"], "birth", |b, m| {
    validate::yoga_houses(&m)?;
    let (varga, houses) = (arg!(m, "varga"), arg!(m, "houses"));
    move || svc::get_yogas(b, varga, houses)
});
endpoint!(bhava_chalit, ["birth", "varga"], "birth", |b, m| {
    let varga = arg!(m, "varga");
    move || svc::get_bhava_chalit(b, varga)
});
endpoint!(chakras, ["birth"], "birth", |b, _m| move || svc::get_chakras(b));
endpoint!(graha_details, ["birth"], "birth", |b, _m| move || svc::graha_details(b));
endpoint!(pushkara, ["birth", "varga"], "birth", |b, m| {
    let varga = arg!(m, "varga");
    move || svc::pushkara_table(b, varga)
});
endpoint!(node_span, ["birth"], "birth", |b, _m| move || svc::node_span(b));
endpoint!(deities, ["birth", "varga"], "birth", |b, m| {
    let varga = arg!(m, "varga");
    move || svc::deities(b, varga)
});

/// A dasha request's `opts`, with any nested `seedBirth` validated too.
fn dasha_opts(m: &Map<String, Value>) -> Result<svc::DashaOpts, String> {
    validate::dasha_opts(m)?;
    if let Some(seed) = m.get("opts").and_then(|o| o.get("seedBirth")).filter(|s| !s.is_null()) {
        validate::birth(seed).map_err(|e| format!("opts.seedBirth: {e}"))?;
    }
    field(m, "opts")
}

/// The ephemeris search's fields (its body is the search itself).
const SEARCH_FIELDS: &[&str] =
    &["body", "kind", "target", "startDate", "endDate", "ayanamsa", "node", "calc", "latitude", "longitude"];

async fn ephemeris_search(State(s): State<AppState>, body: Bytes) -> Response {
    let map = check!(validate::body(&body, SEARCH_FIELDS));
    let input: svc::EphemerisSearchInput =
        check!(serde_json::from_value(Value::Object(map)).map_err(|e| e.to_string()));
    check!(validate::search(&input, s.config.max_search_years));
    run_calc(&s, move || svc::search_ephemeris(input)).await
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DstCheck {
    timezone: String,
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    #[serde(default)]
    second: u32,
    #[serde(default)]
    calendar: Option<String>,
}

async fn dst_check(State(s): State<AppState>, body: Bytes) -> Response {
    let q: DstCheck = check!(serde_json::from_slice(&body).map_err(|e| e.to_string()));
    check!(validate::dst(&q.timezone, q.year, q.month, q.day, q.hour, q.minute, q.second, q.calendar.as_deref()));
    run_calc(&s, move || {
        Ok(svc::check_dst_warning(q.timezone, q.year, q.month, q.day, q.hour, q.minute, q.second, q.calendar))
    })
    .await
}
