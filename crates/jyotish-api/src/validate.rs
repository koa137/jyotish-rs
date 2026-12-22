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
