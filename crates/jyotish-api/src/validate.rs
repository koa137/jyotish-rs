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

/// The object at `map[key]` (absent or null → `None`), with only `allowed`
/// keys.
fn nested<'a>(
    map: &'a Map<String, Value>,
    key: &str,
    allowed: &[&str],
) -> Result<Option<&'a Map<String, Value>>, String> {
    match map.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Object(o)) => {
            only(o, allowed, &format!("\"{key}\""))?;
            Ok(Some(o))
        }
        Some(_) => Err(format!("\"{key}\" must be an object.")),
    }
}

/// `obj[field]`, if present, is one of `values`.
fn one_of(obj: Option<&Map<String, Value>>, what: &str, field: &str, values: &[&str]) -> Result<(), String> {
    match obj.and_then(|o| o.get(field)) {
        None | Some(Value::Null) => Ok(()),
        Some(Value::String(s)) if values.contains(&s.as_str()) => Ok(()),
        Some(v) => Err(format!("{what}.{field} must be one of {}, not {v}.", values.join(", "))),
    }
}

/// A moment and place (`at` of transits and progressions): known keys, and a
/// latitude and longitude on the Earth.
pub fn at(map: &Map<String, Value>) -> Result<(), String> {
    let Some(at) = nested(
        map,
        "at",
        &["year", "month", "day", "hour", "minute", "second", "timezone", "latitude", "longitude"],
    )?
    else {
        return Err("\"at\" is required.".into());
    };
    let num = |k: &str| at.get(k).and_then(Value::as_f64);
    if num("latitude").is_some_and(|l| !(-90.0..=90.0).contains(&l)) {
        return Err("at.latitude must be between -90 and 90.".into());
    }
    if num("longitude").is_some_and(|l| !(-180.0..=180.0).contains(&l)) {
        return Err("at.longitude must be between -180 and 180.".into());
    }
    if let Some(Value::String(z)) = at.get("timezone") {
        jyotish_service::parse_zone(z).map_err(|e| format!("at.timezone: {e}"))?;
    }
    Ok(())
}

/// A year inside the ephemeris's range.
pub fn year(y: i64) -> Result<(), String> {
    if (-3000..=3000).contains(&y) {
        Ok(())
    } else {
        Err(format!("year must be between -3000 and 3000, not {y}."))
    }
}

/// A dasha year length in days, if given: finite and between 1 and 1000.
pub fn annual_days(v: Option<&Value>) -> Result<(), String> {
    match v {
        None | Some(Value::Null) => Ok(()),
        Some(v) => match v.as_f64() {
            Some(d) if d.is_finite() && (1.0..=1000.0).contains(&d) => Ok(()),
            _ => Err(format!("annualDays must be a number of days between 1 and 1000, not {v}.")),
        },
    }
}

/// A nakshatra/graha dasha's `opts`.
pub fn dasha_opts(map: &Map<String, Value>) -> Result<(), String> {
    let opts = nested(
        map,
        "opts",
        &[
            "startingPoint", "varga", "seed", "backward", "antarOrder", "antizodiacal", "annualDays", "seedBirth",
            "seedShift",
        ],
    )?;
    annual_days(opts.and_then(|o| o.get("annualDays")))
}

/// A progression's `opts`.
pub fn progression_opts(map: &Map<String, Value>) -> Result<(), String> {
    nested(map, "opts", &["kind", "varga", "dasha", "seedBody"]).map(|_| ())
}

/// A Tajaka request: `opts`, `year` and `month` (0 = the annual chart,
/// 1–11 that year's monthly charts).
pub fn tajaka(map: &Map<String, Value>) -> Result<(), String> {
    let opts = nested(map, "opts", &["motion", "solarYear", "muntha"])?;
    one_of(opts, "opts", "motion", &["exact", "mean"])?;
    one_of(opts, "opts", "solarYear", &["tropical", "sidereal"])?;
    one_of(opts, "opts", "muntha", &["varga", "rasi"])?;
    if let Some(m) = map.get("month").filter(|m| !m.is_null()) {
        if m.as_u64().is_none_or(|m| m > 11) {
            return Err(format!("month must be 0 (the annual chart) to 11, not {m}."));
        }
    }
    Ok(())
}

