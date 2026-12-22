//! Strict checks on request bodies. The app trusts its own input and falls
//! back quietly (an unknown ayanamsa casts Lahiri); an API caller who misspells
//! an option gets a 400 naming it instead.

use jyotish_service::{list_varga_methods, BirthInput, AYANAMSA_NAMES, CALC_PREFS};
use serde_json::{Map, Value};

/// The fields a `birth` object may carry.
pub const BIRTH_FIELDS: &[&str] = &[
    "year", "month", "day", "hour", "minute", "second", "timezone", "latitude", "longitude", "ayanamsa", "node",
    "varga_methods", "karaka_scheme", "calc", "calendar", "sex",
];

/// Parse a request body as a JSON object with only `allowed` keys.
pub fn body(bytes: &[u8], allowed: &[&str]) -> Result<Map<String, Value>, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|e| format!("The body isn't valid JSON: {e}"))?;
    let Value::Object(map) = value else {
        return Err("The body must be a JSON object.".into());
    };
    only(&map, allowed, "the request")?;
    Ok(map)
}

/// Refuse keys outside `allowed`, naming the first.
fn only(map: &Map<String, Value>, allowed: &[&str], what: &str) -> Result<(), String> {
    match map.keys().find(|k| !allowed.contains(&k.as_str())) {
        Some(k) => Err(format!("Unknown field \"{k}\" in {what}; expected one of: {}.", allowed.join(", "))),
        None => Ok(()),
    }
}

/// Deserialize field `name` of `map` (absent → JSON null).
pub fn field<T: serde::de::DeserializeOwned>(map: &Map<String, Value>, name: &str) -> Result<T, String> {
    serde_json::from_value(map.get(name).cloned().unwrap_or(Value::Null)).map_err(|e| format!("\"{name}\": {e}"))
}

/// Check a `birth` object and parse it.
pub fn birth(raw: &Value) -> Result<BirthInput, String> {
    let Value::Object(map) = raw else {
        return Err("\"birth\" must be an object with the birth details.".into());
    };
    only(map, BIRTH_FIELDS, "\"birth\"")?;
    let birth: BirthInput = serde_json::from_value(raw.clone()).map_err(|e| format!("\"birth\": {e}"))?;
    if let Some(a) = &birth.ayanamsa {
        if !AYANAMSA_NAMES.contains(&a.as_str()) {
            return Err(format!("Unknown ayanamsa \"{a}\"; see /v1/options for the names."));
        }
    }
    if let Some(n) = &birth.node {
        let ok = n == "Mean"
            || n == "True"
            || n.strip_prefix("Custom:").and_then(|p| p.parse::<u32>().ok()).is_some_and(|p| p <= 1000);
        if !ok {
            return Err(format!("Unknown node \"{n}\"; use Mean, True or Custom:<0-1000>."));
        }
    }
    if let Some(calc) = &birth.calc {
        for (key, value) in calc {
            let Some((_, _, _, choices, _)) = CALC_PREFS.iter().find(|p| p.1 == key) else {
                return Err(format!("Unknown calc preference \"{key}\"; see /v1/options."));
            };
            if !choices.iter().any(|(v, _)| v == value) {
                return Err(format!("calc preference \"{key}\" can't be {value}; see /v1/options."));
            }
        }
    }
    if let Some(methods) = &birth.varga_methods {
        let known = list_varga_methods();
        for (code, m) in methods {
            let Some(info) = known.iter().find(|i| &i.varga == code) else {
                return Err(format!("varga_methods: \"{code}\" has no calculation methods; see /v1/options."));
            };
            if !info.methods.iter().any(|(n, ..)| n == m) {
                return Err(format!("varga_methods: {code} has no method {m}; see /v1/options."));
            }
        }
    }
    if let Some(k) = birth.karaka_scheme {
        if ![2, 3, 7, 8].contains(&k) {
            return Err(format!("karaka_scheme must be 8, 7, 2 or 3, not {k}."));
        }
    }
    if let Some(c) = &birth.calendar {
        if c != "Gregorian" && c != "Julian" {
            return Err(format!("calendar must be Gregorian or Julian, not \"{c}\"."));
        }
    }
    if let Some(s) = &birth.sex {
        if s != "Male" && s != "Female" {
            return Err(format!("sex must be Male or Female, not \"{s}\"."));
        }
    }
    if !(-90.0..=90.0).contains(&birth.latitude) {
        return Err(format!("latitude must be between -90 and 90, not {}.", birth.latitude));
    }
    if !(-180.0..=180.0).contains(&birth.longitude) {
        return Err(format!("longitude must be between -180 and 180, not {}.", birth.longitude));
    }
    jyotish_service::parse_zone(&birth.timezone).map_err(|e| format!("timezone: {e}"))?;
    Ok(birth)
}

/// Check an ephemeris search: known ayanamsa, node and calc preferences, and
/// a date range no longer than `max_years`.
pub fn search(input: &jyotish_service::EphemerisSearchInput, max_years: u32) -> Result<(), String> {
    if !AYANAMSA_NAMES.contains(&input.ayanamsa.as_str()) {
        return Err(format!("Unknown ayanamsa \"{}\"; see /v1/options for the names.", input.ayanamsa));
    }
    let mut probe = serde_json::json!({
        "year": 2000, "month": 1, "day": 1, "hour": 0, "minute": 0, "timezone": "UTC",
        "latitude": input.latitude.unwrap_or(0.0), "longitude": input.longitude.unwrap_or(0.0),
        "node": input.node,
    });
    if let Some(calc) = &input.calc {
        probe["calc"] = serde_json::json!(calc);
    }
    birth(&probe)?;
    let date = |s: &str, what: &str| {
        chrono_date(s).ok_or_else(|| format!("{what} must be a date like 2026-01-31, not \"{s}\"."))
    };
    let (start, end) = (date(&input.start_date, "startDate")?, date(&input.end_date, "endDate")?);
    let days = end - start;
    if days < 0 {
        return Err("endDate is before startDate.".into());
    }
    if days as f64 > max_years as f64 * 365.2425 {
        return Err(format!("A search can cover at most {max_years} years."));
    }
    Ok(())
}

/// Days since the epoch for a `YYYY-MM-DD` date (proleptic Gregorian).
fn chrono_date(s: &str) -> Option<i64> {
    let mut parts = s.splitn(3, '-');
    let (y, m, d): (i64, i64, i64) =
        (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    // Days from civil (Howard Hinnant's algorithm).
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146097 + doe - 719468)
}