/// A rasi dasha's `overrides`, `grahaOptions` and `annualDays`.
pub fn rasi_dasha(map: &Map<String, Value>) -> Result<(), String> {
    let o = nested(
        map,
        "overrides",
        &["aquariusLord", "scorpioLord", "start", "startException", "stronger", "exceptions", "charaSeed"],
    )?;
    if let Some(o) = o {
        if let Some(s) = o.get("start").filter(|s| !s.is_null()) {
            if s.as_u64().is_none_or(|s| s >= 12) {
                return Err(format!("overrides.start must be a sign index 0–11, not {s}."));
            }
        }
        if let Some(list) = o.get("stronger").filter(|s| !s.is_null()) {
            let items = list.as_array().ok_or("overrides.stronger must be a list.")?;
            if items.len() > 6 {
                return Err("overrides.stronger has at most 6 entries (one per sign pair).".into());
            }
            for (i, s) in items.iter().enumerate() {
                if !s.is_null() && s.as_u64().is_none_or(|s| s as usize != i && s as usize != i + 6) {
                    return Err(format!("overrides.stronger[{i}] must be {i}, {} or null, not {s}.", i + 6));
                }
            }
        }
        if o.get("exceptions").and_then(Value::as_array).is_some_and(|e| e.len() > 6) {
            return Err("overrides.exceptions has at most 6 entries (one per sign pair).".into());
        }
    }
    graha_options(map)?;
    annual_days(map.get("annualDays"))
}

/// A graha dasha's `grahaOptions`.
pub fn graha_options(map: &Map<String, Value>) -> Result<(), String> {
    let g = nested(
        map,
        "grahaOptions",
        &[
            "moolaLagna",
            "moolaMoon",
            "moolaSun",
            "moolaZeroCorrection",
            "naisargikaNoLordAntar",
            "naisargikaNo310",
            "naisargikaNo261112",
            "taraDefinition",
            "taraNakshatraDirection",
            "taraSesham",
        ],
    )?;
    one_of(g, "grahaOptions", "taraDefinition", &["rath", "parasara"])?;
    one_of(g, "grahaOptions", "taraSesham", &["moon", "none", "reversed"])
}

/// The conditional-dasha house rule, if given.
pub fn house_rule(map: &Map<String, Value>) -> Result<(), String> {
    match map.get("houseRule") {
        None | Some(Value::Null) => Ok(()),
        Some(Value::String(s)) if ["rao", "sign", "chalit", "either"].contains(&s.as_str()) => Ok(()),
        Some(v) => Err(format!("houseRule must be rao, sign, chalit or either, not {v}.")),
    }
}

/// How yogas read houses, if given.
pub fn yoga_houses(map: &Map<String, Value>) -> Result<(), String> {
    match map.get("houses") {
        None | Some(Value::Null) => Ok(()),
        Some(Value::String(s)) if ["rasi", "chalit", "both"].contains(&s.as_str()) => Ok(()),
        Some(v) => Err(format!("houses must be rasi, chalit or both, not {v}.")),
    }
}

/// A dasha period to divide: finite, in order, within 1000 years of birth,
/// and at least a day long.
pub fn span(start: f64, end: f64) -> Result<(), String> {
    if !(start.is_finite() && end.is_finite() && start.abs() <= 1000.0 && end.abs() <= 1000.0 && start < end) {
        return Err(
            "spanStart and spanEnd must be years from birth (within ±1000), with spanStart < spanEnd.".into()
        );
    }
    if (end - start) * 365.2425 < 1.0 {
        return Err("Periods shorter than a day aren't divided further.".into());
    }
    Ok(())
}

/// The DST check's date, time and calendar.
#[allow(clippy::too_many_arguments)]
pub fn dst(
    timezone: &str,
    y: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
    calendar: Option<&str>,
) -> Result<(), String> {
    jyotish_service::parse_zone(timezone).map_err(|e| format!("timezone: {e}"))?;
    year(y as i64)?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 || second > 59 {
        return Err("month, day, hour, minute and second must be a real date and time.".into());
    }
    if calendar.is_some_and(|c| c != "Gregorian" && c != "Julian") {
        return Err("calendar must be Gregorian or Julian.".into());
    }
    Ok(())
}
