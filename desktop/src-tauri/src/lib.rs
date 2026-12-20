//! Tauri backend for jyotish-rs: exposes the calculation engine to the UI.

use std::collections::BTreeMap;

use chrono::Datelike;
use jyotish_chart::{
    cast_chart as engine_cast, panchanga as compute_panchanga, BirthData, Chart, Panchanga, Tz, Zone,
};
use jyotish_core::jaimini_strength::StrengthOverrides;
use jyotish_core::{
    chara_karakas, varga_position, varga_position_with, Ayanamsa, BodyPlacement, Calendar, Graha, KarakaScheme,
    Nakshatra, Rashi, Varga, VargaPlacements,
};
use jyotish_ephemeris::{
    ayanamsa_value, compute_grahas, dasha_mahadashas, dasha_subdivide, graha_position, julian_day_ut,
    lagna as compute_lagna, scheme_by_name, DashaScheme, NodeModel, Reckoning, Settings, SCHEMES,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::menu::{CheckMenuItem, CheckMenuItemBuilder, MenuBuilder, MenuItemBuilder, Submenu, SubmenuBuilder};
use tauri::{AppHandle, Emitter, Manager, Wry};

/// Birth data sent from the UI. Local wall-clock components plus an IANA time
/// zone name (e.g. `"Asia/Kolkata"`) and place. `ayanamsa` is a scheme name
/// (see [`ayanamsa_from_name`]); absent means Lahiri.
#[derive(Debug, Clone, Deserialize)]
struct BirthInput {
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    #[serde(default)]
    second: u32,
    timezone: String,
    latitude: f64,
    longitude: f64,
    #[serde(default)]
    ayanamsa: Option<String>,
    #[serde(default)]
    node: Option<String>,
    /// Per-varga calculation method (varga code → method number); a varga absent
    /// from the map uses method 1 (its traditional/standard calculation).
    #[serde(default)]
    varga_methods: Option<BTreeMap<String, u8>>,
    /// Chara-karaka scheme: 8 (the default), 7, 2 (seven, PK merged with MK) or
    /// 3 (Parasara's mixed 7/8).
    #[serde(default)]
    karaka_scheme: Option<u8>,
    /// Calculation preferences (key from [`CALC_PREFS`] → value); a key absent
    /// from the map takes its default.
    #[serde(default)]
    calc: Option<BTreeMap<String, u8>>,
    /// The calendar the date is written in: "Gregorian" (the default) or
    /// "Julian" (dates before 1582, and later where the switch came later).
    #[serde(default)]
    calendar: Option<String>,
    /// The native's sex, "Male" or "Female"; absent when not recorded. Only
    /// the yogas that read differently for men and women use it.
    #[serde(default)]
    sex: Option<String>,
}

/// Jagannatha Hora's calculation preferences that the app supports, keyed by
/// JHora's own preference names: `(menu group, key, label, choices, default)`.
/// The defaults are the configuration our JHora reference charts match. The
/// single source of truth for the native menu and the engine settings.
const CALC_PREFS: &[(&str, &str, &str, &[(u8, &str)], u8)] = &[
    ("Planet Positions", "TopocentricPositions", "Reference", &[(0, "Geocentric"), (1, "Topocentric")], 0),
    ("Planet Positions", "TruePositions", "Positions", &[(1, "True positions"), (0, "Apparent positions")], 1),
    ("Planet Positions", "Nutation", "Nutation", &[(1, "Use nutation"), (0, "Don't use nutation")], 1),
    (
        "Planet Positions",
        "ApparentRefraction",
        "Refraction (apparent positions)",
        &[(0, "Don't use refraction"), (1, "Use refraction")],
        0,
    ),
    (
        "Planet Positions",
        "AscendantMethod",
        "Lagna",
        &[
            (0, "As JHora (tropical ascendant, planets' ayanamsa, nutation)"),
            (1, "Swiss Ephemeris sidereal ascendant"),
        ],
        0,
    ),
    (
        "Planet Positions",
        "Aberration",
        "Annual aberration (apparent positions)",
        &[(1, "Use annual aberration of light"), (0, "Don't use annual aberration")],
        1,
    ),
    (
        "Planet Positions",
        "GravDeflection",
        "Gravitational deflection (apparent positions)",
        &[(1, "Use gravitational deflection"), (0, "Don't use gravitational deflection")],
        1,
    ),
    (
        "Sunrise",
        "SunriseDefinition",
        "Sunrise",
        &[
            (0, "Centre of the Sun's disc truly on the horizon"),
            (1, "Tip of the Sun's disc truly on the horizon"),
            (2, "Tip of the Sun's disc appears on the horizon"),
            (3, "Centre of the Sun's disc appears on the horizon"),
        ],
        0,
    ),
    (
        "Sunrise",
        "ContinuousSpecialLagnas",
        "Bhava, hora and ghati lagnas",
        &[(1, "From the birth Sun (continuous)"), (0, "From the Sun at sunrise (traditional)")],
        1,
    ),
    (
        "Upagrahas",
        "UpagrahaDayDefinition",
        "Day and night",
        &[(0, "Start at sunrise and sunset"), (1, "Start at 6 am and 6 pm local mean time")],
        0,
    ),
    ("Upagrahas", "GulikaInSaturnPortion", "Gulika's portion", &[(1, "Saturn's"), (0, "The eighth")], 1),
    ("Upagrahas", "GulikaRise", "Gulika rises at the", &[(0, "Beginning"), (1, "Middle"), (2, "End")], 0),
    ("Upagrahas", "MandiInSaturnPortion", "Mandi's portion", &[(1, "Saturn's"), (0, "The eighth")], 1),
    ("Upagrahas", "MandiRise", "Mandi rises at the", &[(0, "Beginning"), (1, "Middle"), (2, "End")], 1),
    ("Upagrahas", "KaalaRise", "Kaala, Mrityu etc rise at the", &[(0, "Beginning"), (1, "Middle"), (2, "End")], 1),
    (
        "Arudhas",
        "ExceptionsInBhavaArudhas",
        "Exceptions (never in the house or its 7th)",
        &[(1, "Use the exceptions"), (0, "Don't use the exceptions")],
        1,
    ),
    (
        "Arudhas",
        "NodesInArudhas",
        "Rahu and Ketu as lords of Aquarius and Scorpio",
        &[(1, "When stronger than Saturn and Mars"), (0, "Never")],
        1,
    ),
    (
        "Bhagas",
        "PushkaraBhagaJP",
        "Pushkara bhagas",
        &[(1, "Jataka Parijata's definition"), (0, "Sri C.S. Patel's definition")],
        1,
    ),
    (
        "Bhagas",
        "MBTablePreference",
        "Moon's mrityu bhagas",
        &[(0, "Saravali, Jataka Parijata, Sarvartha Chintamani"), (1, "Phala Deepika, Brihat Prajapatyam")],
        0,
    ),
    (
        "Bhagas",
        "MBLocationPreference",
        "Mrityu bhaga region (e.g. for 19°)",
        &[(0, "Starts there (19°–20°)"), (1, "Centred on it (18.5°–19.5°)"), (2, "The 19th degree (18°–19°)")],
        2,
    ),
    (
        "Ashtakavarga",
        "AVMoon9FromMoon",
        "Moon in the 9th from the Moon",
        &[(1, "Benefic (Parasara)"), (0, "Malefic (Varahamihira)")],
        1,
    ),
    (
        "Ashtakavarga",
        "AVMoon9FromMars",
        "Moon in the 9th from Mars",
        &[(1, "Malefic (Parasara)"), (0, "Benefic (Varahamihira)")],
        1,
    ),
    (
        "Ashtakavarga",
        "AVMoon2FromJupiter",
        "Moon in the 2nd from Jupiter",
        &[(1, "Benefic (Parasara)"), (0, "Malefic (Varahamihira)")],
        1,
    ),
    (
        "Ashtakavarga",
        "AVMoon12FromJupiter",
        "Moon in the 12th from Jupiter",
        &[(1, "Malefic (Parasara)"), (0, "Benefic (Varahamihira)")],
        1,
    ),
    (
        "Ashtakavarga",
        "AVVenus4FromMars",
        "Venus in the 4th from Mars",
        &[(1, "Benefic (Parasara)"), (0, "Malefic (Varahamihira)")],
        1,
    ),
    (
        "Ashtakavarga",
        "AVVenus5FromMars",
        "Venus in the 5th from Mars",
        &[(1, "Malefic (Parasara)"), (0, "Benefic (Varahamihira)")],
        1,
    ),
    (
        "Ashtakavarga",
        "EightAVInSAV",
        "Sarvashtakavarga",
        &[(0, "Seven ashtakavargas (planets)"), (1, "Eight ashtakavargas (with the lagna's)")],
        0,
    ),
    (
        "Ashtakavarga",
        "BhavaDrivenSarvaAshtakaVarga",
        "Sarvashtakavarga totals",
        &[(0, "By signs"), (1, "By houses from each reference")],
        0,
    ),
    (
        "Divisional Charts",
        "Use1DegInD30ForDivLong",
        "D-30 longitudes",
        &[(1, "Map each 1° of the rasi to 30° (JHora)"), (0, "Progress through the trimsamsa band")],
        1,
    ),
    (
        "Dashas",
        "CharaDasaExaltationException",
        "Chara dasa: exalted or debilitated lord",
        &[(1, "One year more / less (JHora's default)"), (0, "No adjustment")],
        1,
    ),
    ("Upagrahas", "VyatipataMethod", "Vyatipata", &[(0, "360° − Dhuma"), (1, "Dhuma + 53°20′")], 0),
    (
        "Houses",
        "HouseTypeWanted",
        "House system (bhava/chalit chakra)",
        &[
            (1, "Equal houses (30 deg each)"),
            (0, "Each rasi is a house"),
            (2, "Equal houses based on nakshatra padas (9 padas each)"),
            (3, "Porphyry houses (Sripathi)"),
            (4, "Placidus houses (KP/Krishnamoorthy)"),
            (5, "Koch houses"),
            (6, "Regiomontanus houses"),
            (7, "Campanus houses"),
            (8, "Axial rotation system houses"),
            (9, "Polich/Page (topocentric system) houses"),
            (10, "Alcabitus houses"),
        ],
        1,
    ),
    (
        "Houses",
        "HouseCuspsInMiddle",
        "Lagna in the first house",
        &[(1, "Lagna is in the middle of the first house"), (0, "Lagna is at the beginning of the first house")],
        1,
    ),
    (
        "Houses",
        "HousesFromNodesReversed",
        "Bhavas from Rahu and Ketu",
        &[(1, "Reckoned anti-zodiacally"), (0, "Reckoned zodiacally")],
        1,
    ),
    (
        "Houses",
        "BhavaChartRef",
        "Reference for the bhava/chalit chakra",
        &[
            (0, "Lagna"),
            (1, "Sun"),
            (2, "Moon"),
            (3, "Mars"),
            (4, "Mercury"),
            (5, "Jupiter"),
            (6, "Venus"),
            (7, "Saturn"),
            (8, "Rahu"),
            (9, "Ketu"),
        ],
        0,
    ),
];

/// One of JHora's two calculation presets — "Restore Default Calculation
/// Options" and "Set Calculation Options as recommended by author" — as the
/// app's settings. Read from JHora's preset routines; settings the app doesn't
/// model are left out.
struct CalcPreset {
    calc: &'static [(&'static str, u8)],
    ayanamsa: &'static str,
    node: &'static str,
    karaka: u8,
    arudha_mode: &'static str,
    vargas: &'static [(&'static str, u8)],
    /// Tara dasa by Parasara's definition (else Pt Sanjay Rath's).
    tara_parasara: bool,
}

/// Preferences both presets set alike.
const PRESET_COMMON: &[(&str, u8)] = &[
    ("TopocentricPositions", 0),
    ("TruePositions", 1),
    ("Nutation", 1),
    ("ApparentRefraction", 0),
    ("AscendantMethod", 0),
    ("Aberration", 1),
    ("GravDeflection", 1),
    ("SunriseDefinition", 0),
    ("UpagrahaDayDefinition", 0),
    ("GulikaInSaturnPortion", 1),
    ("GulikaRise", 0),
    ("MandiInSaturnPortion", 1),
    ("MandiRise", 1),
    ("KaalaRise", 1),
    ("VyatipataMethod", 0),
    ("ExceptionsInBhavaArudhas", 1),
    ("NodesInArudhas", 1),
    ("PushkaraBhagaJP", 1),
    ("MBTablePreference", 0),
    ("MBLocationPreference", 2),
    ("AVMoon9FromMoon", 1),
    ("AVMoon9FromMars", 1),
    ("AVMoon2FromJupiter", 1),
    ("AVMoon12FromJupiter", 1),
    ("AVVenus4FromMars", 1),
    ("AVVenus5FromMars", 1),
    ("BhavaDrivenSarvaAshtakaVarga", 0),
    ("Use1DegInD30ForDivLong", 1),
];

/// JHora's "Restore Default Calculation Options".
const PRESET_DEFAULT: CalcPreset = CalcPreset {
    calc: &[("ContinuousSpecialLagnas", 0), ("CharaDasaExaltationException", 1)],
    // JHora's default is its "True Lahiri/Chitrapaksha"; the app uses Lahiri.
    ayanamsa: "Lahiri",
    node: "Mean",
    karaka: 8,
    arudha_mode: "sign",
    // Both presets use the Uma-Shambhu hora; every other varga its first method.
    vargas: &[("D2", 2)],
    tara_parasara: false,
};

/// JHora's "Set Calculation Options as recommended by author" (P.V.R.
/// Narasimha Rao), with his mixed 7/8 chara-karaka scheme.
const PRESET_AUTHOR: CalcPreset = CalcPreset {
    calc: &[("ContinuousSpecialLagnas", 1), ("CharaDasaExaltationException", 0)],
    ayanamsa: "PushyaPaksha",
    node: "True",
    karaka: 3,
    arudha_mode: "degree",
    // JHora's author preset, except D-10 (6-9) and D-20 (Rev), set by the user.
    vargas: &[("D2", 2), ("D3", 5), ("D7", 2), ("D10", 3), ("D16", 3), ("D20", 3), ("D24", 2), ("D60", 4)],
    tara_parasara: true,
};

/// A preset as the frontend applies it: every calculation preference, every
/// varga's method, and the ayanamsa / node / karaka / arudha settings.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct CalcPresetPayload {
    calc: BTreeMap<String, u8>,
    ayanamsa: String,
    node: String,
    karaka_scheme: u8,
    arudha_mode: String,
    varga_methods: BTreeMap<String, u8>,
    tara_parasara: bool,
}

fn preset_payload(p: &CalcPreset) -> CalcPresetPayload {
    let mut calc: BTreeMap<String, u8> = CALC_PREFS.iter().map(|c| (c.1.to_string(), c.4)).collect();
    for (k, v) in PRESET_COMMON.iter().chain(p.calc) {
        calc.insert(k.to_string(), *v);
    }
    let mut varga_methods: BTreeMap<String, u8> =
        VARGA_METHODS.iter().map(|(code, _)| (code.to_string(), 1)).collect();
    for (code, m) in p.vargas {
        varga_methods.insert(code.to_string(), *m);
    }
    CalcPresetPayload {
        calc,
        ayanamsa: p.ayanamsa.into(),
        node: p.node.into(),
        karaka_scheme: p.karaka,
        arudha_mode: p.arudha_mode.into(),
        varga_methods,
        tara_parasara: p.tara_parasara,
    }
}

/// A calculation preference's value for this chart (its default if unset).
fn calc_pref(birth: &BirthInput, key: &str) -> u8 {
    birth
        .calc
        .as_ref()
        .and_then(|m| m.get(key).copied())
        .or_else(|| CALC_PREFS.iter().find(|p| p.1 == key).map(|p| p.4))
        .unwrap_or(0)
}

/// The divisional-longitude options from the chart's preferences.
fn varga_options(birth: &BirthInput) -> jyotish_core::VargaOptions {
    jyotish_core::VargaOptions { d30_one_degree: calc_pref(birth, "Use1DegInD30ForDivLong") == 1 }
}

/// The ashtakavarga options from the chart's preferences.
fn ashtakavarga_options(birth: &BirthInput) -> jyotish_core::AshtakavargaOptions {
    let keys = [
        "AVMoon9FromMoon",
        "AVMoon9FromMars",
        "AVMoon2FromJupiter",
        "AVMoon12FromJupiter",
        "AVVenus4FromMars",
        "AVVenus5FromMars",
    ];
    jyotish_core::AshtakavargaOptions {
        parasara: keys.map(|k| calc_pref(birth, k) == 1),
        lagna_in_sav: calc_pref(birth, "EightAVInSAV") == 1,
        by_houses: calc_pref(birth, "BhavaDrivenSarvaAshtakaVarga") == 1,
    }
}

/// The arudha options from the chart's preferences.
fn arudha_options(birth: &BirthInput) -> jyotish_core::ArudhaOptions {
    jyotish_core::ArudhaOptions {
        exceptions: calc_pref(birth, "ExceptionsInBhavaArudhas") == 1,
        nodes_as_lords: calc_pref(birth, "NodesInArudhas") == 1,
    }
}

/// The upagraha / special-lagna options from the chart's preferences.
fn upagraha_options(birth: &BirthInput) -> jyotish_chart::UpagrahaOptions {
    use jyotish_chart::RisePoint;
    let rise = |key: &str| match calc_pref(birth, key) {
        0 => RisePoint::Beginning,
        1 => RisePoint::Middle,
        _ => RisePoint::End,
    };
    jyotish_chart::UpagrahaOptions {
        gulika_in_saturn_portion: calc_pref(birth, "GulikaInSaturnPortion") == 1,
        mandi_in_saturn_portion: calc_pref(birth, "MandiInSaturnPortion") == 1,
        gulika_rise: rise("GulikaRise"),
        mandi_rise: rise("MandiRise"),
        others_rise: rise("KaalaRise"),
        day_from_6am: calc_pref(birth, "UpagrahaDayDefinition") == 1,
        vyatipata_from_dhuma: calc_pref(birth, "VyatipataMethod") == 1,
        continuous_special_lagnas: calc_pref(birth, "ContinuousSpecialLagnas") == 1,
    }
}

/// Map a karaka-scheme count (7 or 8) to the engine enum; default 8.
fn karaka_scheme_of(count: Option<u8>) -> KarakaScheme {
    match count {
        Some(7) => KarakaScheme::Seven,
        Some(2) => KarakaScheme::SevenPkWithMk,
        Some(3) => KarakaScheme::Mixed,
        _ => KarakaScheme::Eight,
    }
}

/// The available calculation methods for each varga (varga code → `(number,
/// label)`), method 1 being the traditional/standard one. The single source of
/// truth for the native menu and the `list_varga_methods` command. Vargas absent
/// here have only the standard method.
// JHora exposes different method sets per varga. For the "cyclic" vargas the
// verified options are the traditional default and Parivritti cyclic (Ojha);
// their traditional even-sign-reversal variants are not yet implemented.
// Each method is `(number, full label, short badge code)`. The full label is
// shown in the native Calculation → Varga Methods menu; the short code is shown on the
// on-chart badge (with the full label as its tooltip). Method 1 (traditional)
// never shows a badge, so its short code is empty.
const OJHA: &[(u8, &str, &str)] = &[(1, "Traditional Parasara", ""), (2, "Parivritti (Ojha)", "PV")];
const VARGA_METHODS: &[(&str, &[(u8, &str, &str)])] = &[
    (
        "D2",
        &[
            (1, "Traditional Parasara (Cn-Le)", ""),
            (2, "Uma-Shambhu (re-interpreted)", "US"),
            (3, "Parivritti-dwaya (bi-cyclical)", "PVd"),
            (4, "Somanatha", "SN"),
            (5, "Raman", "RA"),
            (6, "Jagannatha", "JG"),
            (7, "Samasaptaka", "SS"),
            (8, "Mandooka", "Md"),
            (9, "Kashinatha", "KN"),
            (10, "Labha Mandooka", "LM"),
            (11, "Raman (SJC modified)", "RmM"),
            (12, "Niranjan", "Ni"),
            (13, "Niranjan (SJC modified)", "NiM"),
        ],
    ),
    (
        "D3",
        &[
            (1, "Standard Parasara", ""),
            (2, "Parivritti-traya", "PVt"),
            (3, "Somanatha", "SN"),
            (4, "Jagannatha", "JG"),
            (5, "Uma-Shambhu", "US"),
        ],
    ),
    ("D4", OJHA),
    (
        "D7",
        &[
            (1, "Traditional (even 7th, forward)", ""),
            (2, "Even from 7th, reverse", "7-1"),
            (3, "Even reverse, ends at 7th", "1-7"),
            (4, "Parivritti (Ojha)", "PV"),
        ],
    ),
    (
        "D9",
        &[
            (1, "Traditional Parasara", ""),
            (2, "Parivritti (Ojha)", "PV"),
            (3, "Kalachakra navamsa", "KC"),
            (4, "Krishna Mishra", "KM"),
            (5, "Uniform Krishna Mishra", "UKM"),
        ],
    ),
    (
        "D10",
        &[
            (1, "Traditional (even 9th, forward)", ""),
            (2, "Even from 9th, reverse", "5-8"),
            (3, "Even reverse, go reverse & end in 9th", "6-9"),
            (4, "Even reverse, from reverse 9th", "9-12"),
            (5, "Parivritti (Ojha)", "PV"),
        ],
    ),
    ("D12", &[(1, "Traditional Parasara", ""), (2, "Even-sign reversal", "Rev"), (3, "Parivritti (Ojha)", "PV")]),
    ("D16", &[(1, "Traditional Parasara", ""), (2, "Parivritti (Ojha)", "PV"), (3, "Even-sign reversal", "Rev")]),
    ("D20", &[(1, "Traditional Parasara", ""), (2, "Parivritti (Ojha)", "PV"), (3, "Even-sign reversal", "Rev")]),
    (
        "D24",
        &[
            (1, "Traditional Parasara (Even Cn→Ge)", ""),
            (2, "Even-sign reversal (Even Cn→Le)", "Rev"),
            (3, "Even-sign double reversal (Even Le→Cn)", "Rev2"),
        ],
    ),
    ("D27", &[(1, "Traditional Parasara", ""), (2, "Parivritti (Ojha)", "PV"), (3, "Even-sign reversal", "Rev")]),
    (
        "D30",
        &[
            (1, "Traditional Parasara (unequal bands)", ""),
            (2, "Parivritti / cyclical (Varanasi)", "Cy"),
            (3, "Shashtyamsa-like (30 signs from the sign)", "Sh"),
        ],
    ),
    ("D40", OJHA),
    ("D45", OJHA),
    (
        "D60",
        &[
            (1, "Traditional Parasara", ""),
            (2, "Parivritti (Ojha)", "PV"),
            (3, "Even reversal (from sign)", "Rev"),
            (4, "Even reversal (from Aries)", "Rev-Ar"),
        ],
    ),
    ("D5", &[(1, "Standard (trimsamsa-like bands)", ""), (2, "Parivritti (Ojha)", "PV")]),
    ("D8", &[(1, "Regular (from Aries)", ""), (2, "Raman (by tattva)", "Rm")]),
    ("D11", &[(1, "Rudramsa (Sanjay Rath)", ""), (2, "Ekadasamsa (B.V. Raman)", "Rm")]),
    ("D81", &[(1, "Normal", ""), (2, "Kalachakra nava-navamsa", "KC")]),
    ("D108", &[(1, "D12 of the navamsa", ""), (2, "From the sign", "Sg")]),
    ("D150", &[(1, "Non-uniform (Chandra Kala Nadi)", ""), (2, "Uniform (12′ parts)", "Un")]),
];

/// The calculation method to use for a given varga; missing = 1 (standard).
fn varga_method(birth: &BirthInput, varga: Varga) -> u8 {
    birth.varga_methods.as_ref().and_then(|m| m.get(varga.code()).copied()).unwrap_or(1)
}

/// Map an ayanamsa menu name to the zodiac signs are reckoned in and, when it
/// differs, the zodiac nakshatras are reckoned in. "TropicalSpica" is tropical
/// signs with nakshatras anchored to Spica (True Chitra Paksha).
fn zodiac_from_name(name: &str) -> (Ayanamsa, Option<Ayanamsa>) {
    match name {
        "TropicalSpica" => (Ayanamsa::Tropical, Some(Ayanamsa::TrueChitraPaksha)),
        _ => (ayanamsa_from_name(name), None),
    }
}

/// Map an ayanamsa scheme name (as sent from the menu) to the engine enum,
/// defaulting to Lahiri for anything unknown or absent.
fn ayanamsa_from_name(name: &str) -> Ayanamsa {
    match name {
        "Tropical" => Ayanamsa::Tropical,
        "Raman" => Ayanamsa::Raman,
        "Krishnamurti" => Ayanamsa::Krishnamurti,
        "KrishnamurtiSenthil" => Ayanamsa::KrishnamurtiSenthil,
        "FaganBradley" => Ayanamsa::FaganBradley,
        "TrueChitraPaksha" => Ayanamsa::TrueChitraPaksha,
        "PushyaPaksha" => Ayanamsa::PushyaPaksha,
        "RohiniPaksha" => Ayanamsa::RohiniPaksha,
        "Jagannatha" => Ayanamsa::Jagannatha,
        "DevaDatta" => Ayanamsa::DevaDatta,
        "TrueRevati" => Ayanamsa::TrueRevati,
        "TrueMula" => Ayanamsa::TrueMula,
        "UshaShashi" => Ayanamsa::UshaShashi,
        "Yukteshwar" => Ayanamsa::Yukteshwar,
        "SuryaSiddhanta" => Ayanamsa::SuryaSiddhanta,
        "SuryaSiddhantaMeanSun" => Ayanamsa::SuryaSiddhantaMeanSun,
        "Aryabhata" => Ayanamsa::Aryabhata,
        "AryabhataMeanSun" => Ayanamsa::AryabhataMeanSun,
        "SsCitra" => Ayanamsa::SsCitra,
        "SsRevati" => Ayanamsa::SsRevati,
        "JnBhasin" => Ayanamsa::JnBhasin,
        "DeLuce" => Ayanamsa::DeLuce,
        "DjwhalKhul" => Ayanamsa::DjwhalKhul,
        "Aldebaran15Tau" => Ayanamsa::Aldebaran15Tau,
        "GalacticCentre0Sag" => Ayanamsa::GalacticCentre0Sag,
        "Hipparchos" => Ayanamsa::Hipparchos,
        "Sassanian" => Ayanamsa::Sassanian,
        _ => Ayanamsa::Lahiri,
    }
}

/// Map a node-model name to the engine enum, defaulting to Mean (the jyotish
/// convention) for anything unknown or absent.
/// `"Custom:<permille>"` is the rectified node, per-mille of the way from mean
/// to true (clamped to 1000); a malformed number falls back to Mean.
fn node_from_name(name: &str) -> NodeModel {
    match name {
        "True" => NodeModel::True,
        _ => match name.strip_prefix("Custom:").and_then(|n| n.parse::<u32>().ok()) {
            Some(p) => NodeModel::Custom(p.min(1000) as u16),
            None => NodeModel::Mean,
        },
    }
}

/// Rahu's longitude under the mean and the true node, for the rectified-node
/// slider's two ends. Same zodiac and settings as a cast of `birth`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct NodeSpan {
    mean: f64,
    true_node: f64,
}

/// Tick a Node menu item (`"Mean"`, `"True"` or `"Custom"`) when the choice is
/// made outside the menu, e.g. by the rectified-node slider.
#[tauri::command]
fn check_node_menu(checks: tauri::State<MenuChecks>, node: String) {
    check_only(&checks.node, &format!("node:{node}"));
}

#[tauri::command]
fn node_span(birth: BirthInput) -> Result<NodeSpan, String> {
    let bd = birthdata_from(&birth)?;
    let jd = bd.julian_day_ut().map_err(|e| e.to_string())?;
    check_jd_range(jd)?;
    let settings = settings_for(&birth);
    let rahu = |node| {
        graha_position(jd, Graha::Rahu, Settings { node, ..settings })
            .map(|p| p.longitude)
            .map_err(|e| e.to_string())
    };
    Ok(NodeSpan { mean: rahu(NodeModel::Mean)?, true_node: rahu(NodeModel::True)? })
}

/// Reject Julian Days outside the ephemeris' usable range (~3000 BC – 3000 AD)
/// with a clear message instead of a raw backend error.
fn check_jd_range(jd: f64) -> Result<(), String> {
    if !(625001.0..=2817999.0).contains(&jd) {
        return Err("Birth date is outside the supported range (about 3000 BC to 3000 AD).".into());
    }
    Ok(())
}

/// Calculation settings for a birth, honoring its selected ayanamsa and node.
fn settings_for(birth: &BirthInput) -> Settings {
    let (ayanamsa, nakshatra_ayanamsa) = zodiac_from_name(birth.ayanamsa.as_deref().unwrap_or("Lahiri"));
    Settings {
        ayanamsa,
        nakshatra_ayanamsa,
        node: birth.node.as_deref().map(node_from_name).unwrap_or(NodeModel::Mean),
        positions: jyotish_ephemeris::PositionOptions {
            true_positions: calc_pref(birth, "TruePositions") == 1,
            nutation: calc_pref(birth, "Nutation") == 1,
            aberration: calc_pref(birth, "Aberration") == 1,
            deflection: calc_pref(birth, "GravDeflection") == 1,
            topocentric: (calc_pref(birth, "TopocentricPositions") == 1)
                .then(|| jyotish_ephemeris::Observer::new(birth.latitude, birth.longitude, 0.0)),
            refraction: (calc_pref(birth, "ApparentRefraction") == 1)
                .then(|| jyotish_ephemeris::Observer::new(birth.latitude, birth.longitude, 0.0)),
        },
        ascendant: if calc_pref(birth, "AscendantMethod") == 1 {
            jyotish_ephemeris::AscendantMethod::SwissSidereal
        } else {
            jyotish_ephemeris::AscendantMethod::Jhora
        },
        sunrise: match calc_pref(birth, "SunriseDefinition") {
            1 => jyotish_ephemeris::SunriseDefinition::LimbTrue,
            2 => jyotish_ephemeris::SunriseDefinition::LimbApparent,
            3 => jyotish_ephemeris::SunriseDefinition::CentreApparent,
            _ => jyotish_ephemeris::SunriseDefinition::CentreTrue,
        },
        ..Settings::default()
    }
}

/// Resolve a time-zone string: an IANA name (e.g. `"America/Chicago"`) or a
/// fixed UTC offset (`"-06:00"`, `"UTC-6"`, `"+5:30"`). The offset form is for
/// historical charts where IANA DST rules disagree with the era's actual
/// observance (e.g. pre-1966 US locales that didn't keep DST).
fn parse_zone(s: &str) -> Result<Zone, String> {
    let s = s.trim();
    if let Ok(tz) = s.parse::<Tz>() {
        return Ok(Zone::Iana(tz));
    }
    // Fixed offset: strip an optional UTC/GMT prefix, then ±H or ±H:MM.
    let body = s.trim_start_matches(|c: char| c.is_ascii_alphabetic()).trim();
    let (sign, rest) = match body.strip_prefix('-') {
        Some(r) => (-1i32, r),
        None => (1i32, body.strip_prefix('+').unwrap_or(body)),
    };
    let (hh, mm) = rest.split_once(':').unwrap_or((rest, "0"));
    let err = || format!("Unknown time zone: {s}");
    let hours: i32 = hh.trim().parse().map_err(|_| err())?;
    let minutes: i32 = mm.trim().parse().map_err(|_| err())?;
    if !(0..=14).contains(&hours) || !(0..60).contains(&minutes) {
        return Err(err());
    }
    Ok(Zone::FixedMinutes(sign * (hours * 60 + minutes)))
}

/// Warns that IANA applies daylight time to a date from an era when observance
/// was a local patchwork, so the offset is a guess. The UI shows both offsets
/// and offers the standard-time one as a one-click alternative.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct DstWarningDto {
    /// The offset IANA applied (DST included), e.g. "-05:00".
    iana_offset: String,
    /// The zone's standard-time offset for the same moment, e.g. "-06:00".
    standard_offset: String,
}

/// Year each zone's country made DST nationally uniform. Before this, IANA
/// models the *named city's* observance, which was a city/state-local choice —
/// often wrong for other towns in the zone (e.g. Nebraska didn't keep the DST
/// that `America/Chicago` applies for 1953). European zones are deliberately
/// absent: their historical summer time was national law, so IANA is reliable
/// there. `i32::MAX` = never adopted (war-time episodes only).
const DST_ADOPTION: &[(&str, i32)] = &[
    // US: Uniform Time Act of 1966.
    ("America/New_York", 1966),
    ("America/Chicago", 1966),
    ("America/Denver", 1966),
    ("America/Los_Angeles", 1966),
    ("America/Detroit", 1966),
    ("America/Phoenix", 1966),
    ("America/Boise", 1966),
    ("America/Anchorage", 1966),
    ("America/Indiana/Indianapolis", 1966),
    // Canada: the same patchwork era, aligned on the US timetable.
    ("America/Toronto", 1966),
    ("America/Montreal", 1966),
    ("America/Vancouver", 1966),
    ("America/Edmonton", 1966),
    ("America/Winnipeg", 1966),
    ("America/Halifax", 1966),
    // India: no permanent DST; IANA's 1942–45 War Time diverges from the flat
    // +5:30 that reference software (JHora) uses.
    ("Asia/Kolkata", i32::MAX),
];

/// "+05:30" / "-06:00" for a duration east of UTC.
fn fmt_offset(d: chrono::Duration) -> String {
    let mins = d.num_minutes();
    let sign = if mins < 0 { '-' } else { '+' };
    let m = mins.abs();
    format!("{sign}{:02}:{:02}", m / 60, m % 60)
}

/// If IANA applies daylight time to this moment *and* the date predates the
/// zone's DST standardization, return a warning with both offsets. Post-cutoff
/// dates (reliable data) and fixed-offset zones never warn. Invoked live from
/// the birth sheet as the user edits, so bad partial input returns `None`
/// rather than erroring.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
fn check_dst_warning(
    timezone: String,
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
    calendar: Option<String>,
) -> Option<DstWarningDto> {
    let (year, month, day) = jyotish_core::calendar::convert(
        Calendar::from_name(calendar.as_deref()),
        Calendar::Gregorian,
        year,
        month,
        day,
    )?;
    let tz: Tz = timezone.trim().parse().ok()?;
    let cutoff = DST_ADOPTION.iter().find(|(name, _)| *name == tz.name()).map(|(_, y)| *y)?;
    if year >= cutoff {
        return None;
    }
    let naive = chrono::NaiveDate::from_ymd_opt(year, month, day)?.and_hms_opt(hour, minute, second)?;
    use chrono::TimeZone;
    let offset = match tz.offset_from_local_datetime(&naive) {
        chrono::LocalResult::Single(o) => o,
        chrono::LocalResult::Ambiguous(o, _) => o,
        chrono::LocalResult::None => return None,
    };
    use chrono_tz::OffsetComponents;
    let dst = offset.dst_offset();
    if dst.is_zero() {
        return None;
    }
    let base = offset.base_utc_offset();
    Some(DstWarningDto { iana_offset: fmt_offset(base + dst), standard_offset: fmt_offset(base) })
}

/// Build engine [`BirthData`] from a UI [`BirthInput`], resolving its time zone.
fn birthdata_from(birth: &BirthInput) -> Result<BirthData, String> {
    // The engine works in the Gregorian calendar: a Julian date becomes the
    // same day written the Gregorian way (1 Jan 1500 → 10 Jan 1500).
    let cal = Calendar::from_name(birth.calendar.as_deref());
    let (year, month, day) =
        jyotish_core::calendar::convert(cal, Calendar::Gregorian, birth.year, birth.month, birth.day).ok_or_else(
            || {
                format!(
                    "{}-{:02}-{:02} is not a date in the {cal:?} calendar.",
                    birth.year, birth.month, birth.day
                )
            },
        )?;
    // Out-of-range coordinates don't fail in the ephemeris; they give a
    // silently meaningless lagna and sunrise.
    if !(-90.0..=90.0).contains(&birth.latitude) {
        return Err(format!("Latitude {} is outside −90° to 90°.", birth.latitude));
    }
    if !(-180.0..=180.0).contains(&birth.longitude) {
        return Err(format!("Longitude {} is outside −180° to 180°.", birth.longitude));
    }
    Ok(BirthData {
        year,
        month,
        day,
        hour: birth.hour,
        minute: birth.minute,
        second: birth.second,
        zone: parse_zone(&birth.timezone)?,
        latitude: birth.latitude,
        longitude: birth.longitude,
    })
}

/// A planet as the `vedic-astrology-chart-solid` component consumes it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PlanetDto {
    position: f64,
    is_retrograde: bool,
}

/// A full graha row for the details table.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct GrahaRow {
    graha: String,
    longitude: f64,
    rashi: String,
    degrees_in_rashi: f64,
    nakshatra: String,
    pada: u8,
    retrograde: bool,
    /// Jaimini chara karaka (AK/AmK/…), or null if this body takes none in the
    /// active scheme. D1-based, so the same value repeats across vargas.
    karaka: Option<String>,
}

/// The ascendant details.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct LagnaDto {
    longitude: f64,
    rashi: String,
    degrees_in_rashi: f64,
    nakshatra: String,
    pada: u8,
}

/// A graha row within a divisional chart. `nakshatra`/`pada` are computed from
/// the body's position within the divisional sign.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct VargaGrahaRow {
    graha: String,
    rashi: String,
    degree_in_sign: f64,
    retrograde: bool,
    nakshatra: String,
    pada: u8,
    /// Jaimini chara karaka (AK/AmK/…) for this body — computed from the D1
    /// chart, so it's constant across vargas. Null if the body takes none.
    karaka: Option<String>,
}

/// Uranus, Neptune or Pluto within a divisional chart (shown on request).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct OuterRowDto {
    name: String,
    position: f64,
    is_retrograde: bool,
    rashi: String,
    degree_in_sign: f64,
    nakshatra: String,
    pada: u8,
}

/// The outer planets of a chart (D1 longitudes, shifted by `delta` for a
/// rotated chart), each placed by `place` in a divisional chart.
fn outer_rows(
    chart: &Chart,
    delta: f64,
    place: impl Fn(f64) -> jyotish_core::VargaPosition,
) -> Result<Vec<OuterRowDto>, String> {
    Ok(jyotish_ephemeris::outer_planets(chart.jd_ut, chart.settings)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|o| {
            let vp = place((o.longitude + delta).rem_euclid(360.0));
            let nak = chart.nakshatra_of(vp.longitude());
            OuterRowDto {
                name: o.name.into(),
                position: vp.longitude(),
                is_retrograde: o.speed < 0.0,
                rashi: vp.rashi.to_string(),
                degree_in_sign: vp.degree_in_sign,
                nakshatra: nak.nakshatra.to_string(),
                pada: nak.pada,
            }
        })
        .collect())
}

/// The lagna within a divisional chart.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct VargaLagnaDto {
    rashi: String,
    degree_in_sign: f64,
    nakshatra: String,
    pada: u8,
}

/// An upagraha / special lagna within a divisional chart. Same shape as a graha
/// row minus retrograde (these are computed points, not moving bodies).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SpecialPointRow {
    name: String,
    rashi: String,
    degree_in_sign: f64,
    nakshatra: String,
    pada: u8,
}

/// A bhava arudha (A1 = Arudha Lagna … A12 = Upapada). Carries both the
/// sign-level result (Jaimini counting) and the degree-precise one (PVR
/// reflection), so the UI can switch between the two methods.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ArudhaRow {
    name: String,
    /// Sign-level method: the sign the pada counts to.
    sign_rashi: String,
    /// Sign-level marker longitude (0° of `sign_rashi`).
    sign_longitude: f64,
    /// PVR Rao's varga method: varga houses, lords' D1 positions.
    rao_rashi: String,
    /// Marker longitude (0° of `rao_rashi`).
    rao_longitude: f64,
    /// Degree method: sign of the reflected longitude.
    rashi: String,
    degree_in_sign: f64,
    nakshatra: String,
    pada: u8,
    /// Degree-method full sidereal longitude (marker on the wheel).
    longitude: f64,
}

/// The badhaka sthana and its lord for a chart, from its lagna's modality
/// (movable → 11th, fixed → 9th, dual → 7th; whole-sign).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct BadhakaDto {
    /// House number of the sthana counted from the lagna: 11, 9 or 7.
    house: u8,
    /// The sign occupying that house.
    rashi: String,
    /// The sthana's lord.
    badhakesh: String,
}

impl From<jyotish_core::Badhaka> for BadhakaDto {
    fn from(b: jyotish_core::Badhaka) -> Self {
        BadhakaDto { house: b.house, rashi: b.sthana.to_string(), badhakesh: b.badhakesh.to_string() }
    }
}

/// One divisional chart. `planets`/`ascendant` (synthetic longitudes,
/// sign × 30 + amsa degree) feed the whole-sign wheel; `grahas`/`lagna` feed the details
/// table; `special_points` are the upagrahas and special lagnas; `arudhas` are
/// the bhava arudha padas.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct VargaChartDto {
    code: String,
    name: String,
    divisions: u16,
    planets: BTreeMap<String, PlanetDto>,
    ascendant: f64,
    grahas: Vec<VargaGrahaRow>,
    /// Uranus, Neptune and Pluto (the UI shows them on request).
    outer: Vec<OuterRowDto>,
    lagna: VargaLagnaDto,
    special_points: Vec<SpecialPointRow>,
    arudhas: Vec<ArudhaRow>,
    /// Badhaka sthana + badhakesh from this chart's lagna.
    badhaka: BadhakaDto,
    /// Graha drishti (aspect) strengths as %: 9 rows (aspecting Sun..Ketu) ×
    /// 21 cols (aspected Sun..Ketu, then the 1st..12th house cusps).
    aspects: Vec<Vec<u8>>,
    /// Friendship colour code per aspect cell, same 9×21 shape: 0 worst-enemy,
    /// 1 enemy, 2 neutral, 3 friend, 4 best-friend, 5 own sign (house cols only).
    aspect_rel: Vec<Vec<u8>>,
    /// Each graha's dignity in this varga (Sun..Ketu order), for the aspect
    /// table's planet-label symbols.
    dignities: Vec<DignityDto>,
    /// Ashtakavarga: eight BAV rows (Sun..Saturn, then Lagna) × 12 signs,
    /// Aries-first. Sign-level, so valid for every varga.
    bav: Vec<Vec<u8>>,
    /// Sarvashtakavarga per sign — the seven planet rows summed (total 337);
    /// the lagna row is excluded, per the classical definition.
    sav: Vec<u16>,
}

/// Ashtakavarga tables for a varga chart, from its seven planet signs + lagna.
fn ashtakavarga_tables(
    planet_signs: [Rashi; 7],
    lagna: Rashi,
    opts: jyotish_core::AshtakavargaOptions,
) -> (Vec<Vec<u8>>, Vec<u16>) {
    let mut signs = [Rashi::Mesha; 8];
    signs[..7].copy_from_slice(&planet_signs);
    signs[7] = lagna;
    let av = jyotish_core::ashtakavarga_with(signs, opts);
    (av.bav.iter().map(|r| r.to_vec()).collect(), av.sav.to_vec())
}

/// A graha's sign-dignity plus combustion, shown as a small symbol beside its
/// name in the aspect table.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DignityDto {
    /// One of: exalted, moolatrikona, own, best_friend, friend, neutral,
    /// enemy, worst_enemy, debilitated.
    state: String,
    /// Combust (asta) — too near the Sun.
    combust: bool,
}

/// A dasha period at any level. Boundaries are Julian Days (UT); the UI
/// converts them to calendar dates. `spanStart`/`spanEnd` are opaque handles
/// (cumulative dasha-years) the UI passes back to `expand_dasha` to drill in.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DashaSpanDto {
    lord: String,
    span_start: f64,
    span_end: f64,
    start_jd: f64,
    end_jd: f64,
}

impl From<jyotish_ephemeris::DashaSpan> for DashaSpanDto {
    fn from(s: jyotish_ephemeris::DashaSpan) -> Self {
        DashaSpanDto {
            lord: s.lord.to_string(),
            span_start: s.span_start,
            span_end: s.span_end,
            start_jd: s.start_jd,
            end_jd: s.end_jd,
        }
    }
}

/// The Panchanga (five limbs) for the chart's moment, for the birth card.
/// `sunrise`/`sunset` are local `HH:MM` strings (absent at polar latitudes).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PanchangaDto {
    tithi: String,
    vara: String,
    vara_lord: String,
    nakshatra: String,
    pada: u8,
    yoga: String,
    karana: String,
    sunrise: Option<String>,
    sunset: Option<String>,
}

/// The response: `planets` + `ascendant` + `ayanamsa` feed the D1 chart;
/// `grahas` + `lagna` feed the details table; `vargas` holds all sixteen
/// divisional charts (Shodasavarga); `dashas` holds the Vimshottari timeline.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ChartResponse {
    planets: BTreeMap<String, PlanetDto>,
    ascendant: f64,
    ayanamsa: f64,
    /// Display name of the ayanamsa in effect, e.g. "Lahiri (Chitrapaksha)",
    /// or "Tropical".
    ayanamsa_name: String,
    /// The zodiac nakshatras are reckoned in, when it differs from the signs'
    /// (tropical signs with sidereal nakshatras): its name and value.
    nakshatra_ayanamsa_name: Option<String>,
    nakshatra_ayanamsa: Option<f64>,
    /// Active ephemeris: "Swiss Ephemeris" or "Moshier (built-in)".
    ephemeris: String,
    grahas: Vec<GrahaRow>,
    lagna: LagnaDto,
    vargas: Vec<VargaChartDto>,
    /// The nine mahadashas (top level); deeper levels are fetched lazily via
    /// `expand_dasha`.
    dashas: Vec<DashaSpanDto>,
    jd_ut: f64,
    /// The Panchanga (five limbs) for the chart moment.
    panchanga: PanchangaDto,
}

/// Cast a sidereal chart from birth data. Errors are returned as human-readable
/// strings for the UI to display.
#[tauri::command]
fn cast_chart(birth: BirthInput) -> Result<ChartResponse, String> {
    let bd = birthdata_from(&birth)?;
    check_jd_range(bd.julian_day_ut().map_err(|e| e.to_string())?)?;
    let settings = settings_for(&birth);
    let chart = engine_cast(&bd, settings).map_err(|e| e.to_string())?;
    build_chart_response(&chart, &birth)
}

/// The civil moment (in `timezone`) and place to compute transits for. The
/// coordinates only affect the transit ascendant; planet signs depend on the
/// instant alone.
#[derive(Debug, Deserialize)]
struct TransitAt {
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    #[serde(default)]
    second: u32,
    timezone: String,
    latitude: f64,
    longitude: f64,
}

/// One graha's transit, related to the natal chart.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct TransitRow {
    graha: String,
    rashi: String,
    degree_in_sign: f64,
    retrograde: bool,
    /// House (1–12) from the natal Moon — the classical gochara reference.
    house_from_moon: u8,
    /// House (1–12) from the natal lagna.
    house_from_lagna: u8,
    /// Auspicious transit house for this graha (from the Moon)?
    favorable: bool,
    /// Benefic transit cancelled by vedha (obstruction)?
    obstructed: bool,
    /// Natal Sarvashtakavarga bindus of the transited sign (transit strength).
    sav: u16,
    /// The graha's own natal Bhinnashtakavarga bindus in the transited sign;
    /// `None` for the nodes (which have no BAV).
    bav: Option<u8>,
}

/// Gochara (transits) at a chosen moment, related to a natal chart: each
/// graha's transit sign, its house from the natal Moon and lagna, the classical
/// favorable/vedha verdict, and the natal ashtakavarga support of the sign.
#[tauri::command]
fn transit_chart(natal: BirthInput, at: TransitAt) -> Result<TransitResponse, String> {
    let settings = settings_for(&natal);
    // Natal chart: Moon and lagna signs (gochara references) + D1 ashtakavarga.
    let natal_bd = birthdata_from(&natal)?;
    let natal_chart = engine_cast(&natal_bd, settings).map_err(|e| e.to_string())?;
    let mut natal_signs = [Rashi::Mesha; 7];
    for p in &natal_chart.grahas {
        if (p.graha as usize) < 7 {
            natal_signs[p.graha as usize] = p.rashi;
        }
    }
    let moon_rashi = natal_chart.grahas[Graha::Moon as usize].rashi;
    let lagna_rashi = natal_chart.lagna.rashi;
    let (bav, sav) = ashtakavarga_tables(natal_signs, lagna_rashi, ashtakavarga_options(&natal));

    // Transit positions at the chosen moment (its own timezone → UT). Reuse
    // BirthData's local→UT conversion; lat/lon are irrelevant to the JD.
    let transit_bd = BirthData {
        year: at.year,
        month: at.month,
        day: at.day,
        hour: at.hour,
        minute: at.minute,
        second: at.second,
        zone: parse_zone(&at.timezone)?,
        latitude: at.latitude,
        longitude: at.longitude,
    };
    let transit_jd = transit_bd.julian_day_ut().map_err(|e| e.to_string())?;
    check_jd_range(transit_jd)?;
    let transit = compute_grahas(transit_jd, settings).map_err(|e| e.to_string())?;
    // The ascendant rising at the transit place and moment.
    let transit_lagna =
        compute_lagna(transit_jd, at.latitude, at.longitude, settings).map_err(|e| e.to_string())?;
    let mut transit_signs = [Rashi::Mesha; 9];
    for p in &transit {
        transit_signs[p.graha as usize] = p.rashi;
    }
    let gochara = jyotish_core::gochara_from_moon(moon_rashi, transit_signs);
    // Transit planet longitudes, for the gochara wheel.
    let mut planets = BTreeMap::new();
    for p in &transit {
        planets.insert(p.graha.to_string(), PlanetDto { position: p.longitude, is_retrograde: p.retrograde });
    }
    let moon_longitude = natal_chart.grahas[Graha::Moon as usize].longitude;

    let rows = transit
        .iter()
        .map(|p| {
            let i = p.graha as usize;
            let sign = p.rashi as usize;
            TransitRow {
                graha: p.graha.to_string(),
                rashi: p.rashi.to_string(),
                degree_in_sign: p.degrees_in_rashi(),
                retrograde: p.retrograde,
                house_from_moon: gochara[i].house,
                house_from_lagna: house_from(lagna_rashi, p.rashi),
                favorable: gochara[i].favorable,
                obstructed: gochara[i].obstructed,
                sav: sav[sign],
                bav: (i < 7).then(|| bav[i][sign]),
            }
        })
        .collect();

    Ok(TransitResponse {
        moment: format!(
            "{:04}-{:02}-{:02} {:02}:{:02} {}",
            at.year, at.month, at.day, at.hour, at.minute, at.timezone
        ),
        jd_ut: transit_jd,
        natal_moon_rashi: moon_rashi.to_string(),
        natal_lagna_rashi: lagna_rashi.to_string(),
        transit_lagna_rashi: transit_lagna.rashi.to_string(),
        transit_lagna_degree: transit_lagna.longitude.rem_euclid(30.0),
        outer: jyotish_ephemeris::outer_planets(transit_jd, settings)
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(|o| {
                // In the nakshatra frame, as the transiting grahas are (it
                // differs from the signs' under Tropical + Spica).
                let shift = transit[0].longitude - transit[0].nakshatra_longitude;
                let nak = jyotish_core::NakshatraPosition::from_longitude(jyotish_core::normalize_degrees(
                    o.longitude - shift,
                ));
                OuterRowDto {
                    name: o.name.into(),
                    position: o.longitude,
                    is_retrograde: o.speed < 0.0,
                    rashi: Rashi::from_longitude(o.longitude).to_string(),
                    degree_in_sign: o.longitude.rem_euclid(30.0),
                    nakshatra: nak.nakshatra.to_string(),
                    pada: nak.pada,
                }
            })
            .collect(),
        planets,
        natal_moon_longitude: moon_longitude,
        natal_lagna_longitude: natal_chart.lagna.longitude,
        transit_lagna_longitude: transit_lagna.longitude,
        ayanamsa: ayanamsa_value(transit_jd, settings.ayanamsa).map_err(|e| e.to_string())?,
        rows,
    })
}

/// Whole-sign house (1–12) of `sign` counted from `reference`.
fn house_from(reference: Rashi, sign: Rashi) -> u8 {
    (((sign as i32 - reference as i32).rem_euclid(12)) + 1) as u8
}

/// The response for [`transit_chart`].
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct TransitResponse {
    /// The civil moment echoed back (date, time, zone label).
    moment: String,
    jd_ut: f64,
    /// The natal Moon sign — the classical gochara reference.
    natal_moon_rashi: String,
    /// The natal lagna sign.
    natal_lagna_rashi: String,
    /// The ascendant rising at the transit place and moment.
    transit_lagna_rashi: String,
    /// Degrees into the transit lagna's sign.
    transit_lagna_degree: f64,
    /// Transit planet longitudes (name → position/retrograde) for the wheel.
    planets: BTreeMap<String, PlanetDto>,
    /// Transiting Uranus, Neptune and Pluto (shown on request).
    outer: Vec<OuterRowDto>,
    /// Reference longitudes for the wheel's ascendant options.
    natal_moon_longitude: f64,
    natal_lagna_longitude: f64,
    transit_lagna_longitude: f64,
    /// Ayanamsa at the transit moment, for the chart component.
    ayanamsa: f64,
    rows: Vec<TransitRow>,
}

/// Build the full chart response (grahas, lagna, 16 vargas, default Vimshottari
/// dasha) from a cast chart. Shared by the natal chart and Tithi Pravesha.
fn build_chart_response(chart: &Chart, birth: &BirthInput) -> Result<ChartResponse, String> {
    build_chart_response_rotated(chart, birth, None)
}

/// [`build_chart_response`] for a chart rotated from `unrotated` by `delta`°
/// (a dasa-based progression): the special points (upagrahas, special lagnas,
/// sahamas) come from the unrotated chart and move by the same arc, as JHora
/// shifts all its bodies.
fn build_chart_response_rotated(
    chart: &Chart,
    birth: &BirthInput,
    rotation: Option<(&Chart, f64)>,
) -> Result<ChartResponse, String> {
    let ayanamsa = ayanamsa_value(chart.jd_ut, chart.settings.ayanamsa).map_err(|e| e.to_string())?;
    let ayanamsa_name = chart.settings.ayanamsa.to_string();
    let nakshatra_ayanamsa = chart
        .settings
        .nakshatra_ayanamsa
        .map(|a| ayanamsa_value(chart.jd_ut, a).map(|v| (a.to_string(), v)))
        .transpose()
        .map_err(|e| e.to_string())?;

    // Jaimini chara karakas from the D1 longitudes — a fixed per-graha label
    // that repeats across every divisional chart.
    let mut d1_lons = [0.0f64; 9];
    for p in &chart.grahas {
        d1_lons[p.graha as usize] = p.longitude;
    }
    let karakas = chara_karakas(&d1_lons, karaka_scheme_of(birth.karaka_scheme));
    let karaka_of = |g: Graha| karakas[g.index()].clone();

    let mut planets = BTreeMap::new();
    let mut grahas = Vec::with_capacity(chart.grahas.len());
    for p in &chart.grahas {
        let name = p.graha.to_string();
        planets.insert(name.clone(), PlanetDto { position: p.longitude, is_retrograde: p.retrograde });
        grahas.push(GrahaRow {
            graha: name,
            longitude: p.longitude,
            rashi: p.rashi.to_string(),
            degrees_in_rashi: p.degrees_in_rashi(),
            nakshatra: p.nakshatra.nakshatra.to_string(),
            pada: p.nakshatra.pada,
            retrograde: p.retrograde,
            karaka: karaka_of(p.graha),
        });
    }

    let lagna = LagnaDto {
        longitude: chart.lagna.longitude,
        rashi: chart.lagna.rashi.to_string(),
        degrees_in_rashi: chart.lagna.longitude.rem_euclid(30.0),
        nakshatra: chart.lagna.nakshatra.nakshatra.to_string(),
        pada: chart.lagna.nakshatra.pada,
    };

    // The birth zone, reused for the special points and the panchanga.
    let zone = parse_zone(&birth.timezone)?;
    // Upagrahas and special lagnas (D1 longitudes); mapped into each varga below.
    let specials_chart = rotation.map_or(chart, |(c, _)| c);
    let mut specials = jyotish_chart::special_points_with(
        specials_chart,
        birth.latitude,
        birth.longitude,
        zone,
        upagraha_options(birth),
    )
    .map_err(|e| e.to_string())?;
    // Tajika sahamas share the special-point shape, so they ride the same path
    // into every varga and onto the wheel.
    specials.extend(
        jyotish_chart::sahamas(specials_chart, birth.latitude, birth.longitude).map_err(|e| e.to_string())?,
    );
    if let Some((_, delta)) = rotation {
        for sp in &mut specials {
            sp.longitude = (sp.longitude + delta).rem_euclid(360.0);
        }
    }

    // Degree-method bhava arudhas are found from the RASI (D1) longitudes and
    // then mapped into each divisional chart — JHora's default (the "use
    // divisional longitudes" option is off), not recomputed per varga.
    let d1_arudha_lons =
        jyotish_core::bhava_arudha_longitudes_with(chart.lagna.longitude, &d1_lons, arudha_options(birth));
    // The D1 signs, for PVR Rao's varga arudhas (lords' positions read from the rasi).
    let d1_signs: [usize; 9] =
        std::array::from_fn(|i| (d1_lons[i].rem_euclid(360.0) / 30.0).floor() as usize % 12);

    // Compute every divisional chart from the D1 longitudes (the Shodasavarga
    // first, so index-aligned consumers keep working).
    let vargas = Varga::ALL
        .iter()
        .map(|&v| {
            let mut planets = BTreeMap::new();
            let mut graha_rows = Vec::with_capacity(chart.grahas.len());
            // This varga's graha longitudes, for the bhava arudhas.
            let mut alongs = [0.0f64; 9];
            let method = varga_method(birth, v);
            for p in &chart.grahas {
                let vp = varga_position_with(p.longitude, v, method, varga_options(birth));
                let nak = chart.nakshatra_of(vp.longitude());
                let name = p.graha.to_string();
                alongs[p.graha as usize] = vp.longitude();
                planets.insert(name.clone(), PlanetDto { position: vp.longitude(), is_retrograde: p.retrograde });
                graha_rows.push(VargaGrahaRow {
                    graha: name,
                    rashi: vp.rashi.to_string(),
                    degree_in_sign: vp.degree_in_sign,
                    retrograde: p.retrograde,
                    // Nakshatra of the body's position within the divisional sign.
                    nakshatra: nak.nakshatra.to_string(),
                    pada: nak.pada,
                    // Chara karaka is D1-based, constant across vargas.
                    karaka: karaka_of(p.graha),
                });
            }
            let vlagna = varga_position_with(chart.lagna.longitude, v, method, varga_options(birth));
            let vlagna_nak = chart.nakshatra_of(vlagna.longitude());
            // Map each special point into this divisional chart, like the grahas.
            let special_points = specials
                .iter()
                .map(|sp| {
                    let vp = varga_position_with(sp.longitude, v, method, varga_options(birth));
                    let nak = chart.nakshatra_of(vp.longitude());
                    SpecialPointRow {
                        name: sp.name.to_string(),
                        rashi: vp.rashi.to_string(),
                        degree_in_sign: vp.degree_in_sign,
                        nakshatra: nak.nakshatra.to_string(),
                        pada: nak.pada,
                    }
                })
                .collect();
            // Bhava arudhas (A1..A12): both the sign-level (Jaimini counting)
            // and degree-precise (PVR reflection) results for this varga.
            let mut asigns = [0usize; 9];
            let mut adegs = [0.0f64; 9];
            for i in 0..9 {
                asigns[i] = (alongs[i] / 30.0).floor() as usize % 12;
                adegs[i] = alongs[i] % 30.0;
            }
            // Sign method: counted from this varga's signs. Degree method: the
            // D1 arudha longitude mapped into this varga (JHora default).
            let sign_arudhas =
                jyotish_core::bhava_arudhas_with(vlagna.rashi, &asigns, &adegs, arudha_options(birth));
            let rao_arudhas = jyotish_core::varga_arudhas_from_rasi(
                vlagna.rashi,
                &asigns,
                &adegs,
                &d1_signs,
                arudha_options(birth),
            );
            let arudhas = (0..12)
                .map(|i| {
                    let lon = varga_position_with(d1_arudha_lons[i], v, method, varga_options(birth)).longitude();
                    let nak = chart.nakshatra_of(lon);
                    let sr = sign_arudhas[i];
                    let rr = rao_arudhas[i];
                    ArudhaRow {
                        name: format!("A{}", i + 1),
                        sign_rashi: sr.to_string(),
                        sign_longitude: sr.index() as f64 * 30.0,
                        rao_rashi: rr.to_string(),
                        rao_longitude: rr.index() as f64 * 30.0,
                        rashi: Rashi::from_longitude(lon).to_string(),
                        degree_in_sign: lon.rem_euclid(30.0),
                        nakshatra: nak.nakshatra.to_string(),
                        pada: nak.pada,
                        longitude: lon,
                    }
                })
                .collect();
            // Graha drishti table for this varga: each aspecting graha's
            // strength (%) on every graha and on the 12 house cusps (equal
            // houses from the varga lagna).
            let asc_lon = vlagna.longitude();
            let aspects: Vec<Vec<u8>> = (0..9)
                .map(|asp| {
                    let g = Graha::ALL[asp];
                    let mut row: Vec<u8> =
                        (0..9).map(|t| jyotish_core::drishti_percent(alongs[t] - alongs[asp], g)).collect();
                    for h in 0..12 {
                        let cusp = asc_lon + h as f64 * 30.0;
                        row.push(jyotish_core::drishti_percent(cusp - alongs[asp], g));
                    }
                    row
                })
                .collect();
            // Friendship colour code for each aspect cell (JHora's legend):
            // 0 worst-enemy · 1 enemy · 2 neutral · 3 friend · 4 best-friend,
            // plus 5 = the graha's own sign (Swagriha). For a house column the
            // relationship is to the lord of that house's sign.
            let asc_sign = (asc_lon / 30.0).floor() as usize % 12;
            let aspect_rel: Vec<Vec<u8>> = (0..9)
                .map(|asp| {
                    let g = Graha::ALL[asp];
                    let mut row: Vec<u8> = (0..9)
                        .map(|t| jyotish_core::compound_relationship(g, Graha::ALL[t], &asigns).code())
                        .collect();
                    for h in 0..12 {
                        let sign = (asc_sign + h) % 12;
                        let lord = Rashi::ALL[sign].lord();
                        row.push(if lord.index() == asp {
                            5
                        } else {
                            jyotish_core::compound_relationship(g, lord, &asigns).code()
                        });
                    }
                    row
                })
                .collect();
            // Each graha's dignity in this varga (sign state + combustion).
            let sun_lon = alongs[0];
            let dignities: Vec<DignityDto> = (0..9)
                .map(|i| DignityDto {
                    state: jyotish_core::dignity(Graha::ALL[i], &asigns, adegs[i]).code().to_string(),
                    combust: jyotish_core::is_combust(Graha::ALL[i], alongs[i], sun_lon),
                })
                .collect();
            let (bav, sav) = ashtakavarga_tables(
                std::array::from_fn(|i| Rashi::ALL[asigns[i]]),
                vlagna.rashi,
                ashtakavarga_options(birth),
            );
            VargaChartDto {
                code: v.code().to_string(),
                name: v.name().to_string(),
                divisions: v.divisions(),
                planets,
                ascendant: vlagna.longitude(),
                grahas: graha_rows,
                outer: outer_rows(chart, rotation.map_or(0.0, |r| r.1), |lon| {
                    varga_position_with(lon, v, method, varga_options(birth))
                })
                .unwrap_or_default(),
                lagna: VargaLagnaDto {
                    rashi: vlagna.rashi.to_string(),
                    degree_in_sign: vlagna.degree_in_sign,
                    nakshatra: vlagna_nak.nakshatra.to_string(),
                    pada: vlagna_nak.pada,
                },
                special_points,
                arudhas,
                badhaka: jyotish_core::badhaka(vlagna.rashi).into(),
                aspects,
                aspect_rel,
                dignities,
                bav,
                sav,
            }
        })
        .collect();

    // Vimshottari dasha timeline, driven by the Moon's nakshatra.
    let moon_longitude = chart
        .grahas
        .iter()
        .find(|p| p.graha == Graha::Moon)
        .map(|p| p.nakshatra_longitude)
        .expect("chart always contains the Moon");
    // Default dasha view is Vimshottari (SCHEMES[0]) seeded from the natal Moon;
    // the UI can switch dasha, starting point, divisional chart, and seed.
    let vim = SCHEMES[0];
    let dashas = dasha_mahadashas(
        vim,
        chart.jd_ut,
        moon_longitude,
        chart.settings,
        vim.seed,
        vim.backward,
        None,
        Reckoning::default(),
    )
    .map_err(|e| e.to_string())?
    .into_iter()
    .map(DashaSpanDto::from)
    .collect();

    // Panchanga (five limbs) for the chart moment (`tz` parsed above), from
    // the nakshatra-frame longitudes its nakshatra and yoga are reckoned in.
    let sun_lon = chart
        .grahas
        .iter()
        .find(|p| p.graha == Graha::Sun)
        .map(|p| p.nakshatra_longitude)
        .expect("chart always contains the Sun");
    let moon_lon = chart
        .grahas
        .iter()
        .find(|p| p.graha == Graha::Moon)
        .map(|p| p.nakshatra_longitude)
        .expect("chart always contains the Moon");
    let pan: Panchanga =
        compute_panchanga(chart.jd_ut, birth.latitude, birth.longitude, zone, sun_lon, moon_lon, chart.settings)
            .map_err(|e| e.to_string())?;
    let panchanga = PanchangaDto {
        tithi: pan.tithi.to_string(),
        vara: pan.vara.to_string(),
        vara_lord: pan.vara.lord().to_string(),
        nakshatra: pan.nakshatra.nakshatra.to_string(),
        pada: pan.nakshatra.pada,
        yoga: pan.yoga.to_string(),
        karana: pan.karana.to_string(),
        sunrise: pan.sunrise.and_then(|jd| jd_to_local_hm(jd, zone)),
        sunset: pan.sunset.and_then(|jd| jd_to_local_hm(jd, zone)),
    };

    Ok(ChartResponse {
        planets,
        ascendant: chart.lagna.longitude,
        ayanamsa,
        ayanamsa_name,
        nakshatra_ayanamsa_name: nakshatra_ayanamsa.as_ref().map(|(n, _)| n.clone()),
        nakshatra_ayanamsa: nakshatra_ayanamsa.map(|(_, v)| v),
        ephemeris: if jyotish_ephemeris::ephemeris_available() {
            "Swiss Ephemeris".into()
        } else {
            "Moshier (built-in)".into()
        },
        grahas,
        lagna,
        vargas,
        dashas,
        jd_ut: chart.jd_ut,
        panchanga,
    })
}

/// Reduce a cast chart to per-varga placement structs for comparative analysis:
/// each varga's nine grahas + lagna, as (sign, nakshatra). Aligned to
/// `Varga::SHODASAVARGA` order.
fn chart_placements_for(chart: &Chart, birth: &BirthInput) -> Vec<VargaPlacements> {
    Varga::SHODASAVARGA
        .iter()
        .map(|&v| {
            let method = varga_method(birth, v);
            let mut bodies: [Option<BodyPlacement>; 9] = [None; 9];
            for p in &chart.grahas {
                let vp = varga_position_with(p.longitude, v, method, varga_options(birth));
                let nak = chart.nakshatra_of(vp.longitude());
                bodies[p.graha as usize] =
                    Some(BodyPlacement { sign: vp.rashi, nakshatra: nak.nakshatra, longitude: vp.longitude() });
            }
            let vl = varga_position_with(chart.lagna.longitude, v, method, varga_options(birth));
            let vl_nak = chart.nakshatra_of(vl.longitude());
            VargaPlacements {
                lagna: BodyPlacement { sign: vl.rashi, nakshatra: vl_nak.nakshatra, longitude: vl.longitude() },
                bodies: std::array::from_fn(|i| bodies[i].expect("all nine grahas are present")),
                chalit: chalit_houses(birth, chart, v),
            }
        })
        .collect()
}

/// Look up a graha by its English display name.
fn graha_from_name(name: &str) -> Option<Graha> {
    Graha::ALL.iter().copied().find(|g| g.to_string() == name)
}

/// A dasha system, the chart condition it applies under, and its default seed
/// nakshatra + direction (so the UI can reset the options when switching dasha).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DashaInfo {
    name: String,
    condition: String,
    seed: String,
    backward: bool,
}

/// The available nakshatra-dasha systems (Vimshottari + conditional dashas).
#[tauri::command]
fn list_dashas() -> Vec<DashaInfo> {
    SCHEMES
        .iter()
        .map(|s| DashaInfo {
            name: s.name.to_string(),
            condition: s.condition.to_string(),
            seed: s.seed.to_string(),
            backward: s.backward,
        })
        .collect()
}

/// The 27 nakshatras (English names), for the seed-nakshatra picker.
#[tauri::command]
fn list_nakshatras() -> Vec<String> {
    Nakshatra::ALL.iter().map(|n| n.to_string()).collect()
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct EphemerisSearchInput {
    body: String,
    kind: String,
    target: String,
    start_date: String,
    end_date: String,
    ayanamsa: String,
    node: String,
    /// The Calculation menu's preferences (true/apparent positions, nutation …).
    #[serde(default)]
    calc: Option<BTreeMap<String, u8>>,
    /// The observer for topocentric positions and refraction: the open chart's
    /// birthplace. Without one, positions are geocentric.
    #[serde(default)]
    latitude: Option<f64>,
    #[serde(default)]
    longitude: Option<f64>,
}

/// The ephemeris settings a search runs with: the same as a chart cast with
/// the app's settings would use, so an ingress found here matches the chart
/// cast at that moment.
fn search_settings(input: &EphemerisSearchInput) -> Settings {
    let place = input.latitude.zip(input.longitude);
    let (latitude, longitude) = place.unwrap_or((0.0, 0.0));
    let mut settings = settings_for(&BirthInput {
        year: 2000,
        month: 1,
        day: 1,
        hour: 0,
        minute: 0,
        second: 0,
        timezone: "UTC".into(),
        latitude,
        longitude,
        ayanamsa: Some(input.ayanamsa.clone()),
        node: Some(input.node.clone()),
        varga_methods: None,
        karaka_scheme: None,
        calc: input.calc.clone(),
        calendar: None,
        sex: None,
    });
    if place.is_none() {
        settings.positions.topocentric = None;
        settings.positions.refraction = None;
    }
    settings
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct EphemerisMatch {
    start_jd: f64,
    end_jd: f64,
}

fn search_ephemeris_inner(input: EphemerisSearchInput) -> Result<Vec<EphemerisMatch>, String> {
    let body = graha_from_name(&input.body).ok_or_else(|| format!("Unknown planet: {}", input.body))?;
    match input.kind.as_str() {
        "sign" if Rashi::ALL.iter().any(|r| r.to_string() == input.target) => {}
        "nakshatra" if nakshatra_from_name(&input.target).is_some() => {}
        "sign" | "nakshatra" => return Err(format!("Unknown {}: {}", input.kind, input.target)),
        _ => return Err("Placement must be sign or nakshatra".into()),
    }

    let start = chrono::NaiveDate::parse_from_str(&input.start_date, "%Y-%m-%d")
        .map_err(|_| "Invalid start date".to_string())?;
    let end = chrono::NaiveDate::parse_from_str(&input.end_date, "%Y-%m-%d")
        .map_err(|_| "Invalid end date".to_string())?;
    let end_exclusive = end.succ_opt().ok_or_else(|| "Invalid end date".to_string())?;
    let days = end_exclusive.signed_duration_since(start).num_days();
    if days <= 0 {
        return Err("End date must not be before start date".into());
    }
    if days > 36_600 {
        return Err("Date range cannot exceed 100 years".into());
    }

    let start_jd = julian_day_ut(start.year(), start.month(), start.day(), 0, 0, 0.0);
    let end_jd = julian_day_ut(end_exclusive.year(), end_exclusive.month(), end_exclusive.day(), 0, 0, 0.0);
    check_jd_range(start_jd)?;
    check_jd_range(end_jd)?;

    let settings = search_settings(&input);
    let matches = |jd: f64| -> Result<bool, String> {
        let p = graha_position(jd, body, settings).map_err(|e| e.to_string())?;
        Ok(match input.kind.as_str() {
            "sign" => p.rashi.to_string() == input.target,
            _ => p.nakshatra.nakshatra.to_string() == input.target,
        })
    };

    // ponytail: six-hour samples are safe for sign/nakshatra stays; use an
    // adaptive scan if predicates shorter than six hours are added later.
    const STEP_DAYS: f64 = 0.25;
    let mut results = Vec::new();
    let mut jd = start_jd;
    let mut inside = matches(jd)?;
    let mut interval_start = inside.then_some(jd);

    while jd < end_jd {
        let next = (jd + STEP_DAYS).min(end_jd);
        let next_inside = matches(next)?;
        if next_inside != inside {
            let mut lo = jd;
            let mut hi = next;
            for _ in 0..20 {
                let mid = (lo + hi) / 2.0;
                if matches(mid)? == inside {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let boundary = (lo + hi) / 2.0;
            if next_inside {
                interval_start = Some(boundary);
            } else if let Some(start_jd) = interval_start.take() {
                results.push(EphemerisMatch { start_jd, end_jd: boundary });
            }
        }
        jd = next;
        inside = next_inside;
    }
    if let Some(start_jd) = interval_start {
        if start_jd < end_jd {
            results.push(EphemerisMatch { start_jd, end_jd });
        }
    }
    Ok(results)
}

#[tauri::command]
async fn search_ephemeris(input: EphemerisSearchInput) -> Result<Vec<EphemerisMatch>, String> {
    tauri::async_runtime::spawn_blocking(move || search_ephemeris_inner(input)).await.map_err(|e| e.to_string())?
}

/// Nakshatra-dasha options mirroring JHora's dialog: which point seeds the
/// dasha, in which divisional chart, from which seed nakshatra, the antardasa
/// order, and (Vimshottari) antizodiacal reckoning.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DashaOpts {
    /// JHora's starting points: "Moon" (Janma tara), "Utpanna", "Kshema",
    /// "Aadhaana" (the 5th, 4th and 8th stars from the Moon), "Lagna",
    /// "Maandi", "Gulika", "Sookshma Trisphuta", a graha name, "Bhrigu
    /// Bindu", "Indu Lagna" or "Pranapada".
    starting_point: String,
    /// Divisional-chart code, e.g. "D1".
    varga: String,
    /// Seed nakshatra name.
    seed: String,
    /// Count nakshatras from the seed backward (the scheme's own direction;
    /// Dwadasottari counts back).
    backward: bool,
    /// JHora's antardasa order (0..=5; see [`Reckoning::antar_order`]).
    #[serde(default)]
    antar_order: u8,
    /// Reckon everything antizodiacally (Vimshottari only, as in JHora).
    #[serde(default)]
    antizodiacal: bool,
    /// When set, consolidate the whole cycle into this many days (annual charts,
    /// e.g. Tithi Pravesha — this chart to the next) instead of the natal span.
    #[serde(default)]
    annual_days: Option<f64>,
    /// Take the seed from this chart instead of `birth` — e.g. the natal chart
    /// while the dasha runs from an annual chart's moment (Tajaka Mudda dasha).
    #[serde(default)]
    seed_birth: Option<BirthInput>,
    /// Advance the seed point by this many nakshatras (13°20′ each), keeping its
    /// place within the nakshatra — Mudda dasha progresses the natal seed one
    /// nakshatra per completed year.
    #[serde(default)]
    seed_shift: i32,
}

impl DashaOpts {
    fn reckoning(&self, scheme: &DashaScheme) -> Reckoning {
        Reckoning {
            antar_order: self.antar_order.min(5),
            antizodiacal: self.antizodiacal && scheme.name == "Vimshottari",
        }
    }
}

fn nakshatra_from_name(name: &str) -> Option<Nakshatra> {
    Nakshatra::ALL.iter().copied().find(|n| n.to_string() == name)
}

fn varga_from_code(code: &str) -> Option<Varga> {
    Varga::ALL.iter().copied().find(|v| v.code() == code)
}

/// Resolve the dasha options to `(jd_ut, seed-point longitude, seed nakshatra)`:
/// the starting body's longitude in the chosen divisional chart, plus the seed
/// nakshatra to count from.
fn seed_context(birth: &BirthInput, opts: &DashaOpts) -> Result<(f64, f64, Nakshatra), String> {
    let jd = birthdata_from(birth)?.julian_day_ut().map_err(|e| e.to_string())?;
    check_jd_range(jd)?;
    // The seed comes from `seed_birth` when given (the dasha still starts at
    // `birth`'s moment).
    let birth = opts.seed_birth.as_ref().unwrap_or(birth);
    let bd = birthdata_from(birth)?;
    let chart = engine_cast(&bd, settings_for(birth)).map_err(|e| e.to_string())?;

    // D1 longitude of the starting point, and how many stars on from it the
    // dasha starts (JHora's Utpanna, Kshema and Aadhaana taras are the 5th,
    // 4th and 8th stars from the Moon).
    let graha_lon = |g: Graha| chart.grahas[g as usize].longitude;
    let special = |name: &str| -> Result<f64, String> {
        let zone = parse_zone(&birth.timezone)?;
        jyotish_chart::special_points_with(&chart, birth.latitude, birth.longitude, zone, upagraha_options(birth))
            .map_err(|e| e.to_string())?
            .into_iter()
            .find(|p| p.name == name)
            .map(|p| p.longitude)
            .ok_or_else(|| format!("{name} unavailable"))
    };
    let (d1, tara_shift) = match opts.starting_point.as_str() {
        "Moon" => (graha_lon(Graha::Moon), 0),
        "Utpanna" => (graha_lon(Graha::Moon), 4),
        "Kshema" => (graha_lon(Graha::Moon), 3),
        "Aadhaana" => (graha_lon(Graha::Moon), 7),
        "Lagna" => (chart.lagna.longitude, 0),
        "Maandi" => (special("Maandi")?, 0),
        "Gulika" => (special("Gulika")?, 0),
        // JHora: prana (5 × lagna + Gulika) + deha (8 × Moon + Gulika) +
        // mrityu (7 × Gulika + Sun).
        "Sookshma Trisphuta" => {
            let gulika = special("Gulika")?;
            let prana = 5.0 * chart.lagna.longitude + gulika;
            let deha = 8.0 * graha_lon(Graha::Moon) + gulika;
            let mrityu = 7.0 * gulika + graha_lon(Graha::Sun);
            ((prana + deha + mrityu).rem_euclid(360.0), 0)
        }
        "Bhrigu Bindu" => (special("Bhrigu Bindu")?, 0),
        "Indu Lagna" => (special("Indu Lagna")?, 0),
        "Pranapada" => (special("Pranapada Lagna")?, 0),
        other => {
            let g = graha_from_name(other).ok_or_else(|| format!("Unknown starting point: {other}"))?;
            (graha_lon(g), 0)
        }
    };
    // …mapped into the chosen divisional chart (D1 is the identity).
    let varga = varga_from_code(&opts.varga).ok_or_else(|| format!("Unknown chart: {}", opts.varga))?;
    // Nakshatra dashas are reckoned in the nakshatra frame, which sits apart
    // from the signs' when they are tropical.
    let longitude = (chart.nakshatra_longitude(
        varga_position_with(d1, varga, varga_method(birth, varga), varga_options(birth)).longitude(),
    ) + (opts.seed_shift + tara_shift) as f64 * (360.0 / 27.0))
        .rem_euclid(360.0);
    let seed = nakshatra_from_name(&opts.seed).ok_or_else(|| format!("Unknown nakshatra: {}", opts.seed))?;
    Ok((jd, longitude, seed))
}

/// The top-level mahadashas for a chosen dasha system + options — for switching
/// the dasha view without recasting the whole chart.
#[tauri::command]
fn get_dasha(birth: BirthInput, dasha: String, opts: DashaOpts) -> Result<Vec<DashaSpanDto>, String> {
    let scheme = scheme_by_name(&dasha).ok_or_else(|| format!("Unknown dasha: {dasha}"))?;
    let (jd, seed_lon, seed) = seed_context(&birth, &opts)?;
    let md = dasha_mahadashas(
        scheme,
        jd,
        seed_lon,
        settings_for(&birth),
        seed,
        opts.backward,
        opts.annual_days,
        opts.reckoning(scheme),
    )
    .map_err(|e| e.to_string())?;
    Ok(md.into_iter().map(DashaSpanDto::from).collect())
}

/// Expand a dasha period into its sub-periods (one level deeper), for lazy
/// drill-down in the UI. `dasha` is the system; `span_start`/`span_end`/`lord`
/// come from the [`DashaSpanDto`] being expanded.
#[tauri::command]
fn expand_dasha(
    birth: BirthInput,
    dasha: String,
    opts: DashaOpts,
    span_start: f64,
    span_end: f64,
    lord: String,
) -> Result<Vec<DashaSpanDto>, String> {
    let scheme = scheme_by_name(&dasha).ok_or_else(|| format!("Unknown dasha: {dasha}"))?;
    let (jd, seed_lon, seed) = seed_context(&birth, &opts)?;
    let lord = graha_from_name(&lord).ok_or_else(|| format!("Unknown graha: {lord}"))?;
    // A row can briefly hold the previous scheme's period while the card
    // switches dashas; the core would panic on a lord outside this scheme.
    if !scheme.periods.iter().any(|(g, _)| *g == lord) {
        return Err(format!("{lord} has no period in {dasha}"));
    }
    let subs = dasha_subdivide(
        scheme,
        jd,
        seed_lon,
        settings_for(&birth),
        seed,
        opts.backward,
        opts.annual_days,
        opts.reckoning(scheme),
        span_start,
        span_end,
        lord,
    )
    .map_err(|e| e.to_string())?;
    Ok(subs.into_iter().map(DashaSpanDto::from).collect())
}

/// One labelled contribution to a strength score.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct FactorDto {
    label: String,
    weight: f64,
}

impl From<&jyotish_core::conditional::Factor> for FactorDto {
    fn from(f: &jyotish_core::conditional::Factor) -> Self {
        FactorDto { label: f.label.clone(), weight: f.weight }
    }
}

/// One conditional dasha's condition test and controlling-planet strength.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ConditionalCheckDto {
    dasha: String,
    controller: String,
    applies: bool,
    reason: String,
    strength: f64,
    factors: Vec<FactorDto>,
}

/// A candidate dasha seed ("Moon", "Lagna" or "Sun") and its rating.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SeedCheckDto {
    seed: String,
    score: f64,
    factors: Vec<FactorDto>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ConditionalAssessmentDto {
    checks: Vec<ConditionalCheckDto>,
    /// The dasha to use: the strongest applicable one, else "Vimshottari".
    recommended: String,
    recommended_seed: String,
    seeds: Vec<SeedCheckDto>,
    /// Controller strength needed to override Vimshottari.
    threshold: f64,
}

/// Which conditional nakshatra dashas apply in a chart and how strong their
/// controlling planets are (PVR Rao's method), plus the best dasha seed. The
/// chosen varga is treated as a rasi chart. `house_rule` is "either" (default),
/// "sign" or "chalit".
#[tauri::command]
fn assess_conditional_dashas(
    birth: BirthInput,
    varga: String,
    house_rule: Option<String>,
) -> Result<ConditionalAssessmentDto, String> {
    use jyotish_core::conditional::{assess, ChartPoints, HouseRule, SeedPoint};
    let bd = birthdata_from(&birth)?;
    let chart = engine_cast(&bd, settings_for(&birth)).map_err(|e| e.to_string())?;
    let v = varga_from_code(&varga).ok_or_else(|| format!("Unknown chart: {varga}"))?;
    let method = varga_method(&birth, v);
    let in_varga = |lon: f64| varga_position_with(lon, v, method, varga_options(&birth)).longitude();
    let points = ChartPoints {
        lagna: in_varga(chart.lagna.longitude),
        grahas: std::array::from_fn(|i| in_varga(chart.grahas[i].longitude)),
        retrograde: std::array::from_fn(|i| chart.grahas[i].retrograde),
        chalit: Some(chalit_houses(&birth, &chart, v)),
        pushkara_patel: calc_pref(&birth, "PushkaraBhagaJP") == 0,
    };
    let rule = match house_rule.as_deref() {
        Some("sign") => HouseRule::Sign,
        Some("chalit") => HouseRule::Chalit,
        Some("either") => HouseRule::Either,
        _ => HouseRule::Rao,
    };
    let a = assess(&points, rule);
    let seed_name = |s: SeedPoint| match s {
        SeedPoint::Moon => "Moon",
        SeedPoint::Lagna => "Lagna",
        SeedPoint::Sun => "Sun",
    };
    Ok(ConditionalAssessmentDto {
        checks: a
            .checks
            .iter()
            .map(|k| ConditionalCheckDto {
                dasha: k.scheme.name.to_string(),
                controller: k.controller.to_string(),
                applies: k.applies,
                reason: k.reason.clone(),
                strength: k.strength,
                factors: k.factors.iter().map(FactorDto::from).collect(),
            })
            .collect(),
        recommended: a.recommended.name.to_string(),
        recommended_seed: seed_name(a.recommended_seed).to_string(),
        seeds: a
            .seeds
            .iter()
            .map(|s| SeedCheckDto {
                seed: seed_name(s.seed).to_string(),
                score: s.score,
                factors: s.factors.iter().map(FactorDto::from).collect(),
            })
            .collect(),
        threshold: jyotish_core::conditional::STRONG_THRESHOLD,
    })
}

/// One rasi-dasha antardasha (sign lord + JD bounds).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct RasiSpanDto {
    lord: String,
    start_jd: f64,
    end_jd: f64,
}

/// One rasi-dasha mahadasha, with its antardashas precomputed.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct RasiMahaDto {
    lord: String,
    start_jd: f64,
    end_jd: f64,
    antars: Vec<RasiSpanDto>,
}

/// The two-level dasha systems: JHora's phalita (general) and ayur
/// (longevity) rasi dashas, then the graha dashas (planet-ruled but not
/// nakshatra-seeded, with the time-based Chakra dasa) and the tithi, yoga and
/// karana dashas, which the dasha card lists under Other.
const RASI_DASHAS: [&str; 35] = [
    "Narayana",
    "Chara",
    "Chara (K.N. Rao)",
    "Chara (Iranganti, male)",
    "Chara (Iranganti, female)",
    "Lagnamsaka",
    "Padanathamsa",
    "Sudasa",
    "Drig",
    "Lagna Kendradi",
    "AK Kendradi",
    "Paryaya (D-6)",
    "Trikona",
    "Yogardha",
    "Kalachakra",
    "Sudarsana Chakra",
    "Shoola",
    "Niryana Shoola",
    "Navamsa",
    "Varnada",
    "Brahma",
    "Sthira",
    "Mandooka (D-11)",
    "Mandooka (K.N. Rao)",
    "Naisargika",
    "Moola",
    "Tara",
    "AK Kendradi Graha",
    "Karaka",
    "Kaala",
    "Chakra",
    "Tithi Ashtottari",
    "Tithi Yogini",
    "Yoga Vimsottari",
    "Karana Chaturaseeti",
];

/// The available rasi (sign-based) dasha systems, for the UI selector.
#[tauri::command]
fn list_rasi_dashas() -> Vec<String> {
    RASI_DASHAS.iter().map(|s| s.to_string()).collect()
}

/// Compute a Jaimini rasi dasha (one of [`RASI_DASHAS`]) from the natal chart:
/// mahadashas with their antardashas, as Julian-Day spans from the birth moment.
/// A rasi or graha dasha, compressed for an annual chart (Tithi Pravesha,
/// Tajaka) into `annual_days`: as JHora does, the whole listed sequence is
/// scaled to the year about the chart moment, so a dasha already running at it
/// keeps its proportion before it. Sudarsana Chakra dasa, already a yearly
/// progression, is left as it is.
#[tauri::command]
fn get_rasi_dasha(
    birth: BirthInput,
    system: String,
    annual_days: Option<f64>,
    overrides: Option<RasiOverridesDto>,
    varga: Option<String>,
    graha_options: Option<GrahaOptionsDto>,
) -> Result<Vec<RasiMahaDto>, String> {
    let varga = rasi_varga(&system, varga.as_deref())?;
    let set = match overrides {
        Some(o) => o.resolve(&system, &rasi_placements(&birth, varga)?)?,
        None => StrengthOverrides::default(),
    };
    let gopts = graha_options.map(GrahaOptionsDto::resolve).unwrap_or_default();
    let mut mahas =
        jyotish_core::jaimini_strength::with_overrides(set, || rasi_dasha_natal(&birth, &system, varga, &gopts))?;
    if let (Some(days), false) = (annual_days, system == "Sudarsana Chakra") {
        let jd = birthdata_from(&birth)?.julian_day_ut().map_err(|e| e.to_string())?;
        let total: f64 = mahas.iter().map(|m| m.end_jd - m.start_jd).sum();
        if total > 0.0 {
            let scale = |t: f64| jd + (t - jd) * days / total;
            for m in &mut mahas {
                m.start_jd = scale(m.start_jd);
                m.end_jd = scale(m.end_jd);
                for a in &mut m.antars {
                    a.start_jd = scale(a.start_jd);
                    a.end_jd = scale(a.end_jd);
                }
            }
        }
    }
    Ok(mahas)
}

/// Strengths set by hand for a rasi dasha, as in JHora's rasi dasa options:
/// unset fields keep the computed values.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RasiOverridesDto {
    /// "Saturn" or "Rahu".
    aquarius_lord: Option<String>,
    /// "Mars" or "Ketu".
    scorpio_lord: Option<String>,
    /// The sign (0 = Aries) the dasas start from.
    start: Option<usize>,
    /// "none", "saturn" or "ketu", for the start sign.
    start_exception: Option<String>,
    /// The stronger of each opposite pair (Ar/Li … Vi/Pi), as a sign.
    #[serde(default)]
    stronger: Vec<Option<usize>>,
    /// The exception of each pair's stronger sign.
    #[serde(default)]
    exceptions: Vec<Option<String>>,
    /// Chara dasa's seed from the tripod of life: "Lagna" (default), "Sun"
    /// or "Moon". A start sign set by hand takes precedence, as in JHora.
    chara_seed: Option<String>,
}

fn exception_from(name: &str) -> Result<jyotish_core::jaimini_strength::Exception, String> {
    use jyotish_core::jaimini_strength::Exception;
    match name {
        "none" => Ok(Exception::None),
        "saturn" => Ok(Exception::Saturn),
        "ketu" => Ok(Exception::Ketu),
        other => Err(format!("Unknown exception: {other}")),
    }
}

impl RasiOverridesDto {
    /// The overrides for the engine. As in JHora, the start sign's exception
    /// is set first and each pair's then lands on its (chosen) stronger sign.
    fn resolve(
        &self,
        system: &str,
        p: &jyotish_core::jaimini_strength::Placements,
    ) -> Result<StrengthOverrides, String> {
        let body = |name: &Option<String>, allowed: [Graha; 2]| -> Result<Option<usize>, String> {
            match name {
                None => Ok(None),
                Some(n) => allowed
                    .iter()
                    .find(|g| g.to_string() == *n)
                    .map(|g| Some(g.index()))
                    .ok_or_else(|| format!("{n} can't rule this sign")),
            }
        };
        let mut o = StrengthOverrides {
            aquarius_lord: body(&self.aquarius_lord, [Graha::Saturn, Graha::Rahu])?,
            scorpio_lord: body(&self.scorpio_lord, [Graha::Mars, Graha::Ketu])?,
            start: self.start.filter(|&s| s < 12),
            ..Default::default()
        };
        if system == "Chara" && o.start.is_none() {
            o.start = match self.chara_seed.as_deref() {
                None | Some("Lagna") => None,
                Some("Sun") => Some(p.signs[Graha::Sun.index()]),
                Some("Moon") => Some(p.signs[Graha::Moon.index()]),
                Some(other) => return Err(format!("Unknown Chara seed: {other}")),
            };
        }
        if let (Some(s), Some(e)) = (o.start, &self.start_exception) {
            o.exception[s] = Some(exception_from(e)?);
        }
        for i in 0..6 {
            let chosen = self.stronger.get(i).copied().flatten().filter(|&s| s == i || s == i + 6);
            o.stronger[i] = chosen;
            if let Some(Some(e)) = self.exceptions.get(i) {
                o.exception[chosen.unwrap_or_else(|| p.stronger(i, i + 6))] = Some(exception_from(e)?);
            }
        }
        Ok(o)
    }
}

/// The two-level dashas tied to a divisional chart of their own, or to time
/// rather than a chart, which don't take a chosen divisional chart.
const RASI_DASHAS_OWN_CHART: [&str; 11] = [
    "Lagnamsaka",
    "Padanathamsa",
    "Paryaya (D-6)",
    "Mandooka (D-11)",
    "Kalachakra",
    "Sudarsana Chakra",
    "Kaala",
    "Tithi Ashtottari",
    "Tithi Yogini",
    "Yoga Vimsottari",
    "Karana Chaturaseeti",
];

/// JHora's Moola, Naisargika and Tara dasa options; unset fields keep JHora's
/// defaults.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GrahaOptionsDto {
    /// Moola: lagna, Moon and Sun as candidates for the starting sign.
    moola_lagna: Option<bool>,
    moola_moon: Option<bool>,
    moola_sun: Option<bool>,
    /// Moola: a planet in moolatrikona corrected by 0 years instead of 12.
    moola_zero_correction: Option<bool>,
    /// Naisargika: no antardasa for the lord / 3rd & 10th / 2nd, 6th, 11th & 12th.
    naisargika_no_lord_antar: Option<bool>,
    naisargika_no_3_10: Option<bool>,
    naisargika_no_2_6_11_12: Option<bool>,
    /// Tara: "rath" (default) or "parasara".
    tara_definition: Option<String>,
    /// Tara (Rath): direction by nakshatra instead of by sign.
    tara_nakshatra_direction: Option<bool>,
    /// Tara (Rath): "none", "moon" (default) or "reversed".
    tara_sesham: Option<String>,
}

impl GrahaOptionsDto {
    fn resolve(self) -> jyotish_core::graha_dasha::GrahaDashaOptions {
        use jyotish_core::graha_dasha::{GrahaDashaOptions, TaraSesham};
        let d = GrahaDashaOptions::default();
        GrahaDashaOptions {
            moola_candidates: [
                self.moola_lagna.unwrap_or(d.moola_candidates[0]),
                self.moola_moon.unwrap_or(d.moola_candidates[1]),
                self.moola_sun.unwrap_or(d.moola_candidates[2]),
            ],
            moola_zero_correction: self.moola_zero_correction.unwrap_or(d.moola_zero_correction),
            naisargika_no_lord_antar: self.naisargika_no_lord_antar.unwrap_or(d.naisargika_no_lord_antar),
            naisargika_no_3_10: self.naisargika_no_3_10.unwrap_or(d.naisargika_no_3_10),
            naisargika_no_2_6_11_12: self.naisargika_no_2_6_11_12.unwrap_or(d.naisargika_no_2_6_11_12),
            tara_parasara: self.tara_definition.as_deref() == Some("parasara"),
            tara_nakshatra_direction: self.tara_nakshatra_direction.unwrap_or(d.tara_nakshatra_direction),
            tara_sesham: match self.tara_sesham.as_deref() {
                Some("none") => TaraSesham::None,
                Some("reversed") => TaraSesham::ReversedApasavya,
                _ => d.tara_sesham,
            },
        }
    }
}

/// The divisional chart a rasi dasha runs on: the chosen one (D1 by default),
/// except for the dashas tied to their own chart.
fn rasi_varga(system: &str, varga: Option<&str>) -> Result<Varga, String> {
    match varga {
        Some(code) if !RASI_DASHAS_OWN_CHART.contains(&system) => {
            varga_from_code(code).ok_or_else(|| format!("Unknown chart: {code}"))
        }
        _ => Ok(Varga::D1),
    }
}

/// The natal chart in a varga as the Jaimini strength rules see it: the
/// varga signs, with the rasi degrees (as JHora's strength rules read them).
fn rasi_placements(
    birth: &BirthInput,
    varga: Varga,
) -> Result<jyotish_core::jaimini_strength::Placements, String> {
    let bd = birthdata_from(birth)?;
    let chart = engine_cast(&bd, settings_for(birth)).map_err(|e| e.to_string())?;
    let method = varga_method(birth, varga);
    let mut signs = [0usize; 9];
    let mut degrees = [0.0f64; 9];
    for p in &chart.grahas {
        signs[p.graha as usize] = varga_position(p.longitude, varga, method).rashi.index();
        degrees[p.graha as usize] = p.degrees_in_rashi();
    }
    Ok(jyotish_core::jaimini_strength::Placements::new(signs, degrees))
}

/// The computed strengths behind a rasi dasha, as JHora's options dialog
/// shows them before any are changed.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct RasiStrengthsDto {
    aquarius_lord: String,
    scorpio_lord: String,
    /// The stronger sign of each pair Ar/Li … Vi/Pi.
    stronger: Vec<usize>,
    /// Each sign's exception: "none", "saturn" or "ketu".
    exceptions: Vec<String>,
    /// Whether this dasha takes a start sign (JHora's "Start dasas from").
    startable: bool,
    /// Whether this dasha can run on another divisional chart.
    any_chart: bool,
}

/// The rasi dashas whose start sign JHora lets you set.
const STARTABLE_RASI_DASHAS: [&str; 8] = [
    "Chara", "Chara (K.N. Rao)", "Navamsa", "Niryana Shoola", "Brahma", "Lagna Kendradi", "AK Kendradi",
    "Yogardha",
];

#[tauri::command]
fn rasi_dasha_strengths(
    birth: BirthInput,
    system: String,
    varga: Option<String>,
) -> Result<RasiStrengthsDto, String> {
    use jyotish_core::jaimini_strength::CoLordRules;
    let p = rasi_placements(&birth, rasi_varga(&system, varga.as_deref())?)?;
    let rules = match system.as_str() {
        "Chara" => CoLordRules::Parasara,
        "Chara (K.N. Rao)" => CoLordRules::KnRao,
        _ => CoLordRules::General,
    };
    let exception = |s: usize| match p.computed_direction_override(s) {
        None => "none",
        Some(true) => "saturn",
        Some(false) => "ketu",
    };
    Ok(RasiStrengthsDto {
        aquarius_lord: Graha::ALL[p.lord(10, rules)].to_string(),
        scorpio_lord: Graha::ALL[p.lord(7, rules)].to_string(),
        stronger: (0..6).map(|i| p.stronger(i, i + 6)).collect(),
        exceptions: (0..12).map(|s| exception(s).to_string()).collect(),
        startable: STARTABLE_RASI_DASHAS.contains(&system.as_str()),
        any_chart: !RASI_DASHAS_OWN_CHART.contains(&system.as_str()),
    })
}

/// A rasi or graha dasha on the natal timeline.
fn rasi_dasha_natal(
    birth: &BirthInput,
    system: &str,
    varga: Varga,
    gopts: &jyotish_core::graha_dasha::GrahaDashaOptions,
) -> Result<Vec<RasiMahaDto>, String> {
    let birth = birth.clone();
    let system = system.to_string();
    /// Sidereal solar year (days) — the rasi-dasha year length (matches JHora).
    const YEAR_DAYS: f64 = 365.2563627;

    let bd = birthdata_from(&birth)?;
    let jd = bd.julian_day_ut().map_err(|e| e.to_string())?;
    check_jd_range(jd)?;
    let chart = engine_cast(&bd, settings_for(&birth)).map_err(|e| e.to_string())?;

    // The rasi chart; a chosen divisional chart replaces its signs below (the
    // graha dashas, Kalachakra and Sudarsana Chakra always read the rasi).
    let mut signs = [0usize; 9];
    let mut degrees = [0.0f64; 9];
    for p in &chart.grahas {
        signs[p.graha as usize] = p.rashi.index();
        degrees[p.graha as usize] = p.degrees_in_rashi();
    }
    let lagna_sign = chart.lagna.rashi.index();

    // A varga's graha signs and lagna sign (the degrees stay the rasi ones, as
    // JHora's strength rules read them).
    let in_varga = |v: Varga| -> ([usize; 9], usize) {
        let m = varga_method(&birth, v);
        let mut vs = [0usize; 9];
        for p in &chart.grahas {
            vs[p.graha as usize] = varga_position(p.longitude, v, m).rashi.index();
        }
        (vs, varga_position(chart.lagna.longitude, v, m).rashi.index())
    };
    // The chart the dasha runs on (JHora's "choose a divisional chart"): its
    // signs for the planets, lagna and special points; the dashas tied to a
    // chart of their own read the rasi ones (see [`rasi_varga`]).
    let (d1_signs, d1_lagna) = (signs, lagna_sign);
    let (signs, lagna_sign) = if varga == Varga::D1 { (signs, lagna_sign) } else { in_varga(varga) };

    // Sudarsana Chakra dasa (JHora): the signs from the lagna, Moon and Sun run
    // together, one sign a year from birth (no balance), each year's antardasas
    // the twelve signs from the dasha sign, a month each. Shown as one period
    // labelled "lagna-sign / Moon-sign / Sun-sign".
    // Kalachakra (JHora's default "Raghavacharya" method): seeded from the
    // Moon's pada; the first mahadasha began before birth by its elapsed part.
    // JHora's graha dashas (and Chakra dasa): planet- or sign-ruled periods.
    {
        use jyotish_core::graha_dasha::{self as gd, DashaLord, GrahaMaha};
        let name = |l: DashaLord| match l {
            DashaLord::Graha(g) => Graha::ALL[g].to_string(),
            DashaLord::Lagna => "Lagna".to_string(),
            DashaLord::Sign(r) => r.to_string(),
        };
        let to_dto = |mahas: Vec<GrahaMaha>, start: f64| -> Vec<RasiMahaDto> {
            let mut cursor = start;
            mahas
                .into_iter()
                .map(|m| {
                    let s = cursor;
                    cursor += m.years * YEAR_DAYS;
                    let mut ac = s;
                    let antars = m
                        .antars
                        .iter()
                        .map(|a| {
                            let a0 = ac;
                            ac += a.years * YEAR_DAYS;
                            RasiSpanDto { lord: name(a.lord), start_jd: a0, end_jd: ac }
                        })
                        .collect();
                    RasiMahaDto { lord: name(m.lord), start_jd: s, end_jd: cursor, antars }
                })
                .collect()
        };
        let day_time = || -> Result<gd::DayTime, String> {
            let (rise, set, next) =
                jyotish_chart::day_bounds(jd, birth.latitude, birth.longitude, settings_for(&birth))
                    .map_err(|e| e.to_string())?
                    .ok_or("no sunrise at this latitude")?;
            Ok(gd::DayTime {
                since_sunrise: (jd - rise) * 60.0,
                since_sunset: (jd - set) * 60.0,
                day: (set - rise) * 60.0,
                night: (next - set) * 60.0,
            })
        };
        let graha = match system.as_str() {
            "Naisargika" => Some((gd::naisargika(&signs, &degrees, lagna_sign, gopts), jd)),
            "Moola" => Some((gd::moola(&signs, &degrees, lagna_sign, gopts), jd)),
            "Tara" => {
                let (moon, sun) = (&chart.grahas[Graha::Moon as usize], &chart.grahas[Graha::Sun as usize]);
                let seeds = gd::TaraSeeds {
                    nakshatra: [
                        chart.lagna.nakshatra.nakshatra.index(),
                        moon.nakshatra.nakshatra.index(),
                        sun.nakshatra.nakshatra.index(),
                    ],
                    fraction: [chart.lagna.nakshatra.fraction, moon.nakshatra.fraction, sun.nakshatra.fraction],
                };
                let mut naks = [0usize; 9];
                for p in &chart.grahas {
                    naks[p.graha as usize] = p.nakshatra.nakshatra.index();
                }
                let (elapsed, mahas) = gd::tara(&signs, &degrees, lagna_sign, seeds, &naks, gopts);
                let start = jd - elapsed * mahas[0].years * YEAR_DAYS;
                Some((mahas, start))
            }
            "AK Kendradi Graha" | "Karaka" => {
                let mut lons = [0.0f64; 9];
                for p in &chart.grahas {
                    lons[p.graha as usize] = p.longitude;
                }
                let slots = jyotish_core::chara_karaka::karaka_slots(&lons, karaka_scheme_of(birth.karaka_scheme));
                // With the PK merged into the MK, JHora's Karaka dasa skips the
                // PiK place and runs the MK/PK graha twice.
                let merged = slots.len() == 8 && slots[3].1 == slots[5].1;
                let order: Vec<usize> =
                    slots.iter().filter(|s| !(merged && s.0 == "PiK")).map(|s| s.1.index()).collect();
                Some(if system == "Karaka" {
                    (gd::karaka(&signs, lagna_sign, &order), jd)
                } else {
                    (gd::ak_kendradi_graha(&signs, &degrees, order[0]), jd)
                })
            }
            "Kaala" => Some((gd::kaala(day_time()?), jd)),
            "Tithi Ashtottari" | "Tithi Yogini" | "Yoga Vimsottari" | "Karana Chaturaseeti" => {
                let sun = &chart.grahas[Graha::Sun as usize];
                let moon = &chart.grahas[Graha::Moon as usize];
                let (elapsed, mahas) = match system.as_str() {
                    "Tithi Ashtottari" => gd::tithi_ashtottari(sun.longitude, moon.longitude),
                    "Tithi Yogini" => gd::tithi_yogini(sun.longitude, moon.longitude),
                    // The yoga is reckoned in the nakshatra frame.
                    "Yoga Vimsottari" => gd::yoga_vimsottari(sun.nakshatra_longitude, moon.nakshatra_longitude),
                    _ => gd::karana_chaturaseeti(sun.longitude, moon.longitude, lagna_sign),
                };
                Some((mahas, jd - elapsed * YEAR_DAYS))
            }
            "Chakra" => Some((gd::chakra(&signs, lagna_sign, day_time()?), jd)),
            _ => None,
        };
        if let Some((mahas, start)) = graha {
            return Ok(to_dto(mahas, start));
        }
    }

    if system == "Kalachakra" {
        let moon = chart.grahas[Graha::Moon as usize].nakshatra_longitude;
        let (elapsed, mahas) = jyotish_core::rasi_dasha::kalachakra::dasha(moon, 120.0);
        let mut cursor = jd - elapsed * mahas[0].years * YEAR_DAYS;
        return Ok(mahas
            .iter()
            .map(|m| {
                let start = cursor;
                cursor += m.years * YEAR_DAYS;
                let mut ac = start;
                let antars = m
                    .antars
                    .iter()
                    .map(|&(sign, years)| {
                        let s = ac;
                        ac += years * YEAR_DAYS;
                        RasiSpanDto { lord: sign.to_string(), start_jd: s, end_jd: ac }
                    })
                    .collect();
                RasiMahaDto { lord: m.sign.to_string(), start_jd: start, end_jd: cursor, antars }
            })
            .collect());
    }

    if system == "Sudarsana Chakra" {
        let refs = [lagna_sign, signs[Graha::Moon as usize], signs[Graha::Sun as usize]];
        let label = |offset: usize| refs.map(|r| Rashi::ALL[(r + offset) % 12].to_string()).join(" / ");
        return Ok((0..108usize)
            .map(|n| {
                let start = jd + n as f64 * YEAR_DAYS;
                let antars = (0..12usize)
                    .map(|k| RasiSpanDto {
                        lord: label(n + k),
                        start_jd: start + k as f64 * YEAR_DAYS / 12.0,
                        end_jd: start + (k + 1) as f64 * YEAR_DAYS / 12.0,
                    })
                    .collect();
                RasiMahaDto { lord: label(n), start_jd: start, end_jd: start + YEAR_DAYS, antars }
            })
            .collect());
    }

    let special = |name: &str| -> Result<f64, String> {
        let zone = parse_zone(&birth.timezone)?;
        jyotish_chart::special_points_with(&chart, birth.latitude, birth.longitude, zone, upagraha_options(&birth))
            .map_err(|e| e.to_string())?
            .into_iter()
            .find(|p| p.name == name)
            .map(|p| p.longitude)
            .ok_or_else(|| format!("{name} unavailable"))
    };
    let in_chart = |lon: f64| varga_position(lon, varga, varga_method(&birth, varga));
    let sign_of = |lon: f64| in_chart(lon).rashi.index();
    use jyotish_core::jaimini_dasha as jd_;

    let mahas = match system.as_str() {
        // JHora's "Chara dasa" is Parasara's; K. N. Rao's is its own entry.
        "Chara" => jyotish_core::chara_parasara(
            &signs,
            &degrees,
            lagna_sign,
            calc_pref(&birth, "CharaDasaExaltationException") == 1,
        ),
        "Chara (K.N. Rao)" => jyotish_core::chara(&signs, &degrees, lagna_sign),
        "Chara (Iranganti, male)" => jd_::chara_iranganti(&signs, lagna_sign, false),
        "Chara (Iranganti, female)" => jd_::chara_iranganti(&signs, lagna_sign, true),
        "Narayana" => jyotish_core::narayana(&signs, &degrees, lagna_sign),
        // Narayana dasa of the rasi seeded from the navamsa lagna's sign.
        "Lagnamsaka" => jyotish_core::narayana(&d1_signs, &degrees, in_varga(Varga::D9).1),
        // Narayana dasa of the navamsa, from the navamsa sign of the Arudha
        // Lagna's lord.
        "Padanathamsa" => {
            let al = jyotish_core::bhava_arudhas_with(
                Rashi::ALL[d1_lagna],
                &d1_signs,
                &degrees,
                arudha_options(&birth),
            )[0];
            let (d9, _) = in_varga(Varga::D9);
            jyotish_core::narayana(&d9, &degrees, d9[al.lord() as usize])
        }
        "Sudasa" => jd_::sudasa(&signs, &degrees, in_chart(special("Sree Lagna")?).longitude()),
        "Drig" => jd_::drig(&signs, &degrees, lagna_sign),
        "Trikona" => jd_::trikona(&signs, &degrees, lagna_sign),
        "Lagna Kendradi" => jd_::lagna_kendradi(&signs, &degrees, lagna_sign),
        "AK Kendradi" => {
            let mut lons = [0.0f64; 9];
            for p in &chart.grahas {
                lons[p.graha as usize] = p.longitude;
            }
            let ak = jyotish_core::chara_karaka::karaka_slots(&lons, karaka_scheme_of(birth.karaka_scheme))[0].1;
            jd_::ak_kendradi(&signs, &degrees, ak.index())
        }
        "Paryaya (D-6)" => {
            let (d6, l6) = in_varga(Varga::D6);
            jd_::paryaya(&d6, &degrees, l6, 6)
        }
        "Yogardha" => jd_::yogardha(&signs, &degrees, lagna_sign),
        "Shoola" => jd_::shoola(&signs, &degrees, lagna_sign),
        "Niryana Shoola" => jd_::niryana_shoola(&signs, &degrees, lagna_sign),
        "Navamsa" => jd_::navamsa(&signs, &degrees, lagna_sign),
        "Varnada" => jd_::varnada(
            &signs,
            &degrees,
            lagna_sign,
            sign_of(special("Hora Lagna")?),
            sign_of(special("Varnada Lagna")?),
        ),
        "Brahma" => jd_::brahma(&signs, &degrees, lagna_sign),
        "Sthira" => jd_::sthira(&signs, &degrees, lagna_sign),
        "Mandooka (D-11)" => {
            let (d11, l11) = in_varga(Varga::D11);
            jd_::mandooka_d11(&d11, &degrees, l11)
        }
        "Mandooka (K.N. Rao)" => jd_::mandooka_kn_rao(&signs, lagna_sign),
        other => return Err(format!("Unknown rasi dasha: {other}")),
    };

    let mut cursor = jd;
    let out = mahas
        .iter()
        .map(|m| {
            let start = cursor;
            let end = cursor + m.years * YEAR_DAYS;
            cursor = end;
            let mut ac = start;
            let antars = m
                .antars
                .iter()
                .map(|a| {
                    let s = ac;
                    let e = ac + a.years * YEAR_DAYS;
                    ac = e;
                    RasiSpanDto { lord: a.sign.to_string(), start_jd: s, end_jd: e }
                })
                .collect();
            RasiMahaDto { lord: m.sign.to_string(), start_jd: start, end_jd: end, antars }
        })
        .collect();
    Ok(out)
}

/// Patyayini dasa for an (annual) chart, in the rasi-dasha shape: lords are
/// "Lagna" or a planet, with their antardasas. The cycle fills `annual_days`
/// (the annual chart's year), or a sidereal year when absent.
#[tauri::command]
fn get_patyayini(birth: BirthInput, annual_days: Option<f64>) -> Result<Vec<RasiMahaDto>, String> {
    let bd = birthdata_from(&birth)?;
    let jd = bd.julian_day_ut().map_err(|e| e.to_string())?;
    check_jd_range(jd)?;
    let chart = engine_cast(&bd, settings_for(&birth)).map_err(|e| e.to_string())?;
    let mut degrees = [chart.lagna.longitude.rem_euclid(30.0); 8];
    for p in chart.grahas.iter().filter(|p| (p.graha as usize) < 7) {
        degrees[p.graha as usize + 1] = p.degrees_in_rashi();
    }
    let days = annual_days.unwrap_or(365.256_364);
    let name = |b: usize| if b == 0 { "Lagna".to_string() } else { Graha::ALL[b - 1].to_string() };
    let mut cursor = jd;
    Ok(jyotish_core::tajaka::patyayini(degrees)
        .into_iter()
        .map(|m| {
            let start = cursor;
            cursor += m.share * days;
            let mut ac = start;
            let antars = m
                .antars
                .iter()
                .map(|&(b, share)| {
                    let s = ac;
                    ac += share * days;
                    RasiSpanDto { lord: name(b), start_jd: s, end_jd: ac }
                })
                .collect();
            RasiMahaDto { lord: name(m.body), start_jd: start, end_jd: cursor, antars }
        })
        .collect())
}

/// One planet's Shadbala row for the UI (virupas unless named).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ShadbalaRow {
    graha: String,
    uchcha: f64,
    saptavargaja: f64,
    ojayugma: f64,
    kendradi: f64,
    drekkana: f64,
    sthana: f64,
    dig: f64,
    nathonnatha: f64,
    paksha: f64,
    tribhaga: f64,
    abda: f64,
    masa: f64,
    vara: f64,
    hora: f64,
    ayana: f64,
    yuddha: f64,
    kala: f64,
    cheshta: f64,
    naisargika: f64,
    drik: f64,
    total: f64,
    rupas: f64,
    required: f64,
    ratio: f64,
    ishta: f64,
    kashta: f64,
    uchcha_rashmi: f64,
    cheshta_rashmi: f64,
    subha_rashmi: f64,
    asubha_rashmi: f64,
    ishta_parasara: f64,
    kashta_parasara: f64,
    benefic: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct BhavaBalaRow {
    house: u8,
    adhipati: f64,
    dig: f64,
    drishti: f64,
    total: f64,
    rupas: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct VimsopakaRow {
    graha: String,
    shadvarga: f64,
    saptavarga: f64,
    dasavarga: f64,
    shodasavarga: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ShadbalaResponse {
    planets: Vec<ShadbalaRow>,
    houses: Vec<BhavaBalaRow>,
    /// Vimsopaka bala (out of 20) for all nine grahas.
    vimsopaka: Vec<VimsopakaRow>,
    /// Vaiseshikamsa ("count-name") for all nine grahas.
    vaiseshikamsa: Vec<VaiseshikamsaRow>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct VaiseshikamsaRow {
    graha: String,
    shadvarga: String,
    saptavarga: String,
    dasavarga: String,
    shodasavarga: String,
}

/// Shadbala and Bhava bala for a chart, after JHora's routine (see
/// [`jyotish_core::shadbala`]). The saptavarga uses the chart's varga methods.
#[tauri::command]
fn get_shadbala(birth: BirthInput) -> Result<ShadbalaResponse, String> {
    use jyotish_core::shadbala::{bhava_bala, shadbala, ShadbalaInput};
    let bd = birthdata_from(&birth)?;
    let jd = bd.julian_day_ut().map_err(|e| e.to_string())?;
    check_jd_range(jd)?;
    let settings = settings_for(&birth);
    let chart = engine_cast(&bd, settings).map_err(|e| e.to_string())?;
    let (sunrise, sunset, next_sunrise) = jyotish_chart::day_bounds(jd, birth.latitude, birth.longitude, settings)
        .map_err(|e| e.to_string())?
        .ok_or("No sunrise at this latitude on this date (polar day or night)")?;
    let mut longitudes = [0.0; 7];
    for p in chart.grahas.iter().filter(|p| (p.graha as usize) < 7) {
        longitudes[p.graha as usize] = p.longitude;
    }
    const SAPTAVARGA: [Varga; 7] = [Varga::D1, Varga::D2, Varga::D3, Varga::D7, Varga::D9, Varga::D12, Varga::D30];
    let saptavarga = longitudes.map(|l| SAPTAVARGA.map(|v| varga_position(l, v, varga_method(&birth, v)).rashi));
    let input = ShadbalaInput {
        longitudes,
        lagna: chart.lagna.longitude,
        saptavarga,
        jd_ut: jd,
        sunrise,
        sunset,
        next_sunrise,
        geo_longitude: birth.longitude,
        // The engine's (Gregorian) civil year, as the epoch tables expect.
        year: bd.year,
    };
    let planets = shadbala(&input);
    let houses = bhava_bala(chart.lagna.longitude, &longitudes, &planets);
    // Vimsopaka: every graha's sign in each of the sixteen vargas (chart methods).
    let mut vsigns = [[0usize; 9]; 16];
    for (v, varga) in Varga::SHODASAVARGA.iter().enumerate() {
        for p in &chart.grahas {
            vsigns[v][p.graha as usize] =
                varga_position(p.longitude, *varga, varga_method(&birth, *varga)).rashi.index();
        }
    }
    let vimsopaka = jyotish_core::shadbala::vimsopaka(&vsigns);
    let label = |(n, name): (usize, &str)| if name.is_empty() { n.to_string() } else { format!("{n}-{name}") };
    let vaiseshikamsa = jyotish_core::shadbala::vaiseshikamsa(&vsigns)
        .into_iter()
        .map(|v| VaiseshikamsaRow {
            graha: v.graha.to_string(),
            shadvarga: label(v.shadvarga),
            saptavarga: label(v.saptavarga),
            dasavarga: label(v.dasavarga),
            shodasavarga: label(v.shodasavarga),
        })
        .collect();
    Ok(ShadbalaResponse {
        planets: planets
            .iter()
            .map(|p| ShadbalaRow {
                graha: p.graha.to_string(),
                uchcha: p.uchcha,
                saptavargaja: p.saptavargaja,
                ojayugma: p.ojayugma,
                kendradi: p.kendradi,
                drekkana: p.drekkana,
                sthana: p.sthana,
                dig: p.dig,
                nathonnatha: p.nathonnatha,
                paksha: p.paksha,
                tribhaga: p.tribhaga,
                abda: p.abda,
                masa: p.masa,
                vara: p.vara,
                hora: p.hora,
                ayana: p.ayana,
                yuddha: p.yuddha,
                kala: p.kala,
                cheshta: p.cheshta,
                naisargika: p.naisargika,
                drik: p.drik,
                total: p.total,
                rupas: p.rupas,
                required: p.required,
                ratio: p.ratio,
                ishta: p.ishta,
                kashta: p.kashta,
                uchcha_rashmi: p.uchcha_rashmi,
                cheshta_rashmi: p.cheshta_rashmi,
                subha_rashmi: p.subha_rashmi,
                asubha_rashmi: p.asubha_rashmi,
                ishta_parasara: p.ishta_parasara,
                kashta_parasara: p.kashta_parasara,
                benefic: p.benefic,
            })
            .collect(),
        houses: houses
            .iter()
            .map(|h| BhavaBalaRow {
                house: h.house,
                adhipati: h.adhipati,
                dig: h.dig,
                drishti: h.drishti,
                total: h.total,
                rupas: h.rupas,
            })
            .collect(),
        vimsopaka: vimsopaka
            .iter()
            .map(|v| VimsopakaRow {
                graha: v.graha.to_string(),
                shadvarga: v.shadvarga,
                saptavarga: v.saptavarga,
                dasavarga: v.dasavarga,
                shodasavarga: v.shodasavarga,
            })
            .collect(),
        vaiseshikamsa,
    })
}

/// A yoga present in the chart (JHora's catalogue).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct YogaRow {
    group: String,
    name: String,
    definition: String,
    result: String,
    planets: Vec<String>,
    /// "JHora", or "Raman 114" for a combination from Raman's book.
    source: String,
    /// The JHora yoga a Raman yoga restates with a different definition.
    differs_from: Option<String>,
}

/// The yogas JHora and Raman's *Three Hundred Important Combinations* find
/// in a chart: the rasi chart, or with `varga` (e.g. "D10") that divisional
/// chart, whose signs then stand in for the rasi chart's in every test.
#[tauri::command]
fn get_yogas(birth: BirthInput, varga: Option<String>) -> Result<Vec<YogaRow>, String> {
    use jyotish_core::yogas::{yogas, Sex, YogaChart};
    let read = match varga.as_deref() {
        None | Some("D1") => Varga::D1,
        Some(code) => varga_from_code(code).ok_or_else(|| format!("Unknown divisional chart {code}"))?,
    };
    let bd = birthdata_from(&birth)?;
    check_jd_range(bd.julian_day_ut().map_err(|e| e.to_string())?)?;
    let chart = engine_cast(&bd, settings_for(&birth)).map_err(|e| e.to_string())?;
    let mut lons = [0.0f64; 9];
    for p in &chart.grahas {
        lons[p.graha as usize] = p.longitude;
    }
    let read_method = varga_method(&birth, read);
    // A longitude in the chart read.
    let read_lon = |lon: f64| varga_position(lon, read, read_method).longitude();
    // Signs of the lagna then Sun..Ketu in a varga.
    let signs_in = |v: Varga| -> [usize; 10] {
        let m = varga_method(&birth, v);
        let mut out = [varga_position(chart.lagna.longitude, v, m).rashi.index(); 10];
        for (g, lon) in lons.iter().enumerate() {
            out[g + 1] = varga_position(*lon, v, m).rashi.index();
        }
        out
    };
    let d1 = signs_in(read);
    let mut signs = [0usize; 9];
    let mut degrees = [0.0f64; 9];
    for (g, lon) in lons.iter().enumerate() {
        signs[g] = d1[g + 1];
        degrees[g] = read_lon(*lon).rem_euclid(30.0);
    }
    let lagna_rashi = jyotish_core::rashi::Rashi::ALL[d1[0]];
    let arudhas = jyotish_core::bhava_arudhas_with(lagna_rashi, &signs, &degrees, arudha_options(&birth));
    let zone = parse_zone(&birth.timezone)?;
    let specials = jyotish_chart::special_points_with(
        &chart,
        birth.latitude,
        birth.longitude,
        zone,
        upagraha_options(&birth),
    )
    .map_err(|e| e.to_string())?;
    let special_sign = |name: &str| {
        specials
            .iter()
            .find(|p| p.name == name)
            .map(|p| (read_lon(p.longitude).rem_euclid(360.0) / 30.0) as usize % 12)
            .ok_or_else(|| format!("{name} unavailable"))
    };
    // Dasavarga Vaiseshikamsa counts, from every graha's Shodasavarga signs.
    let mut vsigns = [[0usize; 9]; 16];
    for (v, varga) in Varga::SHODASAVARGA.iter().enumerate() {
        for (g, lon) in lons.iter().enumerate() {
            vsigns[v][g] = varga_position(*lon, *varga, varga_method(&birth, *varga)).rashi.index();
        }
    }
    let mut dasavarga = [0u8; 10];
    for v in jyotish_core::shadbala::vaiseshikamsa(&vsigns) {
        dasavarga[v.graha.index() + 1] = v.dasavarga.0 as u8;
    }
    let mut d60 = [jyotish_core::raman::shashtiamsa(chart.lagna.longitude); 10];
    let mut combust = [false; 10];
    let mut retro = [false; 10];
    for p in &chart.grahas {
        let g = p.graha as usize;
        d60[g + 1] = jyotish_core::raman::shashtiamsa(p.longitude);
        combust[g + 1] = jyotish_core::is_combust(p.graha, p.longitude, lons[0]);
        retro[g + 1] = p.retrograde;
    }
    let mut read_lons = [read_lon(chart.lagna.longitude); 10];
    for (g, lon) in lons.iter().enumerate() {
        read_lons[g + 1] = read_lon(*lon);
    }
    let slots = jyotish_core::chara_karaka::karaka_slots(&lons, karaka_scheme_of(birth.karaka_scheme));
    let karaka = |label: &str| slots.iter().find(|(l, _)| *l == label).map(|(_, g)| g.index() + 1);
    let input = YogaChart {
        d1,
        d9: signs_in(Varga::D9),
        d2: signs_in(Varga::D2),
        d3: signs_in(Varga::D3),
        d12: signs_in(Varga::D12),
        d30: signs_in(Varga::D30),
        lagna_degree: read_lon(chart.lagna.longitude).rem_euclid(30.0),
        arudha_lagna: arudhas[0].index(),
        a9: arudhas[8].index(),
        hora_lagna: special_sign("Hora Lagna")?,
        ghati_lagna: special_sign("Ghati Lagna")?,
        ak: karaka("AK").ok_or("No atma karaka")?,
        amk: karaka("AmK").ok_or("No amatya karaka")?,
        pik: karaka("PiK"),
        pk: karaka("PK"),
        lons: read_lons,
        sex: match birth.sex.as_deref() {
            Some("Male") => Some(Sex::Male),
            Some("Female") => Some(Sex::Female),
            _ => None,
        },
        day_birth: jyotish_chart::is_day_birth(&chart, birth.latitude, birth.longitude)
            .map_err(|e| e.to_string())?,
        moon_phase: (lons[1] - lons[0]).rem_euclid(360.0),
        gulika: special_sign("Gulika")?,
        mandi: special_sign("Maandi")?,
        dasavarga,
        d60,
        combust,
        retro,
        a12: arudhas[11].index(),
    };
    Ok(yogas(&input)
        .into_iter()
        .map(|y| YogaRow {
            group: y.group.into(),
            name: y.name,
            definition: y.definition,
            result: y.result,
            planets: y.planets.into_iter().map(String::from).collect(),
            source: y.source,
            differs_from: y.differs_from.map(String::from),
        })
        .collect())
}

/// A body's place in the bhava (chalit) chakra.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct BhavaBodyDto {
    /// "Lagna" or a graha name.
    body: String,
    /// The sign (0 = Aries) it takes in the bhava chakra.
    sign: usize,
    /// Its house (1..12) from the reference.
    house: usize,
}

/// The bhava (chalit) chakra of a chart in a divisional chart, as JHora's
/// "Choose the reference for bhava/chalit chakra" and house-system options
/// set it: from the lagna in the rasi chart by the house system; from any
/// other reference, or in a divisional chart, by equal houses anchored on the
/// reference's degree.
/// The sign each body (the lagna, then Sun..Ketu) takes in the bhava (chalit)
/// chakra of `chart` in varga `v`, by the configured method: from the lagna in
/// the rasi chart by the house system; from any other reference, or in a
/// divisional chart, by equal houses anchored on the reference's degree.
/// `extra` D1 longitudes (the outer planets) are placed the same way, after.
fn bhava_signs(birth: &BirthInput, chart: &Chart, v: Varga, extra: &[f64]) -> Result<Vec<usize>, String> {
    use jyotish_core::bhava::{equal_bhava_sign, house_of, house_spans, HouseType};
    let method = varga_method(birth, v);
    let mut lons = vec![chart.lagna.longitude; 10];
    for p in &chart.grahas {
        lons[p.graha as usize + 1] = p.longitude;
    }
    lons.extend_from_slice(extra);
    let in_chart: Vec<f64> =
        lons.iter().map(|&lon| varga_position_with(lon, v, method, varga_options(birth)).longitude()).collect();
    let middle = calc_pref(birth, "HouseCuspsInMiddle") == 1;
    let reference = (calc_pref(birth, "BhavaChartRef") as usize).min(9);
    if v == Varga::D1 && reference == 0 {
        let kind = HouseType::from_jhora(calc_pref(birth, "HouseTypeWanted"));
        let lagna = chart.lagna.longitude;
        let cusps = match kind {
            HouseType::Swiss(letter) => jyotish_ephemeris::house_cusps(
                chart.jd_ut,
                birth.latitude,
                birth.longitude,
                letter,
                settings_for(birth),
            )
            .map_err(|e| e.to_string())?,
            _ => std::array::from_fn(|i| (lagna + 30.0 * i as f64).rem_euclid(360.0)),
        };
        let spans = house_spans(kind, lagna, &cusps, middle);
        let lagna_sign = chart.lagna.rashi.index();
        return Ok((0..in_chart.len())
            .map(|i| if i == 0 { lagna_sign } else { (lagna_sign + house_of(in_chart[i], &spans)) % 12 })
            .collect());
    }
    let reversed = calc_pref(birth, "HousesFromNodesReversed") == 1 && reference >= 8;
    let ref_degree = in_chart[reference].rem_euclid(30.0);
    Ok(in_chart
        .iter()
        .map(|&lon| {
            let sign = (lon.rem_euclid(360.0) / 30.0) as usize % 12;
            equal_bhava_sign(sign, lon.rem_euclid(30.0), ref_degree, middle, reversed)
        })
        .collect())
}

/// Each graha's chalit house (0 = the first) from the lagna's bhava, by the
/// configured method — equal houses from the lagna's middle if that fails.
fn chalit_houses(birth: &BirthInput, chart: &Chart, v: Varga) -> [usize; 9] {
    match bhava_signs(birth, chart, v, &[]) {
        Ok(signs) => std::array::from_fn(|g| (signs[g + 1] + 12 - signs[0]) % 12),
        Err(_) => {
            let method = varga_method(birth, v);
            let at = |lon: f64| varga_position_with(lon, v, method, varga_options(birth)).longitude();
            let lagna = at(chart.lagna.longitude);
            std::array::from_fn(|g| jyotish_core::bhava_chalit(at(chart.grahas[g].longitude), lagna))
        }
    }
}

/// The bhava (chalit) chakra of a chart in a divisional chart, as JHora's
/// "Choose the reference for bhava/chalit chakra" and house-system options
/// set it (see [`bhava_signs`]); houses are counted from the reference
/// (backward from a node when its bhavas are reckoned anti-zodiacally).
#[tauri::command]
fn get_bhava_chalit(birth: BirthInput, varga: String) -> Result<Vec<BhavaBodyDto>, String> {
    let bd = birthdata_from(&birth)?;
    check_jd_range(bd.julian_day_ut().map_err(|e| e.to_string())?)?;
    let chart = engine_cast(&bd, settings_for(&birth)).map_err(|e| e.to_string())?;
    let v = varga_from_code(&varga).ok_or_else(|| format!("Unknown chart: {varga}"))?;
    let outer = jyotish_ephemeris::outer_planets(chart.jd_ut, chart.settings).map_err(|e| e.to_string())?;
    let signs = bhava_signs(&birth, &chart, v, &outer.iter().map(|o| o.longitude).collect::<Vec<_>>())?;
    let reference = (calc_pref(&birth, "BhavaChartRef") as usize).min(9);
    let backward = calc_pref(&birth, "HousesFromNodesReversed") == 1 && reference >= 8;
    let ref_sign = signs[reference];
    let names = std::iter::once("Lagna".to_string())
        .chain(Graha::ALL.iter().map(|g| g.to_string()))
        .chain(outer.iter().map(|o| o.name.to_string()));
    Ok(names
        .zip(signs)
        .map(|(body, sign)| {
            let n = if backward { (ref_sign + 12 - sign) % 12 } else { (sign + 12 - ref_sign) % 12 };
            BhavaBodyDto { body, sign, house: n + 1 }
        })
        .collect())
}

/// A cell of a chakra grid (9×9, row 0 at the top, east on the right).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ChakraCellDto {
    row: usize,
    col: usize,
    /// "nakshatra", "vowel", "consonant", "rasi", "tithiVara", or a Kota
    /// region index as "region0".."region3".
    kind: String,
    label: String,
}

/// A body placed in a chakra cell.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ChakraBodyDto {
    graha: String,
    row: usize,
    col: usize,
    retrograde: bool,
}

/// A body in a figure chakra's label slot.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SlotBodyDto {
    graha: String,
    slot: usize,
    retrograde: bool,
}

/// A label in a figure chakra (144-unit box, top-left of a 12-unit cell).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct FigureLabelDto {
    x: i32,
    y: i32,
    label: String,
}

/// A chakra JHora draws as a figure, with its labels and the chart's bodies.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct FigureChakraDto {
    id: String,
    name: String,
    /// What the labels count from.
    basis: String,
    segments: Vec<[i32; 4]>,
    circles: Vec<[i32; 4]>,
    slots: Vec<FigureLabelDto>,
    /// Extra captions (the Kalachakra's dikpalas).
    captions: Vec<FigureLabelDto>,
    natal: Vec<SlotBodyDto>,
    transit: Vec<SlotBodyDto>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ChakrasResponse {
    figures: Vec<FigureChakraDto>,
    sbc: Vec<ChakraCellDto>,
    sbc_natal: Vec<ChakraBodyDto>,
    sbc_transit: Vec<ChakraBodyDto>,
    kota: Vec<ChakraCellDto>,
    kota_natal: Vec<ChakraBodyDto>,
    kota_transit: Vec<ChakraBodyDto>,
    kota_regions: Vec<String>,
    kota_swami: String,
    kota_pala: String,
    janma_nakshatra: String,
}

/// The Sarvatobhadra and Kota chakras of a chart, with its planets and the
/// current transits placed by nakshatra (of the 28, Abhijit included).
#[tauri::command]
fn get_chakras(birth: BirthInput) -> Result<ChakrasResponse, String> {
    use jyotish_core::chakra::{self, SbcKind, KOTA_REGIONS, NAKSHATRAS_28};
    let bd = birthdata_from(&birth)?;
    let jd = bd.julian_day_ut().map_err(|e| e.to_string())?;
    check_jd_range(jd)?;
    let settings = settings_for(&birth);
    let chart = engine_cast(&bd, settings).map_err(|e| e.to_string())?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64() / 86400.0 + 2_440_587.5)
        .unwrap_or(jd);
    let transit = compute_grahas(now, settings).map_err(|e| e.to_string())?;

    let sbc_cells = chakra::sarvatobhadra();
    let sbc = sbc_cells
        .iter()
        .map(|c| ChakraCellDto {
            row: c.row,
            col: c.col,
            kind: match c.kind {
                SbcKind::Nakshatra(_) => "nakshatra",
                SbcKind::Vowel => "vowel",
                SbcKind::Consonant => "consonant",
                SbcKind::Rasi(_) => "rasi",
                SbcKind::TithiVara => "tithiVara",
            }
            .into(),
            label: c.label.clone(),
        })
        .collect();
    let place = |graha: Graha, lon: f64, retro: bool, cell: &dyn Fn(usize) -> (usize, usize)| {
        let (row, col) = cell(chakra::nakshatra_28(lon));
        ChakraBodyDto { graha: graha.to_string(), row, col, retrograde: retro }
    };
    let sbc_cell = |n: usize| chakra::sbc_nakshatra_cell(n);
    let sbc_natal =
        chart.grahas.iter().map(|p| place(p.graha, p.nakshatra_longitude, p.retrograde, &sbc_cell)).collect();
    let sbc_transit =
        transit.iter().map(|p| place(p.graha, p.nakshatra_longitude, p.retrograde, &sbc_cell)).collect();

    let moon = &chart.grahas[Graha::Moon as usize];
    let janma = chakra::nakshatra_28(moon.nakshatra_longitude);
    let k = chakra::kota(janma, moon.rashi, moon.nakshatra.nakshatra.index(), moon.nakshatra.pada as usize - 1);
    let kota_cell = |n: usize| {
        let c = k.cells.iter().find(|c| c.nakshatra == n).expect("28 kota cells");
        (c.row, c.col)
    };
    let kota_natal =
        chart.grahas.iter().map(|p| place(p.graha, p.nakshatra_longitude, p.retrograde, &kota_cell)).collect();
    let kota_transit =
        transit.iter().map(|p| place(p.graha, p.nakshatra_longitude, p.retrograde, &kota_cell)).collect();
    // The figure chakras. JHora counts the 28-star ones from the Sun's
    // nakshatra, Tripataki from the lagna's sign, and Sudarsana's rings from
    // the lagna (inner), Moon and Sun (outer).
    use jyotish_core::chakra::{sign_slot, star_slot, Figure};
    let lagna_n28 = chakra::nakshatra_28(chart.nakshatra_longitude(chart.lagna.longitude));
    let sun = &chart.grahas[Graha::Sun as usize];
    let sun_n28 = chakra::nakshatra_28(sun.nakshatra_longitude);
    let lagna_sign = chart.lagna.rashi.index();
    let rings = [lagna_sign, moon.rashi.index(), sun.rashi.index()];
    let sign_name = |i: usize| Rashi::ALL[i % 12].to_string();
    let lines = |f: &Figure| f.segments.iter().map(|&((a, b), (c, d))| [a, b, c, d]).collect::<Vec<_>>();
    let circles = |f: &Figure| f.circles.iter().map(|&(a, b, c, d)| [a, b, c, d]).collect::<Vec<_>>();
    let star_figure = |id: &str, name: &str, f: &Figure| {
        let slots = f
            .slots
            .iter()
            .enumerate()
            .map(|(k, &(x, y))| FigureLabelDto { x, y, label: NAKSHATRAS_28[(sun_n28 + k) % 28].into() })
            .collect();
        let mut natal =
            vec![SlotBodyDto { graha: "Lagna".into(), slot: star_slot(lagna_n28, sun_n28), retrograde: false }];
        natal.extend(chart.grahas.iter().map(|p| SlotBodyDto {
            graha: p.graha.to_string(),
            slot: star_slot(chakra::nakshatra_28(p.nakshatra_longitude), sun_n28),
            retrograde: p.retrograde,
        }));
        let transit = transit
            .iter()
            .map(|p| SlotBodyDto {
                graha: p.graha.to_string(),
                slot: star_slot(chakra::nakshatra_28(p.nakshatra_longitude), sun_n28),
                retrograde: p.retrograde,
            })
            .collect();
        FigureChakraDto {
            id: id.into(),
            name: name.into(),
            basis: format!("From the Sun's nakshatra ({})", NAKSHATRAS_28[sun_n28]),
            segments: lines(f),
            circles: circles(f),
            slots,
            captions: Vec::new(),
            natal,
            transit,
        }
    };
    let mut kala = star_figure("kalachakra", "Kalachakra", &chakra::KALACHAKRA);
    kala.captions = chakra::KALACHAKRA_DIKPALAS
        .iter()
        .map(|&(label, (x, y))| FigureLabelDto { x, y, label: label.into() })
        .collect();
    let sign_bodies = |rings: &[usize]| -> (Vec<SlotBodyDto>, Vec<SlotBodyDto>) {
        let mut natal = Vec::new();
        let mut trans = Vec::new();
        for (r, &start) in rings.iter().enumerate() {
            natal.push(SlotBodyDto {
                graha: "Lagna".into(),
                slot: sign_slot(lagna_sign, start, r),
                retrograde: false,
            });
            for p in &chart.grahas {
                natal.push(SlotBodyDto {
                    graha: p.graha.to_string(),
                    slot: sign_slot(p.rashi.index(), start, r),
                    retrograde: p.retrograde,
                });
            }
            for p in &transit {
                trans.push(SlotBodyDto {
                    graha: p.graha.to_string(),
                    slot: sign_slot(p.rashi.index(), start, r),
                    retrograde: p.retrograde,
                });
            }
        }
        (natal, trans)
    };
    let (trip_natal, trip_transit) = sign_bodies(&[lagna_sign]);
    let (suda_natal, suda_transit) = sign_bodies(&rings);
    let figures = vec![
        kala,
        FigureChakraDto {
            id: "sudarsana".into(),
            name: "Sudarsana".into(),
            basis: "Rings from the lagna (inner), Moon and Sun (outer)".into(),
            segments: lines(&chakra::SUDARSANA),
            circles: circles(&chakra::SUDARSANA),
            slots: chakra::SUDARSANA
                .slots
                .iter()
                .enumerate()
                .map(|(k, &(x, y))| FigureLabelDto { x, y, label: sign_name(rings[k / 12] + k % 12) })
                .collect(),
            captions: Vec::new(),
            natal: suda_natal,
            transit: suda_transit,
        },
        star_figure("shoola", "Shoola", &chakra::SHOOLA),
        star_figure("suryaKalanala", "Surya Kalanala", &chakra::SURYA_KALANALA),
        star_figure("chandraKalanala", "Chandra Kalanala", &chakra::CHANDRA_KALANALA),
        FigureChakraDto {
            id: "tripataki".into(),
            name: "Tripataki".into(),
            basis: format!("From the lagna's sign ({})", sign_name(lagna_sign)),
            segments: lines(&chakra::TRIPATAKI),
            circles: circles(&chakra::TRIPATAKI),
            slots: chakra::TRIPATAKI
                .slots
                .iter()
                .enumerate()
                .map(|(k, &(x, y))| FigureLabelDto { x, y, label: sign_name(lagna_sign + k) })
                .collect(),
            captions: Vec::new(),
            natal: trip_natal,
            transit: trip_transit,
        },
    ];
    Ok(ChakrasResponse {
        figures,
        sbc,
        sbc_natal,
        sbc_transit,
        kota: k
            .cells
            .iter()
            .map(|c| ChakraCellDto {
                row: c.row,
                col: c.col,
                kind: format!("region{}", c.region),
                label: NAKSHATRAS_28[c.nakshatra].into(),
            })
            .collect(),
        kota_natal,
        kota_transit,
        kota_regions: KOTA_REGIONS.iter().map(|s| s.to_string()).collect(),
        kota_swami: k.swami.to_string(),
        kota_pala: k.pala.to_string(),
        janma_nakshatra: NAKSHATRAS_28[janma].into(),
    })
}

/// One row of the Graha details card (the lagna, then Sun..Ketu).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct GrahaDetailRow {
    body: String,
    longitude: f64,
    /// Degrees per day (none for the lagna).
    speed: Option<f64>,
    retrograde: bool,
    combust: bool,
    war_wins: bool,
    war_loses: bool,
    pushkara_distance: f64,
    in_pushkara_bhaga: bool,
    in_pushkaramsa: bool,
    mrityu_distance: f64,
    in_mrityu_bhaga: bool,
    drekkana_nature: String,
    baladi: String,
    /// Tara of its nakshatra counted from the Moon's.
    tara: String,
}

/// JHora's per-body "key info" details for the chart: Pushkara bhaga and
/// navamsa, Mrityu bhaga, drekkana nature, Baladi avastha, tara from the Moon,
/// combustion and planetary war (see [`jyotish_core::details`]).
#[tauri::command]
fn graha_details(birth: BirthInput) -> Result<Vec<GrahaDetailRow>, String> {
    use jyotish_core::details;
    let bd = birthdata_from(&birth)?;
    check_jd_range(bd.julian_day_ut().map_err(|e| e.to_string())?)?;
    let chart = engine_cast(&bd, settings_for(&birth)).map_err(|e| e.to_string())?;
    let mut lons = [0.0; 9];
    for p in &chart.grahas {
        lons[p.graha as usize] = p.longitude;
    }
    let war = details::graha_yuddha(&lons);
    let sun = lons[Graha::Sun as usize];
    let moon_nak = chart.grahas[Graha::Moon as usize].nakshatra.nakshatra.index();
    let row = |body: String, g: Option<Graha>, lon: f64, nak: usize, speed: Option<f64>, retro: bool| {
        let (pd, pin) = details::pushkara_bhaga_with(lon, calc_pref(&birth, "PushkaraBhagaJP") == 0);
        let region = match calc_pref(&birth, "MBLocationPreference") {
            0 => details::BhagaRegion::StartsThere,
            1 => details::BhagaRegion::MidPoint,
            _ => details::BhagaRegion::NthDegree,
        };
        let (md, min) = details::mrityu_bhaga_with(g, lon, calc_pref(&birth, "MBTablePreference") == 1, region);
        let (wins, loses) = g.map_or((false, false), |g| war[g.index()]);
        GrahaDetailRow {
            body,
            longitude: lon,
            speed,
            retrograde: retro,
            combust: g.is_some_and(|g| details::combust(g, lon, sun)),
            war_wins: wins,
            war_loses: loses,
            pushkara_distance: pd,
            in_pushkara_bhaga: pin,
            in_pushkaramsa: details::pushkaramsa(lon),
            mrityu_distance: md,
            in_mrityu_bhaga: min,
            drekkana_nature: details::drekkana_nature(lon).to_string(),
            baladi: details::baladi(lon).to_string(),
            tara: details::tara(moon_nak, nak).1.to_string(),
        }
    };
    let mut rows = vec![row(
        "Lagna".into(),
        None,
        chart.lagna.longitude,
        chart.lagna.nakshatra.nakshatra.index(),
        None,
        false,
    )];
    for p in &chart.grahas {
        rows.push(row(
            p.graha.to_string(),
            Some(p.graha),
            p.longitude,
            p.nakshatra.nakshatra.index(),
            Some(p.speed),
            p.retrograde,
        ));
    }
    Ok(rows)
}

/// A body sitting in a Pushkara spot, with its degree within the sign.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PushkaraOccupant {
    body: String,
    degree: f64,
}

/// One Pushkara navamsa of a sign and who is in it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PushkaraAmsaDto {
    start: f64,
    end: f64,
    navamsa_sign: String,
    /// The navamsa is the sign itself (a vargottama Pushkara navamsa).
    vargottama: bool,
    occupants: Vec<PushkaraOccupant>,
}

/// A sign's row of the Pushkara card: its Pushkara bhaga and two Pushkara
/// navamsas, each with the bodies in it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PushkaraSignDto {
    sign: String,
    /// The bhaga's degree (1-based: degree n spans n−1…n).
    bhaga_degree: f64,
    bhaga_occupants: Vec<PushkaraOccupant>,
    amsas: Vec<PushkaraAmsaDto>,
}

/// Every sign's Pushkara bhaga and Pushkara navamsas, with the lagna and
/// grahas that occupy them. Uses the same rules (and Pushkara bhaga table
/// preference) as [`graha_details`]. With `varga` (a code such as "D9"), the
/// bodies are placed by their longitudes in that divisional chart.
#[tauri::command]
fn pushkara_table(birth: BirthInput, varga: Option<String>) -> Result<Vec<PushkaraSignDto>, String> {
    use jyotish_core::details;
    let bd = birthdata_from(&birth)?;
    check_jd_range(bd.julian_day_ut().map_err(|e| e.to_string())?)?;
    let chart = engine_cast(&bd, settings_for(&birth)).map_err(|e| e.to_string())?;
    let patel = calc_pref(&birth, "PushkaraBhagaJP") == 0;
    let v = match varga.as_deref() {
        None | Some("D1") => None,
        Some(code) => Some(varga_from_code(code).ok_or_else(|| format!("Unknown chart: {code}"))?),
    };
    let place = |lon: f64| match v {
        Some(v) => varga_position_with(lon, v, varga_method(&birth, v), varga_options(&birth)).longitude(),
        None => lon,
    };
    let bodies: Vec<(String, f64)> = std::iter::once(("Lagna".to_string(), chart.lagna.longitude))
        .chain(chart.grahas.iter().map(|p| (p.graha.to_string(), p.longitude)))
        .map(|(b, lon)| (b, place(lon).rem_euclid(360.0)))
        .collect();
    let in_sign = |s: usize| bodies.iter().filter(move |(_, lon)| (lon / 30.0) as usize % 12 == s);
    let occupant = |(b, lon): &(String, f64)| PushkaraOccupant { body: b.clone(), degree: lon % 30.0 };
    Ok(Rashi::ALL
        .iter()
        .map(|&r| {
            let s = r.index();
            PushkaraSignDto {
                sign: r.to_string(),
                bhaga_degree: details::pushkara_bhaga_degree(s, patel),
                bhaga_occupants: in_sign(s)
                    .filter(|(_, lon)| details::pushkara_bhaga_with(*lon, patel).1)
                    .map(occupant)
                    .collect(),
                amsas: details::pushkara_navamsas(s)
                    .iter()
                    .map(|n| PushkaraAmsaDto {
                        start: n.start,
                        end: n.end,
                        navamsa_sign: Rashi::ALL[n.navamsa_sign].to_string(),
                        vargottama: n.vargottama,
                        occupants: in_sign(s)
                            .filter(|(_, lon)| {
                                details::pushkaramsa(*lon) && {
                                    let d = lon % 30.0;
                                    d >= n.start && d < n.end
                                }
                            })
                            .map(occupant)
                            .collect(),
                    })
                    .collect(),
            }
        })
        .collect())
}

/// A city search result for the UI's place picker.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CityDto {
    label: String,
    name: String,
    region: String,
    country: String,
    latitude: f64,
    longitude: f64,
    timezone: String,
}

/// Search the offline city database. Selecting a result fills the birth-place
/// coordinates and time zone in the UI.
#[tauri::command]
fn search_cities(query: String, limit: Option<usize>) -> Vec<CityDto> {
    jyotish_geo::search(&query, limit.unwrap_or(8))
        .into_iter()
        .map(|c| CityDto {
            label: c.label(),
            name: c.name.to_string(),
            region: c.region.to_string(),
            country: c.country.to_string(),
            latitude: c.latitude,
            longitude: c.longitude,
            timezone: c.timezone.to_string(),
        })
        .collect()
}

// --- persistence: settings + saved charts -----------------------------------

/// Persisted app configuration.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AppSettings {
    #[serde(default)]
    style: Option<String>,
    #[serde(default)]
    ayanamsa: Option<String>,
    #[serde(default)]
    node: Option<String>,
    /// The rectified node's position, per-mille from mean (0) to true (1000).
    #[serde(default)]
    node_blend: Option<u16>,
    /// Per-varga method (varga code → method number).
    #[serde(default)]
    varga_methods: Option<BTreeMap<String, u8>>,
    /// Bhava arudha method: "sign", "degree" or "rao".
    #[serde(default)]
    arudha_mode: Option<String>,
    /// Chart text size multiplier (e.g. 0.85 / 1.0 / 1.2 / 1.4); default 1.0.
    #[serde(default)]
    font_scale: Option<f64>,
    /// Chara-karaka scheme (see [`BirthInput::karaka_scheme`]); default 8.
    #[serde(default)]
    karaka_scheme: Option<u8>,
    /// Calculation preferences (see [`CALC_PREFS`]).
    #[serde(default)]
    calc_prefs: Option<BTreeMap<String, u8>>,
    /// Show Uranus, Neptune and Pluto in the charts and tables.
    #[serde(default)]
    outer_planets: Option<bool>,
    /// Special lagnas / upagrahas drawn on every chart, by name ("Gulika", …).
    #[serde(default)]
    special_points: Option<Vec<String>>,
    /// Chart labels show each body's nakshatra instead of its sign.
    #[serde(default)]
    chart_nakshatras: Option<bool>,
    /// Chart labels carry each graha's chara karaka (AK, AmK, …).
    #[serde(default)]
    chart_karakas: Option<bool>,
    /// Charts draw planet (and, on the wheel, sign) glyphs instead of names.
    #[serde(default)]
    planet_symbols: Option<bool>,
    /// Chart colours: "light" (default), "dark", "midnight", "ink" or "cosmic".
    #[serde(default)]
    chart_theme: Option<String>,
    /// Customizable dashboard workspaces, stored as an opaque JSON blob — the
    /// backend does not model the layout, the frontend validates it via
    /// `parseDashboard`.
    #[serde(default)]
    workspaces: Option<serde_json::Value>,
    /// The Tithi Pravesha tab's workspaces — the same opaque layout blob, kept
    /// separate so the annual and natal arrangements don't overwrite each other.
    #[serde(default)]
    tp_workspaces: Option<serde_json::Value>,
    /// The Tajaka tab's workspaces (same opaque layout blob).
    #[serde(default)]
    tajaka_workspaces: Option<serde_json::Value>,
    /// Tajaka calculation options (motion / solar year / muntha), opaque.
    #[serde(default)]
    tajaka_opts: Option<serde_json::Value>,
    /// The Miscellany tab's (progressions) workspaces.
    #[serde(default)]
    misc_workspaces: Option<serde_json::Value>,
    /// Where Prashna charts are cast (place, latitude, longitude, timezone);
    /// opaque here, validated by the frontend's `parsePrashnaPlace`.
    #[serde(default)]
    prashna_place: Option<serde_json::Value>,
    /// The charts open as tabs (birth records, opaque; the frontend validates
    /// them via `parseOpenCharts`), restored on the next launch.
    #[serde(default)]
    open_charts: Option<serde_json::Value>,
    /// Which of `open_charts` was showing.
    #[serde(default)]
    active_chart: Option<usize>,
}

/// A saved chart: a name plus the birth data needed to recreate it (stored as
/// the UI's display fields so opening restores the form directly).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SavedChart {
    id: String,
    name: String,
    place: String,
    date: String,
    time: String,
    timezone: String,
    latitude: f64,
    longitude: f64,
    /// The user-defined category this chart belongs to; `None` = Uncategorized.
    #[serde(default)]
    category: Option<String>,
    /// Rodden rating of the birth-time source (AA/A/B/C/DD/X/XX); `None` =
    /// unrated. Stored as a plain string so an unrecognized code from an
    /// imported `charts.json` round-trips instead of failing to deserialize.
    #[serde(default)]
    rodden_rating: Option<String>,
    /// "Julian" when the date is written in the Julian calendar; absent means Gregorian.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    calendar: Option<String>,
    /// "Male" or "Female"; absent when not recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sex: Option<String>,
}

/// The app's config directory, created if missing.
fn config_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

/// Read and deserialize a JSON file, or return the default if it doesn't exist.
/// Read a JSON file; a missing file is the default value. A file that can't be
/// parsed is copied aside to `<name>.corrupt` first, so the next save (which
/// replaces it) can't destroy what's left of the user's data.
fn read_json<T: serde::de::DeserializeOwned + Default>(path: &PathBuf) -> Result<T, String> {
    match std::fs::read_to_string(path) {
        Ok(s) => serde_json::from_str(&s).map_err(|e| {
            let mut aside = path.clone().into_os_string();
            aside.push(".corrupt");
            // Keep the first salvage copy if one is already there.
            if !std::path::Path::new(&aside).exists() {
                let _ = std::fs::copy(path, &aside);
            }
            format!(
                "{} could not be read ({e}); a copy was kept as {}",
                path.display(),
                PathBuf::from(aside).display()
            )
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(e.to_string()),
    }
}

/// Write a JSON file atomically: to a temporary file beside it, flushed to
/// disk, then renamed over it. A crash mid-save leaves the old file intact
/// rather than an empty or half-written one.
fn write_json<T: Serialize>(path: &PathBuf, value: &T) -> Result<(), String> {
    use std::io::Write;
    let s = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    let mut tmp = path.clone().into_os_string();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    let write = || -> std::io::Result<()> {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(s.as_bytes())?;
        f.sync_all()?;
        std::fs::rename(&tmp, path)
    };
    write().map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        e.to_string()
    })
}

#[tauri::command]
fn load_settings(app: AppHandle) -> Result<AppSettings, String> {
    read_json(&config_dir(&app)?.join("settings.json"))
}

#[tauri::command]
fn save_settings(app: AppHandle, settings: AppSettings) -> Result<(), String> {
    write_json(&config_dir(&app)?.join("settings.json"), &settings)
}

/// The charts a fresh install starts with: the astrologers whose work the app
/// follows, and its author.
const DEFAULT_CHARTS: &str = include_str!("../default-charts.json");

/// On a fresh install (no `charts.json` yet), save the default charts and add
/// their categories. An existing library is never touched — including one the
/// user has emptied, whose file still exists.
fn seed_default_charts(dir: &std::path::Path) -> Result<(), String> {
    let chart_path = dir.join("charts.json");
    if chart_path.exists() {
        return Ok(());
    }
    let charts: Vec<SavedChart> = serde_json::from_str(DEFAULT_CHARTS).map_err(|e| e.to_string())?;
    // Their categories first: saving categories drops any chart whose
    // category isn't listed.
    let cat_path = dir.join("categories.json");
    let mut cats: Vec<String> = read_json(&cat_path)?;
    for c in charts.iter().filter_map(|c| c.category.clone()) {
        if !cats.contains(&c) {
            cats.push(c);
        }
    }
    write_json(&cat_path, &cats)?;
    write_json(&chart_path, &charts)
}

#[tauri::command]
fn list_charts(app: AppHandle) -> Result<Vec<SavedChart>, String> {
    read_json(&config_dir(&app)?.join("charts.json"))
}

/// Insert or update a chart (matched by `id`), returning the full list sorted
/// by name.
#[tauri::command]
fn save_chart(app: AppHandle, chart: SavedChart) -> Result<Vec<SavedChart>, String> {
    let path = config_dir(&app)?.join("charts.json");
    let mut charts: Vec<SavedChart> = read_json(&path)?;
    match charts.iter_mut().find(|c| c.id == chart.id) {
        Some(existing) => *existing = chart,
        None => charts.push(chart),
    }
    charts.sort_by_key(|a| a.name.to_lowercase());
    write_json(&path, &charts)?;
    Ok(charts)
}

#[tauri::command]
fn delete_chart(app: AppHandle, id: String) -> Result<Vec<SavedChart>, String> {
    let path = config_dir(&app)?.join("charts.json");
    let mut charts: Vec<SavedChart> = read_json(&path)?;
    charts.retain(|c| c.id != id);
    write_json(&path, &charts)?;
    Ok(charts)
}

/// The user's ordered list of chart categories (independent of which charts
/// currently use them, so an empty category persists).
#[tauri::command]
fn list_categories(app: AppHandle) -> Result<Vec<String>, String> {
    read_json(&config_dir(&app)?.join("categories.json"))
}

/// Rename a category, reassigning every chart that used it. Renaming onto an
/// existing name merges the two. Returns the updated category list.
#[tauri::command]
fn rename_category(app: AppHandle, old: String, new: String) -> Result<Vec<String>, String> {
    let new = new.trim().to_string();
    if new.is_empty() {
        return Err("Category name cannot be empty".into());
    }
    let dir = config_dir(&app)?;
    let cat_path = dir.join("categories.json");
    let mut cats: Vec<String> = read_json(&cat_path)?;
    if let Some(pos) = cats.iter().position(|c| c == &old) {
        // Merge into an existing name, otherwise rename in place.
        if new != old && cats.iter().any(|c| c == &new) {
            cats.remove(pos);
        } else {
            cats[pos] = new.clone();
        }
    }
    write_json(&cat_path, &cats)?;
    let chart_path = dir.join("charts.json");
    let mut charts: Vec<SavedChart> = read_json(&chart_path)?;
    let mut changed = false;
    for c in charts.iter_mut() {
        if c.category.as_deref() == Some(old.as_str()) {
            c.category = Some(new.clone());
            changed = true;
        }
    }
    if changed {
        write_json(&chart_path, &charts)?;
    }
    Ok(cats)
}

/// Replace the whole category list. Any saved chart whose category no longer
/// exists is reset to Uncategorized so the two files stay consistent.
#[tauri::command]
fn save_categories(app: AppHandle, categories: Vec<String>) -> Result<Vec<String>, String> {
    let dir = config_dir(&app)?;
    write_json(&dir.join("categories.json"), &categories)?;
    let chart_path = dir.join("charts.json");
    let mut charts: Vec<SavedChart> = read_json(&chart_path)?;
    let mut changed = false;
    for c in charts.iter_mut() {
        if let Some(cat) = &c.category {
            if !categories.contains(cat) {
                c.category = None;
                changed = true;
            }
        }
    }
    if changed {
        write_json(&chart_path, &charts)?;
    }
    Ok(categories)
}

/// Calculation settings for the analysis (same knobs as a birth cast).
#[derive(Debug, Deserialize)]
struct AnalysisSettings {
    #[serde(default)]
    ayanamsa: Option<String>,
    #[serde(default)]
    node: Option<String>,
    #[serde(default)]
    varga_methods: Option<BTreeMap<String, u8>>,
    /// Calculation preferences (positions, bhava/chalit method …).
    #[serde(default)]
    calc: Option<BTreeMap<String, u8>>,
}

/// Which charts form the comparison baseline.
/// `mode`: `"allOthers"` (every chart not in the category), `"whole"` (all saved
/// charts), or `"category"` (another category named by `category`).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BaselineSpec {
    mode: String,
    #[serde(default)]
    category: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CellDto {
    bucket: String,
    cat_count: u32,
    cat_pct: f64,
    base_count: u32,
    base_pct: f64,
    /// `cat_pct / base_pct`; `None` when the baseline never shows this bucket.
    ratio: Option<f64>,
    score: f64,
    low_confidence: bool,
    only_in_group: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct BodyCellsDto {
    body: String,
    cells: Vec<CellDto>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ConjCellDto {
    a: String,
    b: String,
    #[serde(flatten)]
    cell: CellDto,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct VargaAnalysisDto {
    code: String,
    name: String,
    sign: Vec<BodyCellsDto>,
    element: Vec<BodyCellsDto>,
    house: Vec<BodyCellsDto>,
    house_chalit: Vec<BodyCellsDto>,
    nakshatra: Vec<BodyCellsDto>,
    shift: Vec<BodyCellsDto>,
    vargottama_signs: Vec<BodyCellsDto>,
    conjunctions: Vec<ConjCellDto>,
}

/// Just enough of a saved chart to identify it in a drill-down list.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ChartRefDto {
    name: String,
    date: String,
    time: String,
    place: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AnalysisResponse {
    category: String,
    n_category: usize,
    baseline_label: String,
    n_baseline: usize,
    min_support: u32,
    vargas: Vec<VargaAnalysisDto>,
    /// Retrograde-vs-direct per retro-capable graha — a chart-level metric (same
    /// across vargas); each body's cells are [Direct, Retrograde].
    retrograde: Vec<BodyCellsDto>,
    /// Per-chart D1 sidereal longitudes of the 10 bodies (grahas 0–8, Lagna 9),
    /// for the category and baseline — the frontend derives presiding deities
    /// for any deity-carrying varga from these.
    cat_longitudes: Vec<[f64; 10]>,
    base_longitudes: Vec<[f64; 10]>,
    /// The category charts behind `cat_longitudes`, index-aligned — enough to
    /// name the charts sitting in a bucket without sending whole records.
    cat_charts: Vec<ChartRefDto>,
}

fn body_label(body: jyotish_core::Body) -> String {
    match body {
        jyotish_core::Body::Graha(g) => g.to_string(),
        jyotish_core::Body::Lagna => "Lagna".to_string(),
    }
}

fn cell_dto(c: &jyotish_core::Cell, label: String) -> CellDto {
    CellDto {
        bucket: label,
        cat_count: c.cat_count,
        cat_pct: c.cat_pct,
        base_count: c.base_count,
        base_pct: c.base_pct,
        ratio: c.ratio,
        score: c.score,
        low_confidence: c.low_confidence,
        only_in_group: c.only_in_group,
    }
}

/// Map a body's cells to DTOs, labelling each bucket via `label(bucket_index)`.
fn body_cells_dto(bc: &jyotish_core::BodyCells, label: impl Fn(usize) -> String) -> BodyCellsDto {
    BodyCellsDto {
        body: body_label(bc.body),
        cells: bc.cells.iter().map(|c| cell_dto(c, label(c.bucket))).collect(),
    }
}

fn sign_label(i: usize) -> String {
    Rashi::ALL[i].to_string()
}
fn house_label(i: usize) -> String {
    format!("{}", i + 1)
}
fn element_label(i: usize) -> String {
    jyotish_core::Element::ALL[i].to_string()
}
fn nak_label(i: usize) -> String {
    Nakshatra::ALL[i].name().to_string()
}
fn retro_label(i: usize) -> String {
    if i == 1 {
        "Retrograde".into()
    } else {
        "Direct".into()
    }
}
/// Shift buckets are counted like houses — the body's own D1 sign is the 1st —
/// so label them as ordinals, naming the 1st for what it is.
fn shift_label(i: usize) -> String {
    match i + 1 {
        1 => "1st (vargottama)".into(),
        2 => "2nd".into(),
        3 => "3rd".into(),
        n => format!("{n}th"),
    }
}

/// Combine a saved chart's date/time/place with the app's analysis settings into
/// a `BirthInput` for casting.
fn saved_to_birth_input(c: &SavedChart, settings: &AnalysisSettings) -> BirthInput {
    // date "YYYY-MM-DD", time "HH:MM[:SS]".
    let d: Vec<i64> = c.date.split('-').filter_map(|x| x.parse().ok()).collect();
    let t: Vec<u32> = c.time.split(':').filter_map(|x| x.parse().ok()).collect();
    BirthInput {
        year: *d.first().unwrap_or(&2000) as i32,
        month: *d.get(1).unwrap_or(&1) as u32,
        day: *d.get(2).unwrap_or(&1) as u32,
        hour: *t.first().unwrap_or(&0),
        minute: *t.get(1).unwrap_or(&0),
        second: *t.get(2).unwrap_or(&0),
        timezone: c.timezone.clone(),
        latitude: c.latitude,
        longitude: c.longitude,
        ayanamsa: settings.ayanamsa.clone(),
        node: settings.node.clone(),
        varga_methods: settings.varga_methods.clone(),
        // Karakas aren't used in comparative analysis.
        karaka_scheme: None,
        calc: settings.calc.clone(),
        calendar: c.calendar.clone(),
        sex: None,
    }
}

/// Run the comparative analysis over an in-memory chart list. Split out from the
/// command so it is testable without an `AppHandle`.
fn run_analysis(
    charts: &[SavedChart],
    category: &str,
    baseline: &BaselineSpec,
    settings: &AnalysisSettings,
    min_support: u32,
) -> Result<AnalysisResponse, String> {
    let in_category = |c: &SavedChart| c.category.as_deref() == Some(category);
    let category_charts: Vec<&SavedChart> = charts.iter().filter(|c| in_category(c)).collect();
    if category_charts.is_empty() {
        return Err(format!("No charts in category \"{category}\"."));
    }
    let (baseline_charts, baseline_label): (Vec<&SavedChart>, String) = match baseline.mode.as_str() {
        "whole" => (charts.iter().collect(), "whole library".into()),
        "category" => {
            let name = baseline.category.clone().unwrap_or_default();
            (
                charts.iter().filter(|c| c.category.as_deref() == Some(name.as_str())).collect(),
                format!("category \"{name}\""),
            )
        }
        // "allOthers" (default)
        _ => (charts.iter().filter(|c| !in_category(c)).collect(), "all other charts".into()),
    };

    // Cast every needed chart once (each ephemeris call sets and uses the
    // sidereal mode atomically, under jyotish-ephemeris's lock). Also carries
    // each chart's per-graha retrograde flags and per-body
    // D1 longitudes (grahas 0–8, Lagna 9) — the latter lets the frontend derive
    // presiding deities for any deity-carrying varga via `deities.ts`.
    let cast = |c: &SavedChart| -> Result<(Vec<VargaPlacements>, [bool; 9], [f64; 10]), String> {
        let birth = saved_to_birth_input(c, settings);
        let bd = birthdata_from(&birth)?;
        check_jd_range(bd.julian_day_ut().map_err(|e| e.to_string())?)?;
        let chart = engine_cast(&bd, settings_for(&birth)).map_err(|e| e.to_string())?;
        let mut retro = [false; 9];
        let mut lons = [0.0f64; 10];
        for p in &chart.grahas {
            retro[p.graha as usize] = p.retrograde;
            lons[p.graha as usize] = p.longitude;
        }
        lons[9] = chart.lagna.longitude;
        Ok((chart_placements_for(&chart, &birth), retro, lons))
    };

    type Cast = (Vec<VargaPlacements>, [bool; 9], [f64; 10]);
    let cat_cast: Vec<Cast> = category_charts
        .iter()
        .map(|c| cast(c).map_err(|e| format!("“{}”: {e}", c.name)))
        .collect::<Result<_, _>>()?;
    let base_cast: Vec<Cast> = baseline_charts
        .iter()
        .map(|c| cast(c).map_err(|e| format!("“{}”: {e}", c.name)))
        .collect::<Result<_, _>>()?;
    let cat_placements: Vec<&Vec<VargaPlacements>> = cat_cast.iter().map(|(p, ..)| p).collect();
    let base_placements: Vec<&Vec<VargaPlacements>> = base_cast.iter().map(|(p, ..)| p).collect();
    let cat_retro: Vec<[bool; 9]> = cat_cast.iter().map(|(_, r, _)| *r).collect();
    let base_retro: Vec<[bool; 9]> = base_cast.iter().map(|(_, r, _)| *r).collect();
    let cat_longitudes: Vec<[f64; 10]> = cat_cast.iter().map(|(_, _, l)| *l).collect();
    let base_longitudes: Vec<[f64; 10]> = base_cast.iter().map(|(_, _, l)| *l).collect();

    // The rasi (D1) placements each varga's shift metric is measured against.
    // D1 is the first of the Shodasavarga, so it is index 0 of every chart's
    // placement list — and its own shift is trivially vargottama throughout.
    let cat_d1: Vec<VargaPlacements> = cat_placements.iter().map(|p| p[0]).collect();
    let base_d1: Vec<VargaPlacements> = base_placements.iter().map(|p| p[0]).collect();

    let vargas = Varga::SHODASAVARGA
        .iter()
        .enumerate()
        .map(|(vi, v)| {
            let cat: Vec<VargaPlacements> = cat_placements.iter().map(|p| p[vi]).collect();
            let base: Vec<VargaPlacements> = base_placements.iter().map(|p| p[vi]).collect();
            let tables = jyotish_core::analyze_varga(&cat, &base, &cat_d1, &base_d1, min_support);
            VargaAnalysisDto {
                code: v.code().to_string(),
                name: v.name().to_string(),
                sign: tables.sign.iter().map(|bc| body_cells_dto(bc, sign_label)).collect(),
                element: tables.element.iter().map(|bc| body_cells_dto(bc, element_label)).collect(),
                house: tables.house.iter().map(|bc| body_cells_dto(bc, house_label)).collect(),
                house_chalit: tables.house_chalit.iter().map(|bc| body_cells_dto(bc, house_label)).collect(),
                nakshatra: tables.nakshatra.iter().map(|bc| body_cells_dto(bc, nak_label)).collect(),
                shift: tables.shift.iter().map(|bc| body_cells_dto(bc, shift_label)).collect(),
                vargottama_signs: tables
                    .vargottama_signs
                    .iter()
                    .map(|bc| body_cells_dto(bc, sign_label))
                    .collect(),
                conjunctions: tables
                    .conjunctions
                    .iter()
                    .map(|cc| ConjCellDto {
                        a: cc.a.to_string(),
                        b: cc.b.to_string(),
                        cell: cell_dto(&cc.cell, String::new()),
                    })
                    .collect(),
            }
        })
        .collect();

    let retrograde = jyotish_core::analyze_retrograde(&cat_retro, &base_retro, min_support)
        .iter()
        .map(|bc| body_cells_dto(bc, retro_label))
        .collect();

    Ok(AnalysisResponse {
        category: category.to_string(),
        n_category: category_charts.len(),
        baseline_label,
        n_baseline: baseline_charts.len(),
        min_support,
        vargas,
        retrograde,
        cat_longitudes,
        base_longitudes,
        // Same order as `category_charts`, so it stays aligned with the
        // longitudes and placements derived from it above.
        cat_charts: category_charts
            .iter()
            .map(|c| ChartRefDto {
                name: c.name.clone(),
                date: c.date.clone(),
                time: c.time.clone(),
                place: c.place.clone(),
            })
            .collect(),
    })
}

/// Comparative analysis over a category vs a baseline. Reads `charts.json`.
/// It casts every chart in both sets, which can take seconds over a large
/// library, so it runs off the main thread to keep the window responsive.
#[tauri::command]
async fn analyze_category(
    app: AppHandle,
    category: String,
    baseline: BaselineSpec,
    settings: AnalysisSettings,
    min_support: u32,
) -> Result<AnalysisResponse, String> {
    let charts: Vec<SavedChart> = read_json(&config_dir(&app)?.join("charts.json"))?;
    tauri::async_runtime::spawn_blocking(move || {
        run_analysis(&charts, &category, &baseline, &settings, min_support)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// The Swiss Ephemeris sidereal mode is process-global, so tests that cast
    /// (and may set different ayanamsas/nodes) must not run concurrently.
    static SIDEREAL_LOCK: Mutex<()> = Mutex::new(());

    fn scratch_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("jyotish-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn write_json_replaces_the_file_and_leaves_no_temp() {
        let d = scratch_dir("write");
        let p = d.join("settings.json");
        write_json(&p, &vec![1, 2, 3]).unwrap();
        write_json(&p, &vec![4]).unwrap();
        assert_eq!(read_json::<Vec<i32>>(&p).unwrap(), vec![4]);
        let names: Vec<_> = std::fs::read_dir(&d).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(names, vec![std::ffi::OsString::from("settings.json")]);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn unreadable_json_is_kept_aside_before_it_can_be_overwritten() {
        let d = scratch_dir("corrupt");
        let p = d.join("charts.json");
        std::fs::write(&p, "[{\"name\": ").unwrap();
        assert!(read_json::<Vec<i32>>(&p).is_err());
        assert_eq!(std::fs::read_to_string(d.join("charts.json.corrupt")).unwrap(), "[{\"name\": ");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn out_of_range_coordinates_are_refused() {
        let mut b = delhi_1990();
        b.latitude = 95.0;
        assert!(cast_chart(b).unwrap_err().contains("Latitude"));
        let mut b = delhi_1990();
        b.longitude = -181.0;
        assert!(cast_chart(b).unwrap_err().contains("Longitude"));
    }

    fn search_input(calc: &[(&str, u8)], place: Option<(f64, f64)>) -> EphemerisSearchInput {
        EphemerisSearchInput {
            body: "Sun".into(),
            kind: "sign".into(),
            target: "Aries".into(),
            start_date: "2000-01-01".into(),
            end_date: "2000-12-31".into(),
            ayanamsa: "Lahiri".into(),
            node: "True".into(),
            calc: Some(calc.iter().map(|&(k, v)| (k.to_string(), v)).collect()),
            latitude: place.map(|p| p.0),
            longitude: place.map(|p| p.1),
        }
    }

    #[test]
    fn ephemeris_search_follows_the_calculation_settings() {
        let s = search_settings(&search_input(&[("Nutation", 0), ("Aberration", 0)], None));
        assert!(!s.positions.nutation && !s.positions.aberration);
        assert_eq!(s.node, NodeModel::True);
        // Default preferences when none are sent.
        let s = search_settings(&search_input(&[], None));
        assert!(s.positions.nutation);
        // Topocentric needs a place: the chart's, if one is open; else geocentric.
        let s = search_settings(&search_input(&[("TopocentricPositions", 1)], Some((28.6, 77.2))));
        assert!(s.positions.topocentric.is_some());
        let s = search_settings(&search_input(&[("TopocentricPositions", 1)], None));
        assert!(s.positions.topocentric.is_none());
    }

    fn on_date(y: i32, m: u32, d: u32, calendar: &str) -> BirthInput {
        BirthInput {
            year: y,
            month: m,
            day: d,
            timezone: "+00:00".into(),
            calendar: Some(calendar.into()),
            ..delhi_1990()
        }
    }

    #[test]
    fn julian_birth_dates_are_read_in_the_julian_calendar() {
        let _g = SIDEREAL_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let jd = |b: BirthInput| cast_chart(b).unwrap().jd_ut;
        // 1 Jan 1500 (Julian) is 10 Jan 1500 (Gregorian).
        assert!((jd(on_date(1500, 1, 1, "Julian")) - jd(on_date(1500, 1, 10, "Gregorian"))).abs() < 1e-9);
        // 29 Feb 1500 exists only in the Julian calendar.
        assert!(cast_chart(on_date(1500, 2, 29, "Julian")).is_ok());
        assert!(cast_chart(on_date(1500, 2, 29, "Gregorian")).is_err());
        assert!(cast_chart(on_date(1500, 4, 31, "Julian")).is_err());
    }

    #[test]
    fn julian_charts_get_their_annual_moments_in_the_julian_calendar() {
        let _g = SIDEREAL_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let birth = on_date(1500, 1, 1, "Julian");
        let tp = tithi_pravesha(birth.clone(), 1520).unwrap();
        // Re-cast from the returned parts, read as Julian (as the app does):
        // the same instant as the annual chart.
        let p = &tp.parts;
        let again = BirthInput {
            year: p.year,
            month: p.month,
            day: p.day,
            hour: p.hour,
            minute: p.minute,
            second: p.second,
            ..birth.clone()
        };
        let jd = cast_chart(again).unwrap().jd_ut;
        assert!((jd - tp.chart.jd_ut).abs() < 1.0 / 86400.0, "{jd} vs {}", tp.chart.jd_ut);
        assert!(tp.moment.starts_with(&format!("{:04}-{:02}-{:02}", p.year, p.month, p.day)));
    }

    #[test]
    fn a_fresh_install_gets_the_default_charts_once() {
        let d = scratch_dir("defaults");
        seed_default_charts(&d).unwrap();
        let charts: Vec<SavedChart> = read_json(&d.join("charts.json")).unwrap();
        let names: Vec<&str> = charts.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(
            names,
            ["Aakash (AC Astro)", "BV Raman", "KN Rao", "Nathan Bernhardt", "PVR Narasimha Rao", "Sanjay Rath"]
        );
        let cats: Vec<String> = read_json(&d.join("categories.json")).unwrap();
        assert_eq!(cats, ["Astrologers", "Author"]);
        // Every default chart casts.
        for c in &charts {
            let _g = SIDEREAL_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            let ok = cast_chart(saved_to_birth_input(
                c,
                &AnalysisSettings { ayanamsa: None, node: None, varga_methods: None, calc: None },
            ))
            .is_ok();
            assert!(ok, "{} doesn't cast", c.name);
        }
        // Not again: a library the user emptied stays empty.
        write_json(&d.join("charts.json"), &Vec::<SavedChart>::new()).unwrap();
        seed_default_charts(&d).unwrap();
        assert!(read_json::<Vec<SavedChart>>(&d.join("charts.json")).unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn an_existing_library_is_left_alone() {
        let d = scratch_dir("existing");
        write_json(&d.join("charts.json"), &vec![saved("x", "Mine", Some("Friends"))]).unwrap();
        write_json(&d.join("categories.json"), &vec!["Friends".to_string()]).unwrap();
        seed_default_charts(&d).unwrap();
        let charts: Vec<SavedChart> = read_json(&d.join("charts.json")).unwrap();
        assert_eq!(charts.len(), 1);
        let cats: Vec<String> = read_json(&d.join("categories.json")).unwrap();
        assert_eq!(cats, ["Friends"]);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn node_from_name_parses_custom() {
        assert_eq!(node_from_name("Mean"), NodeModel::Mean);
        assert_eq!(node_from_name("True"), NodeModel::True);
        assert_eq!(node_from_name("Custom:620"), NodeModel::Custom(620));
        assert_eq!(node_from_name("Custom:5000"), NodeModel::Custom(1000));
        assert_eq!(node_from_name("Custom:"), NodeModel::Mean);
        assert_eq!(node_from_name("Custom:abc"), NodeModel::Mean);
        assert_eq!(node_from_name("Custom"), NodeModel::Mean);
    }

    #[test]
    fn old_settings_without_node_blend_load() {
        let s: AppSettings = serde_json::from_str(r#"{"node":"True"}"#).unwrap();
        assert_eq!(s.node_blend, None);
    }

    #[test]
    fn node_span_gives_mean_and_true_rahu() {
        let _g = SIDEREAL_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let span = node_span(delhi_1990()).unwrap();
        let arc = (span.true_node - span.mean + 540.0).rem_euclid(360.0) - 180.0;
        assert!(arc.abs() < 2.0, "mean {} true {}", span.mean, span.true_node);
        let mut b = delhi_1990();
        b.node = Some("True".into());
        let rahu = cast_chart(b).unwrap().grahas.iter().find(|g| g.graha == "Rahu").unwrap().longitude;
        assert!((rahu - span.true_node).abs() < 1e-6);
    }

    fn delhi_1990() -> BirthInput {
        BirthInput {
            year: 1990,
            month: 3,
            day: 15,
            hour: 14,
            minute: 30,
            second: 0,
            timezone: "Asia/Kolkata".into(),
            latitude: 28.6139,
            longitude: 77.209,
            ayanamsa: None,
            node: None,
            varga_methods: None,
            karaka_scheme: None,
            calc: None,
            calendar: None,
            sex: None,
        }
    }

    fn saved(id: &str, name: &str, category: Option<&str>) -> SavedChart {
        SavedChart {
            id: id.into(),
            name: name.into(),
            place: "New Delhi".into(),
            date: "1990-03-15".into(),
            time: "14:30:00".into(),
            timezone: "Asia/Kolkata".into(),
            latitude: 28.6139,
            longitude: 77.209,
            category: category.map(|c| c.into()),
            rodden_rating: None,
            calendar: None,
            sex: None,
        }
    }

    #[test]
    fn run_analysis_counts_category_and_baseline() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let charts = vec![
            saved("1", "A", Some("Cat")),
            saved("2", "B", Some("Cat")),
            saved("3", "C", None), // baseline (outside the category)
        ];
        let settings = AnalysisSettings { ayanamsa: None, node: None, varga_methods: None, calc: None };
        let baseline = BaselineSpec { mode: "allOthers".into(), category: None };
        let res = run_analysis(&charts, "Cat", &baseline, &settings, 3).unwrap();

        assert_eq!(res.n_category, 2);
        assert_eq!(res.n_baseline, 1);
        assert_eq!(res.vargas.len(), 16);
        assert_eq!(res.vargas[0].code, "D1");
        // Sign and element tables have 10 bodies (9 grahas + Lagna); house 9.
        assert_eq!(res.vargas[0].sign.len(), 10);
        assert_eq!(res.vargas[0].element.len(), 10);
        // The element table groups the same placements into four buckets, so
        // each body's counts still total the category size.
        for bc in &res.vargas[0].element {
            assert_eq!(bc.cells.len(), 4);
            assert_eq!(bc.cells.iter().map(|c| c.cat_count).sum::<u32>(), 2, "{}", bc.body);
        }
        assert_eq!(res.vargas[0].element[0].cells[0].bucket, "Fire");
        assert_eq!(res.vargas[0].house.len(), 9);
        assert_eq!(res.vargas[0].house_chalit.len(), 9);
        assert_eq!(res.vargas[0].conjunctions.len(), 36);
        // Retrograde is chart-level: the five retro-capable grahas.
        assert_eq!(res.retrograde.len(), 5);
        // Per-body D1 longitudes are carried for the frontend deity metric
        // (one array of 10 bodies per category chart).
        assert_eq!(res.cat_longitudes.len(), 2);
        assert!(res.cat_longitudes.iter().all(|l| l.iter().all(|&x| (0.0..360.0).contains(&x))));
        // Chart identities ride alongside, index-aligned, so the frontend can
        // name the charts behind a deity bucket.
        assert_eq!(res.cat_charts.len(), res.cat_longitudes.len());
        assert_eq!(res.cat_charts[0].name, "A");
        assert_eq!(res.cat_charts[1].name, "B");
        assert_eq!(res.cat_charts[0].date, "1990-03-15");
        assert_eq!(res.cat_charts[0].time, "14:30:00");
        assert_eq!(res.cat_charts[0].place, "New Delhi");
        // The two identical category charts place each graha's sign in exactly
        // one bucket with count 2.
        let sun = &res.vargas[0].sign[0];
        assert_eq!(sun.body, "Sun");
        assert_eq!(sun.cells.iter().map(|c| c.cat_count).sum::<u32>(), 2);

        // Shift is measured per varga against D1, over the same ten bodies. In
        // D1 itself every body is trivially vargottama.
        assert_eq!(res.vargas[0].shift.len(), 10);
        for bc in &res.vargas[0].shift {
            assert_eq!(bc.cells[0].bucket, "1st (vargottama)");
            assert_eq!(bc.cells[0].cat_count, 2, "{} in D1", bc.body);
        }
        // In a real varga each body still falls in exactly one bucket per chart.
        let d9 = res.vargas.iter().find(|v| v.code == "D9").unwrap();
        for bc in &d9.shift {
            assert_eq!(bc.cells.iter().map(|c| c.cat_count).sum::<u32>(), 2, "{}", bc.body);
        }
        // The vargottama sign breakdown accounts for exactly the charts in the
        // vargottama bucket, and is labelled by sign.
        assert_eq!(d9.vargottama_signs.len(), 10);
        for (shift, signs) in d9.shift.iter().zip(&d9.vargottama_signs) {
            assert_eq!(shift.body, signs.body);
            assert_eq!(
                signs.cells.iter().map(|c| c.cat_count).sum::<u32>(),
                shift.cells[0].cat_count,
                "{}",
                signs.body
            );
        }
        assert_eq!(d9.vargottama_signs[0].cells[0].bucket, Rashi::ALL[0].to_string());
    }

    #[test]
    fn rasi_dasha_returns_dated_periods() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let nar = get_rasi_dasha(delhi_1990(), "Narayana".into(), None, None, None, None).unwrap();
        assert!(nar.len() > 12 && nar.len() <= 24); // two cycles (zero-length remainders dropped)
                                                    // Parasara's Chara: two cycles (the second the rest of each sign's 12
                                                    // years; signs with a full 12 drop out of it).
        let chara = get_rasi_dasha(delhi_1990(), "Chara".into(), None, None, None, None).unwrap();
        assert!(chara.len() > 12 && chara.len() <= 24);
        let total: f64 = chara.iter().map(|m| m.end_jd - m.start_jd).sum();
        assert!((total / 365.2563627 - 144.0).abs() < 1e-6);
        let kn = get_rasi_dasha(delhi_1990(), "Chara (K.N. Rao)".into(), None, None, None, None).unwrap();
        assert_eq!(kn.len(), 12); // one cycle
                                  // K. N. Rao: antardasas end with the dasha sign.
        for m in &kn {
            assert_eq!(m.antars[11].lord, m.lord);
        }
        // Periods are consecutive and each maha's antars tile the maha span.
        for md in [&nar, &chara, &kn] {
            for w in md.windows(2) {
                assert!((w[0].end_jd - w[1].start_jd).abs() < 1e-6);
            }
            for m in md {
                assert_eq!(m.antars.len(), 12);
                assert!((m.antars[0].start_jd - m.start_jd).abs() < 1e-6);
                assert!((m.antars[11].end_jd - m.end_jd).abs() < 1e-6);
            }
        }
        assert!(get_rasi_dasha(delhi_1990(), "Bogus".into(), None, None, None, None).is_err());
    }

    /// PVR's book examples (as PyJHora tests them): Narayana dasa (sign, years)
    /// for the first twenty periods.
    #[test]
    fn narayana_matches_pvr_book_examples() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let mk = |y, mo, d, h, mi, tz: &str, lat, lon| BirthInput {
            year: y,
            month: mo,
            day: d,
            hour: h,
            minute: mi,
            second: 0,
            timezone: tz.into(),
            latitude: lat,
            longitude: lon,
            ayanamsa: Some("Lahiri".into()),
            node: None,
            varga_methods: None,
            karaka_scheme: None,
            calc: None,
            calendar: None,
            sex: None,
        };
        let got = |b: BirthInput| -> Vec<(usize, i32)> {
            get_rasi_dasha(b, "Narayana".into(), None, None, None, None)
                .unwrap()
                .iter()
                .take(20)
                .map(|m| {
                    let s = Rashi::ALL.iter().position(|r| r.to_string() == m.lord).unwrap();
                    (s, ((m.end_jd - m.start_jd) / 365.2563627).round() as i32)
                })
                .collect()
        };
        // Example 66 / Chart 23.
        let a = got(mk(1912, 8, 8, 19, 38, "+05:30", 13.0, 77.0 + 35.0 / 60.0));
        assert_eq!(
            a,
            vec![
                (4, 1),
                (9, 8),
                (2, 2),
                (7, 9),
                (0, 4),
                (5, 1),
                (10, 9),
                (3, 3),
                (8, 11),
                (1, 3),
                (6, 10),
                (11, 4),
                (4, 11),
                (9, 4),
                (2, 10),
                (7, 3),
                (0, 8),
                (5, 11),
                (10, 3),
                (3, 9)
            ]
        );
        // Exercise 27 / Chart 21.
        let b = got(mk(1960, 11, 25, 0, 22, "-05:00", 38.0 + 54.0 / 60.0, -(77.0 + 2.0 / 60.0)));
        assert_eq!(
            b,
            vec![
                (10, 2),
                (5, 11),
                (0, 2),
                (7, 3),
                (2, 4),
                (9, 1),
                (4, 9),
                (11, 3),
                (6, 2),
                (1, 7),
                (8, 12),
                (3, 5),
                (10, 10),
                (5, 1),
                (0, 10),
                (7, 9),
                (2, 8),
                (9, 11),
                (4, 3),
                (11, 9)
            ]
        );
    }

    /// PyJHora's JHora-derived example: Chennai 1996-12-07 10:34 IST.
    #[test]
    fn chara_matches_jhora_chennai() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let birth = BirthInput {
            year: 1996,
            month: 12,
            day: 7,
            hour: 10,
            minute: 34,
            second: 0,
            timezone: "+05:30".into(),
            latitude: 13.0878,
            longitude: 80.2785,
            ayanamsa: Some("Lahiri".into()),
            node: None,
            varga_methods: None,
            karaka_scheme: None,
            calc: None,
            calendar: None,
            sex: None,
        };
        let years = |v: &[RasiMahaDto]| {
            v.iter().map(|m| ((m.end_jd - m.start_jd) / 365.2563627).round() as i32).collect::<Vec<_>>()
        };
        let signs = |v: &[RasiMahaDto]| v.iter().map(|m| m.lord.clone()).collect::<Vec<_>>();
        let kn = get_rasi_dasha(birth.clone(), "Chara (K.N. Rao)".into(), None, None, None, None).unwrap();
        let pa = get_rasi_dasha(birth.clone(), "Chara".into(), None, None, None, None).unwrap();
        eprintln!(
            "KN signs {:?}\nKN years {:?}\nPA signs {:?}\nPA years {:?}",
            signs(&kn),
            years(&kn),
            signs(&pa),
            years(&pa)
        );
        assert_eq!(years(&kn), vec![10, 12, 4, 12, 9, 9, 9, 6, 5, 4, 3, 11]);
        // Parasara: the same first cycle, then the remainders (zero-length ones dropped).
        assert_eq!(years(&pa), vec![10, 12, 4, 12, 9, 9, 9, 6, 5, 4, 3, 11, 2, 8, 3, 3, 3, 6, 7, 8, 9, 1]);
    }

    /// The Jaimini rasi dashas on the Chennai 1996 chart against JHora's output
    /// as recorded in PyJHora's tests (sign index, years).
    #[test]
    fn jaimini_dashas_match_jhora_chennai() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let birth = BirthInput {
            year: 1996,
            month: 12,
            day: 7,
            hour: 10,
            minute: 34,
            second: 0,
            timezone: "+05:30".into(),
            latitude: 13.0878,
            longitude: 80.2785,
            ayanamsa: Some("Lahiri".into()),
            node: None,
            varga_methods: None,
            karaka_scheme: None,
            calc: None,
            calendar: None,
            sex: None,
        };
        let run = |sys: &str, n: usize| -> Vec<(usize, f64)> {
            get_rasi_dasha(birth.clone(), sys.into(), None, None, None, None)
                .unwrap()
                .iter()
                .take(n)
                .map(|m| {
                    let i = Rashi::ALL.iter().position(|r| r.to_string() == m.lord).unwrap();
                    (i, ((m.end_jd - m.start_jd) / 365.2563627 * 100.0).round() / 100.0)
                })
                .collect()
        };
        let exp = |v: &[(usize, f64)]| v.to_vec();
        assert_eq!(run("Navamsa", 12), (0..12).map(|i| ((10 + i) % 12, 9.0)).collect::<Vec<_>>());
        assert_eq!(
            run("Sthira", 12),
            exp(&[
                (8, 9.),
                (9, 7.),
                (10, 8.),
                (11, 9.),
                (0, 7.),
                (1, 8.),
                (2, 9.),
                (3, 7.),
                (4, 8.),
                (5, 9.),
                (6, 7.),
                (7, 8.)
            ])
        );
        assert_eq!(
            run("Trikona", 12),
            exp(&[
                (5, 9.),
                (4, 9.),
                (3, 9.),
                (2, 6.),
                (1, 5.),
                (0, 4.),
                (11, 3.),
                (10, 11.),
                (9, 10.),
                (8, 12.),
                (7, 4.),
                (6, 12.)
            ])
        );
        assert_eq!(
            run("Mandooka (K.N. Rao)", 12),
            exp(&[
                (3, 10.),
                (0, 5.),
                (9, 11.),
                (6, 12.),
                (2, 10.),
                (11, 4.),
                (8, 12.),
                (5, 10.),
                (1, 8.),
                (10, 2.),
                (7, 4.),
                (4, 4.)
            ])
        );
        assert_eq!(
            run("Lagnamsaka", 17),
            exp(&[
                (3, 9.),
                (2, 6.),
                (1, 5.),
                (0, 4.),
                (11, 3.),
                (10, 11.),
                (9, 10.),
                (8, 12.),
                (7, 4.),
                (6, 12.),
                (5, 9.),
                (4, 9.),
                (3, 3.),
                (2, 6.),
                (1, 7.),
                (0, 8.),
                (11, 9.)
            ])
        );
        // Varnada: Sagittarius holds the Varnada Lagna, so its first period is empty.
        assert_eq!(
            run("Varnada", 11),
            exp(&[
                (11, 3.),
                (10, 2.),
                (9, 1.),
                (7, 11.),
                (6, 10.),
                (5, 9.),
                (4, 8.),
                (3, 7.),
                (2, 6.),
                (1, 5.),
                (0, 4.)
            ])
        );
        assert_eq!(
            run("Yogardha", 12),
            exp(&[
                (3, 8.),
                (2, 7.5),
                (1, 6.5),
                (0, 5.5),
                (11, 6.),
                (10, 9.5),
                (9, 8.5),
                (8, 10.5),
                (7, 6.),
                (6, 9.5),
                (5, 9.),
                (4, 8.5)
            ])
        );
        // PyJHora's chart is a woman's: JHora's Iranganti durations for it.
        let ir: Vec<f64> = run("Chara (Iranganti, female)", 15).iter().map(|x| x.1).collect();
        assert_eq!(ir, vec![12., 3., 9., 3., 10., 5., 8., 9., 11., 2., 12., 9., 9., 3., 9.]);
        // Brahma dasa: from Sagittarius (Brahma Jupiter's sign); the odd signs'
        // years agree with PyJHora (which counts even signs to the 6th lord, where
        // JHora 7.1's code takes the 8th).
        let br = run("Brahma", 12);
        assert_eq!(br.iter().map(|x| x.0).collect::<Vec<_>>(), vec![8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7]);
        for (i, y) in [(0, 10.), (2, 8.), (4, 8.), (6, 9.), (8, 7.), (10, 2.)] {
            assert_eq!(br[i].1, y);
        }
        // Karaka dasa: karakas Jupiter (AK), Mars, Venus, Sun, Rahu, Mercury,
        // Moon, Saturn with JHora's years; the AK's sub-periods begin with the
        // AmK (Mars, 7/67 of 11 years) and end with the AK.
        let kd = get_rasi_dasha(birth.clone(), "Karaka".into(), None, None, None, None).unwrap();
        let yrs: Vec<(String, i64)> = kd
            .iter()
            .take(8)
            .map(|m| (m.lord.clone(), ((m.end_jd - m.start_jd) / 365.2563627).round() as i64))
            .collect();
        let want = [
            ("Jupiter", 11),
            ("Mars", 7),
            ("Venus", 9),
            ("Sun", 10),
            ("Rahu", 8),
            ("Mercury", 11),
            ("Moon", 9),
            ("Saturn", 2),
        ];
        assert_eq!(yrs, want.iter().map(|(l, y)| (l.to_string(), *y)).collect::<Vec<_>>());
        assert_eq!(kd[0].antars[0].lord, "Mars");
        assert!(
            ((kd[0].antars[0].end_jd - kd[0].antars[0].start_jd) / 365.2563627 - 7.0 * 11.0 / 67.0).abs() < 1e-6
        );
        assert_eq!(kd[0].antars[7].lord, "Jupiter");
        // In an annual chart the whole sequence fits the year about the chart
        // moment, keeping a running dasha's proportion before it.
        let natal = get_rasi_dasha(birth.clone(), "Tithi Ashtottari".into(), None, None, None, None).unwrap();
        let annual =
            get_rasi_dasha(birth.clone(), "Tithi Ashtottari".into(), Some(365.0), None, None, None).unwrap();
        let span = |v: &[RasiMahaDto]| v.last().unwrap().end_jd - v[0].start_jd;
        assert!((span(&annual) - 365.0).abs() < 1e-6);
        let before = |v: &[RasiMahaDto]| (v[0].end_jd - v[0].start_jd, v[1].start_jd - v[0].start_jd);
        let (n0, a0) = (before(&natal), before(&annual));
        assert!((n0.0 / span(&natal) - a0.0 / 365.0).abs() < 1e-9 && (n0.1 / n0.0 - a0.1 / a0.0).abs() < 1e-9);
        // Every listed system computes, its antardasas filling each maha.
        for sys in RASI_DASHAS {
            let v = get_rasi_dasha(birth.clone(), sys.into(), None, None, None, None)
                .unwrap_or_else(|e| panic!("{sys}: {e}"));
            assert!(!v.is_empty(), "{sys}");
            for m in &v {
                let last = m.antars.last().map_or(m.end_jd, |a| a.end_jd);
                assert!((last - m.end_jd).abs() < 1e-6, "{sys} {}", m.lord);
            }
        }
        // Drigdasa: JHora's verified antardasa order in the first (Virgo) dasa.
        let drig = get_rasi_dasha(birth.clone(), "Drig".into(), None, None, None, None).unwrap();
        let ads: Vec<usize> = drig[0]
            .antars
            .iter()
            .map(|a| Rashi::ALL.iter().position(|r| r.to_string() == a.lord).unwrap())
            .collect();
        assert_eq!(ads, vec![11, 8, 5, 2, 7, 4, 1, 10, 3, 0, 9, 6]);
    }

    /// The presets name only real preference keys, methods and menu items.
    #[test]
    fn calc_presets_are_valid() {
        for p in [&PRESET_DEFAULT, &PRESET_AUTHOR] {
            let payload = preset_payload(p);
            assert_eq!(payload.calc.len(), CALC_PREFS.len());
            for (k, v) in PRESET_COMMON.iter().chain(p.calc) {
                let pref = CALC_PREFS.iter().find(|c| c.1 == *k).unwrap_or_else(|| panic!("{k}"));
                assert!(pref.3.iter().any(|c| c.0 == *v), "{k}={v}");
            }
            for (code, m) in p.vargas {
                let methods = VARGA_METHODS.iter().find(|v| v.0 == *code).unwrap().1;
                assert!(methods.iter().any(|x| x.0 == *m), "{code}:{m}");
            }
            // A real ayanamsa name (unknown names fall back to Lahiri).
            assert!(
                p.ayanamsa == "Lahiri" || ayanamsa_from_name(p.ayanamsa) != Ayanamsa::Lahiri,
                "{}",
                p.ayanamsa
            );
        }
    }

    #[test]
    fn cast_chart_populates_chara_karakas() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        // Default (8-karaka) scheme: exactly one AK and one DK, Ketu has none.
        let eight = cast_chart(delhi_1990()).unwrap();
        let ks: Vec<&Option<String>> = eight.grahas.iter().map(|g| &g.karaka).collect();
        assert_eq!(ks.iter().filter(|k| k.as_deref() == Some("AK")).count(), 1);
        assert_eq!(ks.iter().filter(|k| k.as_deref() == Some("DK")).count(), 1);
        assert_eq!(ks.iter().filter(|k| k.is_some()).count(), 8);
        let ketu = eight.grahas.iter().find(|g| g.graha == "Ketu").unwrap();
        assert_eq!(ketu.karaka, None);
        // Same karaka repeats across vargas (D1-based).
        let d9 = eight.vargas.iter().find(|v| v.code == "D9").unwrap();
        for g in &eight.grahas {
            let v = d9.grahas.iter().find(|x| x.graha == g.graha).unwrap();
            assert_eq!(v.karaka, g.karaka);
        }
        // 7-karaka scheme: Rahu also drops out (7 assigned).
        let mut b = delhi_1990();
        b.karaka_scheme = Some(7);
        let seven = cast_chart(b).unwrap();
        assert_eq!(seven.grahas.iter().filter(|g| g.karaka.is_some()).count(), 7);
        let rahu = seven.grahas.iter().find(|g| g.graha == "Rahu").unwrap();
        assert_eq!(rahu.karaka, None);
    }

    #[test]
    fn cast_chart_populates_badhaka_per_varga() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let res = cast_chart(delhi_1990()).unwrap();
        for v in &res.vargas {
            // The sthana's house follows the varga lagna's modality, and its
            // sign sits that many signs from the lagna (whole-sign).
            let lagna = Rashi::ALL.iter().position(|r| r.to_string() == v.lagna.rashi).unwrap();
            let want_house = match lagna % 3 {
                0 => 11,
                1 => 9,
                _ => 7,
            };
            assert_eq!(v.badhaka.house, want_house, "{}", v.code);
            let sthana = Rashi::ALL[(lagna + want_house as usize - 1) % 12];
            assert_eq!(v.badhaka.rashi, sthana.to_string(), "{}", v.code);
            assert_eq!(v.badhaka.badhakesh, sthana.lord().to_string(), "{}", v.code);
        }
    }

    #[test]
    fn chart_placements_has_16_vargas_with_full_bodies() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let birth = delhi_1990();
        let bd = birthdata_from(&birth).unwrap();
        let chart = engine_cast(&bd, settings_for(&birth)).unwrap();
        let placements = chart_placements_for(&chart, &birth);
        assert_eq!(placements.len(), 16); // Shodasavarga
                                          // D1 is first; its lagna sign must equal the cast chart's lagna sign.
        assert_eq!(placements[0].lagna.sign, chart.lagna.rashi);
        // Every graha's D1 sign matches the cast chart.
        for p in &chart.grahas {
            assert_eq!(placements[0].bodies[p.graha as usize].sign, p.rashi);
        }
    }

    #[test]
    fn node_selection_changes_rahu() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let mean = cast_chart(delhi_1990()).unwrap();
        let mut b = delhi_1990();
        b.node = Some("True".into());
        let true_node = cast_chart(b).unwrap();
        // Mean and true nodes differ, so Rahu's longitude changes.
        assert_ne!(mean.planets["Rahu"].position, true_node.planets["Rahu"].position);
        // Ketu stays opposite Rahu under both models.
        for r in [&mean, &true_node] {
            let diff = (r.planets["Ketu"].position - r.planets["Rahu"].position).rem_euclid(360.0);
            assert!((diff - 180.0).abs() < 1e-6);
        }
    }

    #[test]
    fn ayanamsa_selection_changes_positions() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let lahiri = cast_chart(delhi_1990()).unwrap();
        assert!(lahiri.ayanamsa_name.contains("Lahiri"));

        let mut b = delhi_1990();
        b.ayanamsa = Some("Raman".into());
        let raman = cast_chart(b).unwrap();
        assert_eq!(raman.ayanamsa_name, "Raman");
        // Different ayanamsa -> different ayanamsa value and Sun longitude.
        assert!((lahiri.ayanamsa - raman.ayanamsa).abs() > 0.01);
        assert_ne!(lahiri.planets["Sun"].position, raman.planets["Sun"].position);
    }

    fn with_ayanamsa(name: &str) -> BirthInput {
        BirthInput { ayanamsa: Some(name.into()), ..delhi_1990() }
    }

    #[test]
    fn tropical_reckons_signs_and_nakshatras_from_the_equinox() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let r = cast_chart(with_ayanamsa("Tropical")).unwrap();
        assert_eq!(r.ayanamsa_name, "Tropical");
        assert_eq!(r.ayanamsa, 0.0);
        assert_eq!(r.nakshatra_ayanamsa_name, None);
        // 1990-03-15: the tropical Sun is in Pisces near its end, ~24° on.
        let sun = r.grahas.iter().find(|g| g.graha == "Sun").unwrap();
        assert_eq!(sun.rashi, "Pisces");
        assert!(sun.degrees_in_rashi > 20.0);
        // Ashwini starts at 0° tropical Aries, so 354° is Revati.
        assert_eq!(sun.nakshatra, "Revati");
    }

    #[test]
    fn tropical_spica_takes_signs_tropically_and_nakshatras_from_spica() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let hybrid = cast_chart(with_ayanamsa("TropicalSpica")).unwrap();
        let tropical = cast_chart(with_ayanamsa("Tropical")).unwrap();
        let spica = cast_chart(with_ayanamsa("TrueChitraPaksha")).unwrap();
        assert_eq!(hybrid.ayanamsa_name, "Tropical");
        assert_eq!(hybrid.nakshatra_ayanamsa_name.as_deref(), Some("True Chitra Paksha"));
        assert!((hybrid.nakshatra_ayanamsa.unwrap() - spica.ayanamsa).abs() < 0.01);
        // Signs, the wheel and every varga follow the tropical zodiac…
        for ((h, t), s) in hybrid.grahas.iter().zip(&tropical.grahas).zip(&spica.grahas) {
            assert_eq!(h.rashi, t.rashi, "{}", h.graha);
            assert_eq!(h.longitude, t.longitude, "{}", h.graha);
            // …while nakshatras follow Spica.
            assert_eq!((&h.nakshatra, h.pada), (&s.nakshatra, s.pada), "{}", h.graha);
        }
        assert_eq!(hybrid.lagna.rashi, tropical.lagna.rashi);
        let d9 = |r: &ChartResponse| r.vargas.iter().find(|v| v.code == "D9").unwrap().planets["Moon"].position;
        assert_eq!(d9(&hybrid), d9(&tropical));
        // The dashas and the panchanga's nakshatra and yoga follow Spica too.
        assert_eq!(hybrid.panchanga.nakshatra, spica.panchanga.nakshatra);
        assert_eq!(hybrid.panchanga.yoga, spica.panchanga.yoga);
        assert_eq!(hybrid.panchanga.tithi, tropical.panchanga.tithi);
        for (h, s) in hybrid.dashas.iter().zip(&spica.dashas) {
            assert_eq!(h.lord, s.lord);
            assert!((h.start_jd - s.start_jd).abs() < 1e-3, "{}: {} vs {}", h.lord, h.start_jd, s.start_jd);
        }
        // A dasha seeded in a varga maps the tropical varga position into the
        // Spica frame by the chart's offset.
        let opts = DashaOpts {
            starting_point: "Moon".into(),
            varga: "D9".into(),
            seed: "Ashwini".into(),
            backward: false,
            annual_days: None,
            seed_birth: None,
            seed_shift: 0,
            antar_order: 0,
            antizodiacal: false,
        };
        let (_, seed_lon, _) = seed_context(&with_ayanamsa("TropicalSpica"), &opts).unwrap();
        let offset = hybrid.ayanamsa - hybrid.nakshatra_ayanamsa.unwrap();
        let expected = (d9(&hybrid) + offset).rem_euclid(360.0);
        assert!((seed_lon - expected).abs() < 0.01, "seed {seed_lon} vs {expected}");
    }

    #[test]
    fn cast_chart_maps_engine_output() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let r = cast_chart(delhi_1990()).unwrap();
        // Nine grahas in both the component map and the details table.
        assert_eq!(r.planets.len(), 9);
        assert_eq!(r.grahas.len(), 9);
        // Sun sits in Pisces on 1990-03-15 (matches the engine example).
        let sun = r.grahas.iter().find(|g| g.graha == "Sun").unwrap();
        assert_eq!(sun.rashi, "Pisces");
        // Ketu stays opposite Rahu through the mapping.
        let rahu = r.planets["Rahu"].position;
        let ketu = r.planets["Ketu"].position;
        assert!((((ketu - rahu).rem_euclid(360.0)) - 180.0).abs() < 1e-6);
        // The chart's `ascendant` equals the lagna longitude.
        assert!((r.ascendant - r.lagna.longitude).abs() < 1e-9);
        assert!(r.ayanamsa > 23.0 && r.ayanamsa < 24.5);

        // Every divisional chart is present (the Shodasavarga first), D1 first
        // and identical to the top-level (rasi) placement.
        assert_eq!(r.vargas.len(), Varga::ALL.len());
        assert_eq!(r.vargas[0].code, "D1");
        assert_eq!(r.vargas[0].planets["Sun"].position, r.planets["Sun"].position);
        let d9 = r.vargas.iter().find(|v| v.code == "D9").unwrap();
        assert_eq!(d9.divisions, 9);
        assert_eq!(d9.planets.len(), 9);

        // Vimshottari: nine mahadashas spanning ~120 years (actual solar motion,
        // so not an exact 365.25-day multiple).
        assert_eq!(r.dashas.len(), 9);
        let span = r.dashas.last().unwrap().end_jd - r.dashas[0].start_jd;
        assert!((120.0 * 365.0..120.0 * 365.5).contains(&span), "span {span}");
    }

    #[test]
    fn cast_chart_includes_panchanga() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let r = cast_chart(delhi_1990()).unwrap();
        // 1990-03-15 14:30 IST -> Thursday / Jupiter, with a resolved sunrise.
        assert_eq!(r.panchanga.vara, "Thursday");
        assert_eq!(r.panchanga.vara_lord, "Jupiter");
        assert!(r.panchanga.sunrise.is_some());
        assert!(!r.panchanga.tithi.is_empty());
        assert!(!r.panchanga.nakshatra.is_empty());
        assert!(r.panchanga.pada >= 1 && r.panchanga.pada <= 4);
    }

    /// Default options for a dasha (Moon in D1, scheme's own seed) — what the UI
    /// starts from.
    fn opts_for(dasha: &str) -> DashaOpts {
        let s = scheme_by_name(dasha).unwrap();
        DashaOpts {
            starting_point: "Moon".into(),
            varga: "D1".into(),
            seed: s.seed.to_string(),
            backward: s.backward,
            annual_days: None,
            seed_birth: None,
            seed_shift: 0,
            antar_order: 0,
            antizodiacal: false,
        }
    }

    #[test]
    fn mudda_dasha_progresses_the_natal_seed() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let natal = get_dasha(delhi_1990(), "Vimshottari".into(), opts_for("Vimshottari")).unwrap();
        let tj = tajaka_chart(delhi_1990(), 2026, None, None).unwrap();
        let annual = BirthInput {
            year: tj.parts.year,
            month: tj.parts.month,
            day: tj.parts.day,
            hour: tj.parts.hour,
            minute: tj.parts.minute,
            second: tj.parts.second,
            ..delhi_1990()
        };
        let n = tj.years_completed;
        let mudda = get_dasha(
            annual,
            "Vimshottari".into(),
            DashaOpts {
                annual_days: Some(tj.year_length_days),
                seed_birth: Some(delhi_1990()),
                seed_shift: n,
                ..opts_for("Vimshottari")
            },
        )
        .unwrap();
        // The order of lords is the natal one rotated by the completed years…
        let lords = |v: &[DashaSpanDto]| v.iter().map(|d| d.lord.clone()).collect::<Vec<_>>();
        let mut expected = lords(&natal);
        expected.rotate_left(n.rem_euclid(9) as usize);
        assert_eq!(lords(&mudda), expected);
        // …the cycle starts at the annual moment and fills the Tajaka year.
        let span = mudda.last().unwrap().end_jd - mudda[0].start_jd;
        assert!((span - tj.year_length_days).abs() < 1e-6, "span {span}");
        assert!(mudda[0].start_jd <= tj.chart.jd_ut + 1e-9);
    }

    #[test]
    fn tajaka_monthly_charts() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let o = |motion: &str| {
            Some(TajakaOpts { motion: Some(motion.into()), solar_year: Some("sidereal".into()), muntha: None })
        };
        let annual = tajaka_chart(delhi_1990(), 2026, o("exact"), None).unwrap();
        let m3 = tajaka_chart(delhi_1990(), 2026, o("exact"), Some(3)).unwrap();
        // Exact: the Sun 90° on from its annual (natal) longitude.
        let d = angular_diff(m3.chart.planets["Sun"].position, annual.chart.planets["Sun"].position);
        assert!((d - 90.0).abs() < 1e-4, "sun moved {d}");
        assert!((25.0..35.0).contains(&m3.year_length_days), "month {}", m3.year_length_days);
        // Muntha (per varga): one sign further per month.
        let idx = |s: &str| Rashi::ALL.iter().position(|r| r.to_string() == s).unwrap();
        assert_eq!((idx(&m3.muntha) + 12 - idx(&annual.muntha)) % 12, 3);
        // Mean: a twelfth of a mean year per month.
        let a = tajaka_chart(delhi_1990(), 2026, o("mean"), None).unwrap();
        let m = tajaka_chart(delhi_1990(), 2026, o("mean"), Some(1)).unwrap();
        assert!((m.chart.jd_ut - a.chart.jd_ut - 365.256364 / 12.0).abs() < 1e-6);
    }

    /// A moment `days` after the Delhi birth, as a `TransitAt` in UTC.
    fn at_after_birth(days: f64) -> TransitAt {
        let jd = birthdata_from(&delhi_1990()).unwrap().julian_day_ut().unwrap() + days;
        let dt = jd_to_local(jd, Zone::FixedMinutes(0)).unwrap();
        use chrono::Timelike;
        TransitAt {
            year: dt.year(),
            month: dt.month(),
            day: dt.day(),
            hour: dt.hour(),
            minute: dt.minute(),
            second: dt.second(),
            timezone: "+00:00".into(),
            latitude: 28.6139,
            longitude: 77.209,
        }
    }

    #[test]
    fn solar_progression_moves_the_sun_a_sign_a_year() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let natal = cast_chart(delhi_1990()).unwrap();
        let opts = |v: &str| ProgressionOpts {
            kind: "solar".into(),
            varga: Some(v.into()),
            dasha: None,
            seed_body: None,
        };
        let p = progressed_chart(delhi_1990(), at_after_birth(10.0 * 365.2564), opts("D1")).unwrap();
        assert!((p.age_years - 10.0).abs() < 0.01, "age {}", p.age_years);
        assert!((p.arc - p.age_years * 30.0).abs() < 1e-9);
        let moved = (p.chart.planets["Sun"].position - natal.planets["Sun"].position).rem_euclid(360.0);
        assert!((moved - p.arc.rem_euclid(360.0)).abs() < 1e-4, "sun moved {moved}, arc {}", p.arc);
        assert_eq!(p.label, "Progressed (30 deg)");
        // D9: 3°20′ a year.
        let p9 = progressed_chart(delhi_1990(), at_after_birth(10.0 * 365.2564), opts("D9")).unwrap();
        assert!((p9.arc - p9.age_years * 30.0 / 9.0).abs() < 1e-9);
        assert_eq!(p9.label, "Progressed (3:20 deg)");
    }

    #[test]
    fn scd_and_bhrigu_progressions() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let natal = cast_chart(delhi_1990()).unwrap();
        let opts = |k: &str| ProgressionOpts { kind: k.into(), varga: None, dasha: None, seed_body: None };
        let at = at_after_birth(5.5 * 365.2564);
        // SCD: everything rotated 30° a year.
        let scd = progressed_chart(delhi_1990(), at_after_birth(5.5 * 365.2564), opts("scd")).unwrap();
        assert!((scd.arc - (scd.age_years * 30.0).rem_euclid(360.0)).abs() < 1e-9);
        let moved = (scd.chart.ascendant - natal.ascendant).rem_euclid(360.0);
        assert!((moved - scd.arc).abs() < 1e-6, "lagna moved {moved}");
        // Bhrigu: Saturn 12°/yr, Jupiter 360/83 °/yr; the lagna stays put.
        let b = progressed_chart(delhi_1990(), at, opts("bhrigu")).unwrap();
        let mv = |g: &str| (b.chart.planets[g].position - natal.planets[g].position).rem_euclid(360.0);
        assert!((mv("Saturn") - b.age_years * 12.0).abs() < 1e-6);
        assert!((mv("Jupiter") - b.age_years * 360.0 / 83.0).abs() < 1e-6);
        assert!((b.chart.ascendant - natal.ascendant).abs() < 1e-9);
        assert!((b.chart.planets["Rahu"].position - natal.planets["Rahu"].position).abs() < 1e-9);
    }

    #[test]
    fn nakshatra_progression_walks_the_dasha() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let natal = cast_chart(delhi_1990()).unwrap();
        let yogini = get_dasha(delhi_1990(), "Yogini".into(), opts_for("Yogini")).unwrap();
        let birth_jd = natal.jd_ut;
        // Just after the second mahadasha begins: the next nakshatra, near its start.
        let days = yogini[1].start_jd - birth_jd + 0.01;
        let p = progressed_chart(
            delhi_1990(),
            at_after_birth(days),
            ProgressionOpts {
                kind: "nakshatra".into(),
                varga: None,
                dasha: Some("Yogini".into()),
                seed_body: None,
            },
        )
        .unwrap();
        assert_eq!(p.label, "Progressed (Yogini)");
        // With no dasha chosen, the progression walks Vimshottari.
        let default = progressed_chart(
            delhi_1990(),
            at_after_birth(days),
            ProgressionOpts { kind: "nakshatra".into(), varga: None, dasha: None, seed_body: None },
        )
        .unwrap();
        assert_eq!(default.label, "Progressed (Vimshottari)");
        let span = 360.0 / 27.0;
        let natal_moon = natal.planets["Moon"].position;
        let prog_moon = p.chart.planets["Moon"].position;
        let start_next = ((natal_moon / span).floor() + 1.0) * span;
        assert!(
            prog_moon >= start_next - 1e-9 && prog_moon - start_next < 0.05,
            "moon {prog_moon} vs {start_next}"
        );
        // Every body moved by the same arc.
        for g in ["Sun", "Mars", "Saturn"] {
            let moved = (p.chart.planets[g].position - natal.planets[g].position).rem_euclid(360.0);
            assert!((moved - p.arc).abs() < 1e-6, "{g}: {moved} vs {}", p.arc);
        }
    }

    /// B. V. Raman's worked example ("Graha and Bhava Balas"): 16 Oct 1918,
    /// 14:22:16 IST, 13°N 77°35′E, Raman ayanamsa. JHora follows Raman's
    /// method, so the components it shares with the book should land close.
    #[test]
    fn shadbala_tracks_ramans_example() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let birth = BirthInput {
            year: 1918,
            month: 10,
            day: 16,
            hour: 14,
            minute: 22,
            second: 16,
            timezone: "+05:30".into(),
            latitude: 13.0,
            longitude: 77.0 + 35.0 / 60.0,
            ayanamsa: Some("Raman".into()),
            node: None,
            varga_methods: None,
            karaka_scheme: None,
            calc: None,
            calendar: None,
            sex: None,
        };
        let s = get_shadbala(birth).unwrap();
        let col = |f: fn(&ShadbalaRow) -> f64| s.planets.iter().map(f).collect::<Vec<_>>();
        let near = |name: &str, got: Vec<f64>, want: [f64; 7], tol: f64| {
            for (i, (g, w)) in got.iter().zip(want).enumerate() {
                assert!((g - w).abs() <= tol, "{name}[{i}]: got {g:.2}, book {w:.2}");
            }
        };
        // Book values (Raman), Sun..Saturn, for the parts JHora computes the
        // book's way. (Dig, nathonnatha and drik differ by design: JHora
        // reckons dig and nathonnatha from the lagna, and weights every aspect
        // on a planet by a quarter.)
        near("sthana", col(|p| p.sthana), [198.0, 126.5, 172.06, 279.5, 157.58, 178.2, 177.3], 0.2);
        near("paksha", col(|p| p.paksha), [16.54, 86.92, 16.54, 16.54, 43.46, 43.46, 16.54], 0.1);
        near("tribhaga", col(|p| p.tribhaga), [0.0, 0.0, 0.0, 0.0, 60.0, 0.0, 60.0], 0.0);
        near("abda", col(|p| p.abda), [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 15.0], 0.0);
        near("masa", col(|p| p.masa), [0.0, 0.0, 0.0, 30.0, 0.0, 0.0, 0.0], 0.0);
        near("vara", col(|p| p.vara), [0.0, 0.0, 0.0, 45.0, 0.0, 0.0, 0.0], 0.0);
        near("hora", col(|p| p.hora), [0.0, 60.0, 0.0, 0.0, 0.0, 0.0, 0.0], 0.0);
        near("naisargika", col(|p| p.naisargika), [60.0, 51.43, 17.14, 25.70, 34.28, 42.85, 8.57], 0.01);
        // Cheshta (Mars..Saturn) from Raman's own epoch tables: exact.
        let ch: Vec<f64> = col(|p| p.cheshta).into_iter().skip(2).collect();
        for (g, w) in ch.iter().zip([22.23, 2.3, 35.26, 5.95, 21.14]) {
            assert!((g - w).abs() <= 0.1, "cheshta: got {g:.2}, book {w:.2}");
        }
        // Ayana within a virupa or two (JHora's fixed 23° for the ayanamsa).
        let ay: Vec<f64> = col(|p| p.ayana);
        for (g, w) in ay.iter().skip(1).zip([43.44, 1.84, 41.25, 59.4, 23.75, 13.75]) {
            assert!((g - w).abs() <= 2.0, "ayana: got {g:.2}, book {w:.2}");
        }
        assert_eq!(s.houses.len(), 12);
        assert_eq!(s.vimsopaka.len(), 9);
        assert_eq!(s.vaiseshikamsa.len(), 9);
        // Rashmis: Uchcha and Cheshta between 2 and 14, Subha + Asubha = 8.
        for p in &s.planets {
            assert!((2.0..=14.0).contains(&p.uchcha_rashmi));
            assert!((p.subha_rashmi + p.asubha_rashmi - 8.0).abs() < 1e-9);
            assert!((p.ishta_parasara + p.kashta_parasara - 60.0).abs() < 1e-9);
        }
        assert!(s.vimsopaka.iter().all(|v| (5.0..=20.0).contains(&v.shodasavarga)));
    }

    #[test]
    fn kalachakra_dasa_spans_birth() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let natal = cast_chart(delhi_1990()).unwrap();
        let kc = get_rasi_dasha(delhi_1990(), "Kalachakra".into(), None, None, None, None).unwrap();
        // The first mahadasha straddles birth; each has nine antardasas that fill it.
        assert!(kc[0].start_jd <= natal.jd_ut && natal.jd_ut < kc[0].end_jd);
        for m in &kc {
            assert_eq!(m.antars.len(), 9);
            assert!((m.antars[8].end_jd - m.end_jd).abs() < 1e-6);
        }
        assert!(kc.last().unwrap().end_jd - natal.jd_ut >= 120.0 * 365.0);
    }

    #[test]
    fn sudarsana_chakra_dasa_moves_a_sign_a_year() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let natal = cast_chart(delhi_1990()).unwrap();
        let scd = get_rasi_dasha(delhi_1990(), "Sudarsana Chakra".into(), None, None, None, None).unwrap();
        let sign = |name: &str| natal.grahas.iter().find(|g| g.graha == name).unwrap().rashi.clone();
        let want0 = format!("{} / {} / {}", natal.lagna.rashi, sign("Moon"), sign("Sun"));
        assert_eq!(scd[0].lord, want0);
        // Thirteen years on, every reference has moved one sign (12-year cycle).
        assert_eq!(scd[13].lord, scd[1].lord);
        assert_ne!(scd[1].lord, scd[0].lord);
        assert!((scd[0].start_jd - natal.jd_ut).abs() < 1e-9);
        assert_eq!(scd[0].antars.len(), 12);
        assert_eq!(scd[0].antars[0].lord, scd[0].lord);
        assert_eq!(scd[0].antars[1].lord, scd[1].lord);
    }

    #[test]
    fn every_jhora_starting_point_resolves() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let birth = delhi_1990();
        let lon = |sp: &str| {
            let mut o = opts_for("Vimshottari");
            o.starting_point = sp.into();
            seed_context(&birth, &o).unwrap().1
        };
        for sp in [
            "Moon", "Utpanna", "Kshema", "Aadhaana", "Lagna", "Maandi", "Gulika", "Sookshma Trisphuta", "Sun",
            "Mars", "Mercury", "Jupiter", "Venus", "Saturn", "Rahu", "Ketu", "Bhrigu Bindu", "Indu Lagna",
            "Pranapada",
        ] {
            assert!((0.0..360.0).contains(&lon(sp)), "{sp}");
        }
        // The taras are whole stars on from the Moon.
        let star = 360.0 / 27.0;
        assert!(((lon("Kshema") - lon("Moon")).rem_euclid(360.0) - 3.0 * star).abs() < 1e-9);
        assert!(((lon("Utpanna") - lon("Moon")).rem_euclid(360.0) - 4.0 * star).abs() < 1e-9);
        assert!(((lon("Aadhaana") - lon("Moon")).rem_euclid(360.0) - 7.0 * star).abs() < 1e-9);
    }

    #[test]
    fn antardasa_order_option_reorders_sub_periods() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let birth = delhi_1990();
        let md = get_dasha(birth.clone(), "Vimshottari".into(), opts_for("Vimshottari")).unwrap();
        let m = &md[1];
        let subs = |antar_order| {
            let mut o = opts_for("Vimshottari");
            o.antar_order = antar_order;
            expand_dasha(birth.clone(), "Vimshottari".into(), o, m.span_start, m.span_end, m.lord.clone()).unwrap()
        };
        assert_eq!(subs(0)[0].lord, m.lord);
        assert_ne!(subs(2)[0].lord, m.lord);
        assert_eq!(subs(2)[0].lord, subs(0)[1].lord);
    }

    #[test]
    fn rasi_dashas_run_on_a_chosen_varga() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let birth = delhi_1990();
        let d1 = get_rasi_dasha(birth.clone(), "Narayana".into(), None, None, None, None).unwrap();
        let explicit =
            get_rasi_dasha(birth.clone(), "Narayana".into(), None, None, Some("D1".into()), None).unwrap();
        assert_eq!(
            d1.iter().map(|m| &m.lord).collect::<Vec<_>>(),
            explicit.iter().map(|m| &m.lord).collect::<Vec<_>>()
        );
        // On the D9 the dasha follows the navamsa: Narayana starts from the
        // stronger of the navamsa lagna and its 7th.
        let d9 = get_rasi_dasha(birth.clone(), "Narayana".into(), None, None, Some("D9".into()), None).unwrap();
        let p = rasi_placements(&birth, Varga::D9).unwrap();
        let bd = birthdata_from(&birth).unwrap();
        let chart = engine_cast(&bd, settings_for(&birth)).unwrap();
        let l9 = varga_position(chart.lagna.longitude, Varga::D9, varga_method(&birth, Varga::D9)).rashi.index();
        assert_eq!(d9[0].lord, Rashi::ALL[p.stronger_of_axis(l9)].to_string());
        // Every sign-based dasha that takes a chart runs on one.
        for sys in RASI_DASHAS.iter().take(24) {
            get_rasi_dasha(birth.clone(), (*sys).into(), None, None, Some("D10".into()), None)
                .unwrap_or_else(|e| panic!("{sys}: {e}"));
        }
        // The ones tied to their own chart ignore the choice.
        let own = |v: Option<&str>| {
            get_rasi_dasha(birth.clone(), "Paryaya (D-6)".into(), None, None, v.map(String::from), None).unwrap()
        };
        assert_eq!(own(None)[0].lord, own(Some("D9"))[0].lord);
        assert!(!rasi_dasha_strengths(birth.clone(), "Kalachakra".into(), None).unwrap().any_chart);
    }

    #[test]
    fn bhava_chalit_follows_the_options() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let mut birth = delhi_1990();
        let sign_of = |rows: &[BhavaBodyDto], b: &str| rows.iter().find(|r| r.body == b).unwrap().sign;
        // Defaults (equal houses, lagna mid-house): the lagna is house 1 and
        // every body is within one sign of its own.
        let rows = get_bhava_chalit(birth.clone(), "D1".into()).unwrap();
        assert_eq!(rows.len(), 13); // the lagna, nine grahas, Uranus, Neptune, Pluto
        assert_eq!(rows[0].house, 1);
        let bd = birthdata_from(&birth).unwrap();
        let chart = engine_cast(&bd, settings_for(&birth)).unwrap();
        for p in &chart.grahas {
            let d = (sign_of(&rows, &p.graha.to_string()) + 12 - p.rashi.index()) % 12;
            assert!(d == 0 || d == 1 || d == 11);
        }
        // Each rasi a house: every body stays in its sign.
        let set = |b: &mut BirthInput, k: &str, v: u8| {
            b.calc.get_or_insert_with(Default::default).insert(k.into(), v);
        };
        set(&mut birth, "HouseTypeWanted", 0);
        let rasi = get_bhava_chalit(birth.clone(), "D1".into()).unwrap();
        for p in &chart.grahas {
            assert_eq!(sign_of(&rasi, &p.graha.to_string()), p.rashi.index());
        }
        // Placidus and the other Swiss systems compute.
        for t in 3..=10 {
            set(&mut birth, "HouseTypeWanted", t);
            assert_eq!(get_bhava_chalit(birth.clone(), "D1".into()).unwrap().len(), 13);
        }
        // From the Moon the Moon is house 1; a divisional chart works too.
        set(&mut birth, "BhavaChartRef", 2);
        let moon = get_bhava_chalit(birth.clone(), "D9".into()).unwrap();
        assert_eq!(moon.iter().find(|r| r.body == "Moon").unwrap().house, 1);
    }

    #[test]
    fn charts_carry_the_outer_planets() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let birth = delhi_1990();
        let bd = birthdata_from(&birth).unwrap();
        let chart = engine_cast(&bd, settings_for(&birth)).unwrap();
        let resp = build_chart_response(&chart, &birth).unwrap();
        for v in &resp.vargas {
            assert_eq!(
                v.outer.iter().map(|o| o.name.as_str()).collect::<Vec<_>>(),
                ["Uranus", "Neptune", "Pluto"]
            );
        }
        // D1 rows are the planets' own longitudes.
        let d1 = &resp.vargas[0].outer;
        let raw = jyotish_ephemeris::outer_planets(chart.jd_ut, chart.settings).unwrap();
        for (r, o) in d1.iter().zip(&raw) {
            assert!((r.position - o.longitude).abs() < 1e-9);
        }
        assert_eq!(mixed_chart(birth, "D9".into(), "D10".into()).unwrap().outer.len(), 3);
    }

    #[test]
    fn refraction_moves_apparent_positions_only() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let lon = |calc: &[(&str, u8)]| {
            let mut b = delhi_1990();
            b.calc = Some(calc.iter().map(|(k, v)| (k.to_string(), *v)).collect());
            let bd = birthdata_from(&b).unwrap();
            engine_cast(&bd, settings_for(&b)).unwrap().grahas.iter().map(|p| p.longitude).collect::<Vec<_>>()
        };
        let true_pos = lon(&[("ApparentRefraction", 1)]);
        assert_eq!(true_pos, lon(&[]), "refraction ignores true positions");
        let apparent = lon(&[("TruePositions", 0)]);
        let refracted = lon(&[("TruePositions", 0), ("ApparentRefraction", 1)]);
        // Refraction is at most ~35′ (on the horizon) and moves something.
        assert!(apparent.iter().zip(&refracted).any(|(a, r)| (a - r).abs() > 1e-6));
        for (a, r) in apparent.iter().zip(&refracted) {
            let d = (a - r + 540.0).rem_euclid(360.0) - 180.0;
            assert!(d.abs() < 1.0, "{a} vs {r}");
        }
    }

    #[test]
    fn compare_and_conditionals_use_the_configured_chalit() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let mut birth = delhi_1990();
        birth.calc.get_or_insert_with(Default::default).insert("HouseTypeWanted".into(), 0);
        let bd = birthdata_from(&birth).unwrap();
        let chart = engine_cast(&bd, settings_for(&birth)).unwrap();
        // Each rasi a house: the chalit houses are the whole-sign houses.
        let d1 = &chart_placements_for(&chart, &birth)[0];
        for (g, b) in d1.bodies.iter().enumerate() {
            assert_eq!(d1.chalit[g], (b.sign.index() + 12 - d1.lagna.sign.index()) % 12);
        }
        // The conditional panel reckons chalit the same way: under "chalit
        // only" every house-based verdict matches "sign only".
        let by = |rule: &str| {
            assess_conditional_dashas(birth.clone(), "D1".into(), Some(rule.into()))
                .unwrap()
                .checks
                .iter()
                .map(|c| (c.dasha.clone(), c.applies))
                .collect::<Vec<_>>()
        };
        assert_eq!(by("chalit"), by("sign"));
    }

    #[test]
    fn other_dashas_take_options_and_vargas() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let birth = delhi_1990();
        let run = |sys: &str, varga: Option<&str>, g: Option<GrahaOptionsDto>| {
            get_rasi_dasha(birth.clone(), sys.into(), None, None, varga.map(String::from), g)
                .unwrap_or_else(|e| panic!("{sys}: {e}"))
        };
        // The sign-based graha dashas run on any chart; the time-based ignore it.
        for sys in ["Naisargika", "Moola", "Tara", "AK Kendradi Graha", "Karaka", "Chakra"] {
            run(sys, Some("D9"), None);
        }
        let kaala = |v| run("Kaala", v, None).iter().map(|m| m.start_jd).collect::<Vec<_>>();
        assert_eq!(kaala(None), kaala(Some("D9")));
        // Tara without a dasa sesham starts at birth.
        let jd = birthdata_from(&birth).unwrap().julian_day_ut().unwrap();
        let none =
            run("Tara", None, Some(GrahaOptionsDto { tara_sesham: Some("none".into()), ..Default::default() }));
        assert!((none[0].start_jd - jd).abs() < 1e-6);
        // Parasara's Tara follows the Vimsottari cycle.
        let par = run(
            "Tara",
            None,
            Some(GrahaOptionsDto { tara_definition: Some("parasara".into()), ..Default::default() }),
        );
        let cycle = ["Ketu", "Venus", "Sun", "Moon", "Mars", "Rahu", "Jupiter", "Saturn", "Mercury"];
        let at = cycle.iter().position(|c| *c == par[0].lord).unwrap();
        for (k, m) in par.iter().take(9).enumerate() {
            assert_eq!(m.lord, cycle[(at + k) % 9]);
        }
        // Chara seeded from the Moon starts from the Moon's sign.
        let moon_seed = get_rasi_dasha(
            birth.clone(),
            "Chara".into(),
            None,
            Some(RasiOverridesDto { chara_seed: Some("Moon".into()), ..Default::default() }),
            None,
            None,
        )
        .unwrap();
        let p = rasi_placements(&birth, Varga::D1).unwrap();
        assert_eq!(moon_seed[0].lord, Rashi::ALL[p.signs[Graha::Moon.index()]].to_string());
    }

    #[test]
    fn rasi_dasha_overrides_take_effect() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let birth = delhi_1990();
        let base = get_rasi_dasha(birth.clone(), "Chara".into(), None, None, None, None).unwrap();
        let computed = rasi_dasha_strengths(birth.clone(), "Chara".into(), None).unwrap();
        assert!(computed.startable);
        assert_eq!(computed.stronger.len(), 6);
        // Starting from another sign moves the first mahadasha there.
        let first = |m: &[RasiMahaDto]| m[0].lord.clone();
        let start = (Rashi::ALL.iter().position(|r| r.to_string() == first(&base)).unwrap() + 1) % 12;
        let moved = get_rasi_dasha(
            birth.clone(),
            "Chara".into(),
            None,
            Some(RasiOverridesDto { start: Some(start), ..Default::default() }),
            None,
            None,
        )
        .unwrap();
        assert_eq!(first(&moved), Rashi::ALL[start].to_string());
        // Flipping a pair's stronger sign changes Chara's antardasa seeds.
        let flipped: Vec<Option<usize>> =
            computed.stronger.iter().enumerate().map(|(i, &s)| Some(if s == i { i + 6 } else { i })).collect();
        let swapped = get_rasi_dasha(
            birth.clone(),
            "Chara".into(),
            None,
            Some(RasiOverridesDto { stronger: flipped, ..Default::default() }),
            None,
            None,
        )
        .unwrap();
        assert_ne!(base[0].antars[0].lord, swapped[0].antars[0].lord);
        // The other co-lord of Aquarius changes Aquarius's years when it moves.
        let other = if computed.aquarius_lord == "Saturn" { "Rahu" } else { "Saturn" };
        let aq = |m: &[RasiMahaDto]| m.iter().find(|x| x.lord == "Aquarius").map(|x| x.end_jd - x.start_jd);
        let ruled = get_rasi_dasha(
            birth.clone(),
            "Chara".into(),
            None,
            Some(RasiOverridesDto { aquarius_lord: Some(other.into()), ..Default::default() }),
            None,
            None,
        )
        .unwrap();
        let p = rasi_placements(&birth, Varga::D1).unwrap();
        if p.signs[6] != p.signs[7] {
            assert_ne!(aq(&base), aq(&ruled));
        }
        // Nothing leaks into the next computation.
        assert_eq!(get_rasi_dasha(birth, "Chara".into(), None, None, None, None).unwrap()[0].lord, base[0].lord);
    }

    #[test]
    fn yogas_are_found_and_described() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let ys = get_yogas(delhi_1990(), None).unwrap();
        assert!(!ys.is_empty());
        for y in &ys {
            assert!(!y.name.is_empty() && !y.definition.is_empty() && !y.result.is_empty(), "{y:?}");
            assert!(y.source == "JHora" || y.source.starts_with("Raman "), "{y:?}");
        }
        // Every chart has exactly one sankhya (sign-count) Nabhasa yoga.
        let sankhya = ["Gola", "Yuga", "Soola", "Kedaara", "Paasa", "Daama/Daamini", "Veena"];
        let jhora = |y: &&YogaRow| y.source == "JHora";
        assert_eq!(ys.iter().filter(jhora).filter(|y| sankhya.contains(&y.name.as_str())).count(), 1);
        // Raman's catalogue is read too.
        assert!(ys.iter().any(|y| y.source.starts_with("Raman ")));
        // "D1" is the rasi chart.
        let d1: Vec<_> = get_yogas(delhi_1990(), Some("D1".into())).unwrap().into_iter().map(|y| y.name).collect();
        assert_eq!(d1, ys.iter().map(|y| y.name.clone()).collect::<Vec<_>>());
    }

    #[test]
    fn yogas_read_a_divisional_chart_and_the_recorded_sex() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let names = |b: BirthInput, v: Option<&str>| -> Vec<String> {
            get_yogas(b, v.map(String::from)).unwrap().into_iter().map(|y| y.name).collect()
        };
        let rasi = names(delhi_1990(), None);
        let d10 = names(delhi_1990(), Some("D10"));
        assert_ne!(rasi, d10, "the dasamsa has its own yogas");
        assert!(get_yogas(delhi_1990(), Some("D99".into())).is_err());
        // Sex-specific readings are labelled only while the sex is unrecorded.
        let labelled = |ns: &[String]| ns.iter().any(|n| n.contains("(for a "));
        for v in [None, Some("D2"), Some("D3"), Some("D7"), Some("D9"), Some("D10"), Some("D12")] {
            let female = names(BirthInput { sex: Some("Female".into()), ..delhi_1990() }, v);
            assert!(!labelled(&female), "{v:?}");
        }
    }

    #[test]
    fn chakras_place_every_planet() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let c = get_chakras(delhi_1990()).unwrap();
        assert_eq!(c.sbc.len(), 81);
        assert_eq!(c.kota.len(), 28);
        assert_eq!(c.sbc_natal.len(), 9);
        assert_eq!(c.kota_transit.len(), 9);
        // The Moon sits in the janma nakshatra, the Kota's first (exterior) cell.
        let moon = c.kota_natal.iter().find(|b| b.graha == "Moon").unwrap();
        let first = &c.kota[0];
        assert_eq!((moon.row, moon.col), (first.row, first.col));
        assert_eq!(first.label, c.janma_nakshatra);
        // Six figure chakras; every body lands in a slot that exists.
        assert_eq!(c.figures.len(), 6);
        for f in &c.figures {
            assert!(f.natal.iter().chain(&f.transit).all(|b| b.slot < f.slots.len()), "{}", f.id);
        }
        // The 28-star figures start from the Sun's star: the Sun is in slot 0.
        let shoola = c.figures.iter().find(|f| f.id == "shoola").unwrap();
        assert_eq!(shoola.natal.iter().find(|b| b.graha == "Sun").unwrap().slot, 0);
    }

    #[test]
    fn graha_details_rows() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let rows = graha_details(delhi_1990()).unwrap();
        assert_eq!(rows.len(), 10);
        assert_eq!(rows[0].body, "Lagna");
        assert!(rows[0].speed.is_none());
        // The Moon is its own Janma tara.
        assert_eq!(rows.iter().find(|r| r.body == "Moon").unwrap().tara, "Janma");
        // Nodes are always retrograde in the mean model.
        assert!(rows.iter().find(|r| r.body == "Rahu").unwrap().retrograde);
    }

    #[test]
    fn pushkara_table_agrees_with_the_details_card() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let table = pushkara_table(delhi_1990(), None).unwrap();
        assert_eq!(table.len(), 12);
        assert_eq!(table[0].sign, "Aries");
        assert_eq!(table[0].bhaga_degree, 21.0);
        assert!(table.iter().all(|s| s.amsas.len() == 2));
        assert_eq!(table[1].amsas[1].navamsa_sign, "Taurus");
        assert!(table[1].amsas[1].vargottama);
        // Every body the details card flags sits in exactly one spot here.
        let rows = graha_details(delhi_1990()).unwrap();
        for r in &rows {
            let in_amsa =
                table.iter().flat_map(|s| &s.amsas).flat_map(|a| &a.occupants).filter(|o| o.body == r.body);
            assert_eq!(in_amsa.count(), usize::from(r.in_pushkaramsa), "{}", r.body);
            let in_bhaga = table.iter().flat_map(|s| &s.bhaga_occupants).filter(|o| o.body == r.body);
            assert_eq!(in_bhaga.count(), usize::from(r.in_pushkara_bhaga), "{}", r.body);
        }
    }

    #[test]
    fn pushkara_table_reads_a_divisional_chart() {
        use jyotish_core::details;
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let birth = delhi_1990();
        let chart = engine_cast(&birthdata_from(&birth).unwrap(), settings_for(&birth)).unwrap();
        let d9 = pushkara_table(birth.clone(), Some("D9".into())).unwrap();
        let v = Varga::D9;
        let method = varga_method(&birth, v);
        let mut bodies = vec![("Lagna".to_string(), chart.lagna.longitude)];
        bodies.extend(chart.grahas.iter().map(|g| (g.graha.to_string(), g.longitude)));
        for (body, lon) in bodies {
            let vl = varga_position_with(lon, v, method, varga_options(&birth)).longitude();
            let in_amsas = d9.iter().flat_map(|s| &s.amsas).flat_map(|a| &a.occupants).filter(|o| o.body == body);
            assert_eq!(in_amsas.count(), usize::from(details::pushkaramsa(vl)), "{body}");
            let in_bhaga = d9.iter().flat_map(|s| &s.bhaga_occupants).filter(|o| o.body == body);
            assert_eq!(in_bhaga.count(), usize::from(details::pushkara_bhaga(vl).1), "{body}");
        }
        assert!(pushkara_table(birth, Some("D999".into())).is_err());
    }

    #[test]
    fn patyayini_fills_the_year() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let p = get_patyayini(delhi_1990(), Some(365.0)).unwrap();
        assert_eq!(p.len(), 8);
        let natal = cast_chart(delhi_1990()).unwrap();
        assert!((p[0].start_jd - natal.jd_ut).abs() < 1e-6);
        assert!((p[7].end_jd - p[0].start_jd - 365.0).abs() < 1e-6);
        assert!(p.iter().any(|m| m.lord == "Lagna"));
        for m in &p {
            assert_eq!(m.antars.len(), 8);
            assert_eq!(m.antars[0].lord, m.lord);
            assert!((m.antars[7].end_jd - m.end_jd).abs() < 1e-6);
        }
    }

    #[test]
    fn expand_dasha_rejects_a_lord_outside_the_scheme() {
        // A row still showing the previous dasha's period (Ketu) when the card
        // has switched to Ashtottari, which has no Ketu: an error, not a panic
        // (a panic in a command aborts the whole app).
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let r = cast_chart(delhi_1990()).unwrap();
        let md = &r.dashas[0];
        let a = "Ashtottari".to_string();
        let got = expand_dasha(delhi_1990(), a.clone(), opts_for(&a), md.span_start, md.span_end, "Ketu".into());
        assert!(got.is_err());
    }

    #[test]
    fn expand_dasha_drills_down() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let r = cast_chart(delhi_1990()).unwrap();
        let md = &r.dashas[0];
        // One level down: nine antardashas that tile the mahadasha exactly and
        // begin with the mahadasha lord.
        let v = "Vimshottari".to_string();
        let ad = expand_dasha(delhi_1990(), v.clone(), opts_for(&v), md.span_start, md.span_end, md.lord.clone())
            .unwrap();
        assert_eq!(ad.len(), 9);
        assert_eq!(ad[0].lord, md.lord);
        assert!((ad[0].start_jd - md.start_jd).abs() < 1e-3);
        assert!((ad[8].end_jd - md.end_jd).abs() < 1e-3);
        // Two levels down: pratyantardashas of the first antardasha.
        let pd = expand_dasha(
            delhi_1990(),
            v.clone(),
            opts_for(&v),
            ad[0].span_start,
            ad[0].span_end,
            ad[0].lord.clone(),
        )
        .unwrap();
        assert_eq!(pd.len(), 9);
        assert!((pd[8].end_jd - ad[0].end_jd).abs() < 1e-3);
    }

    #[test]
    fn conditional_dasha_available_and_computes() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let dashas = list_dashas();
        assert_eq!(dashas[0].name, "Vimshottari");
        assert!(dashas.iter().any(|d| d.name == "Shodasottari"));
        assert!(dashas.iter().all(|d| !d.condition.is_empty()));
        // A conditional dasha computes its cycle, repeating to fill ~120 years
        // (Shodasottari's 8-lord, 116-year cycle → at least 8 mahadashas).
        let md = get_dasha(delhi_1990(), "Shodasottari".into(), opts_for("Shodasottari")).unwrap();
        assert!(md.len() >= 8);
    }

    #[test]
    fn conditional_assessment_covers_nine_dashas_in_any_varga() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        for varga in ["D1", "D24"] {
            let a = assess_conditional_dashas(delhi_1990(), varga.into(), None).unwrap();
            assert_eq!(a.checks.len(), 9);
            assert_eq!(a.seeds.len(), 3);
            // The recommendation is Vimshottari or an applicable, strong dasha.
            if a.recommended != "Vimshottari" {
                let k = a.checks.iter().find(|k| k.dasha == a.recommended).unwrap();
                assert!(k.applies && k.strength >= a.threshold);
            }
            assert!(["Moon", "Lagna", "Sun"].contains(&a.recommended_seed.as_str()));
            // Every recommended name is a dasha the UI can select.
            assert!(list_dashas().iter().any(|d| d.name == a.recommended));
        }
        assert!(assess_conditional_dashas(delhi_1990(), "D99".into(), None).is_err());
    }

    #[test]
    fn dasha_from_divisional_chart_differs() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        // Seeding Vimshottari from the Moon in D9 generally gives a different
        // starting mahadasha than from the Moon in D1.
        let mut d9 = opts_for("Vimshottari");
        d9.varga = "D9".into();
        let d1 = get_dasha(delhi_1990(), "Vimshottari".into(), opts_for("Vimshottari")).unwrap();
        let d9 = get_dasha(delhi_1990(), "Vimshottari".into(), d9).unwrap();
        assert_eq!(d1.len(), 9);
        assert_eq!(d9.len(), 9);
        // The Moon's navamsa sits at a different nakshatra fraction, so the
        // timeline starts at a different moment.
        assert!((d1[0].start_jd - d9[0].start_jd).abs() > 1.0);
    }

    #[test]
    fn dasha_uses_selected_varga_method() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let d3_opts = || {
            let mut o = opts_for("Vimshottari");
            o.varga = "D3".into();
            o
        };
        // Same D3-seeded dasha, but a non-default D3 method (Jagannatha) places
        // the Moon in a different drekkana → a different timeline.
        let default = get_dasha(delhi_1990(), "Vimshottari".into(), d3_opts()).unwrap();
        let mut birth = delhi_1990();
        birth.varga_methods = Some(std::collections::BTreeMap::from([("D3".to_string(), 2u8)]));
        let cyclic = get_dasha(birth, "Vimshottari".into(), d3_opts()).unwrap();
        assert!(
            default[0].lord != cyclic[0].lord || (default[0].start_jd - cyclic[0].start_jd).abs() > 1.0,
            "D3 method change should shift the dasha"
        );
    }

    #[test]
    fn tithi_pravesha_recurs_natal_tithi() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let tp = tithi_pravesha(delhi_1990(), 2026).unwrap();
        // The annual chart falls in the requested year (birthday is in March).
        assert!(tp.moment.starts_with("2026"), "moment {}", tp.moment);
        // Its Moon−Sun elongation equals the natal one (the defining property).
        let natal = cast_chart(delhi_1990()).unwrap();
        let phi_n = (natal.planets["Moon"].position - natal.planets["Sun"].position).rem_euclid(360.0);
        let phi_t = (tp.chart.planets["Moon"].position - tp.chart.planets["Sun"].position).rem_euclid(360.0);
        assert!(angular_diff(phi_t, phi_n).abs() < 0.02, "elong natal {phi_n} tp {phi_t}");
        assert_eq!(tp.natal_tithi, tithi_name(phi_n));
    }

    #[test]
    fn tajaka_chart_returns_the_sun_per_option() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let natal = cast_chart(delhi_1990()).unwrap();
        let opts = |motion: &str, solar_year: &str| {
            Some(TajakaOpts { motion: Some(motion.into()), solar_year: Some(solar_year.into()), muntha: None })
        };
        let n = 2026 - 1990;
        // Exact sidereal: the annual Sun sits on the natal sidereal Sun.
        let sid = tajaka_chart(delhi_1990(), 2026, opts("exact", "sidereal"), None).unwrap();
        assert!(sid.moment.starts_with("2026"), "moment {}", sid.moment);
        let d = angular_diff(sid.chart.planets["Sun"].position, natal.planets["Sun"].position);
        assert!(d.abs() < 1e-4, "sidereal sun diff {d}");
        // Exact tropical: the sidereal Sun falls short by the precession since
        // birth (~50″/yr), so its sidereal longitude is lower by about that.
        let trop = tajaka_chart(delhi_1990(), 2026, opts("exact", "tropical"), None).unwrap();
        let d = angular_diff(trop.chart.planets["Sun"].position, natal.planets["Sun"].position);
        let precession = n as f64 * 50.29 / 3600.0;
        assert!((d + precession).abs() < 0.02, "tropical sun diff {d}, expected -{precession}");
        // Mean: birth plus whole mean years exactly.
        let mean = tajaka_chart(delhi_1990(), 2026, opts("mean", "tropical"), None).unwrap();
        assert!((mean.chart.jd_ut - natal.jd_ut - n as f64 * 365.24219).abs() < 1e-6);
        assert!((mean.year_length_days - 365.24219).abs() < 1e-6);
        // Muntha: the natal lagna advanced one sign per completed year.
        let natal_lagna = Rashi::from_longitude(natal.ascendant);
        assert_eq!(trop.muntha, jyotish_core::tajaka::muntha(natal_lagna, n).to_string());
        let d1 = &trop.chart.vargas[0];
        assert_eq!(d1.special_points[0].name, "Muntha");
        assert_eq!(d1.special_points[0].rashi, trop.muntha);
        // Strengths for the seven planets, within their ranges; the year lord is
        // one of the office-bearers.
        assert_eq!(trop.strengths.len(), 7);
        for st in &trop.strengths {
            assert!((0.0..=20.0).contains(&st.pancha_vargeeya), "{st:?}");
            assert!(st.harsha <= 20 && st.harsha % 5 == 0, "{st:?}");
            assert!((1..=12).contains(&st.house));
        }
        let ob = &trop.office_bearers;
        assert!([
            &ob.muntha_lord,
            &ob.janma_lagna_lord,
            &ob.varsha_lagna_lord,
            &ob.tri_rasi_lord,
            &ob.dina_ratri_lord
        ]
        .contains(&&trop.year_lord));
    }

    #[test]
    fn lagna_transit_finds_window() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let t = lagna_transit(delhi_1990(), "D1".into(), None).unwrap();
        assert!(t.minutes_before > 0.0 && t.minutes_after > 0.0);
        assert!(t.minutes_before < 720.0 && t.minutes_after < 720.0);
        // Current sign matches the cast chart's lagna.
        let r = cast_chart(delhi_1990()).unwrap();
        assert_eq!(t.current_sign, r.lagna.rashi);
        // The navamsa lagna sign lasts far less than the rasi lagna sign.
        let d9 = lagna_transit(delhi_1990(), "D9".into(), None).unwrap();
        assert!(d9.minutes_before + d9.minutes_after < t.minutes_before + t.minutes_after);
        // A sub-divisional lagna (D10 of D9) also resolves and flips fast.
        let mixed = lagna_transit(delhi_1990(), "D10".into(), Some("D9".into())).unwrap();
        assert_eq!(mixed.varga, "D10 of D9");
        assert!(mixed.minutes_before > 0.0 && mixed.minutes_after > 0.0);
    }

    #[test]
    fn mixed_chart_chains_vargas() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let m = mixed_chart(delhi_1990(), "D9".into(), "D10".into()).unwrap();
        assert_eq!(m.grahas.len(), 9);
        assert!(m.code.contains("D10") && m.code.contains("D9"), "code {}", m.code);
        // "D10 of D1" is just the plain D10 (base D1 is the identity).
        let mixed_d1 = mixed_chart(delhi_1990(), "D1".into(), "D10".into()).unwrap();
        let plain = cast_chart(delhi_1990()).unwrap();
        let d10 = plain.vargas.iter().find(|v| v.code == "D10").unwrap();
        let sm = mixed_d1.grahas.iter().find(|g| g.graha == "Sun").unwrap();
        let sd = d10.grahas.iter().find(|g| g.graha == "Sun").unwrap();
        assert_eq!(sm.rashi, sd.rashi);
        assert!((sm.degree_in_sign - sd.degree_in_sign).abs() < 1e-9);
    }

    #[test]
    fn unknown_timezone_is_rejected() {
        let mut bad = delhi_1990();
        bad.timezone = "Nowhere/Void".into();
        assert!(cast_chart(bad).unwrap_err().contains("Unknown time zone"));
    }

    #[test]
    fn search_cities_returns_usable_place() {
        let hits = search_cities("mumbai".into(), Some(5));
        assert!(!hits.is_empty());
        let m = &hits[0];
        assert_eq!(m.timezone, "Asia/Kolkata");
        assert!(m.label.contains("Mumbai"));
        // The returned time zone must be castable by the engine path.
        assert!(matches!(parse_zone(&m.timezone), Ok(Zone::Iana(_))));
    }

    #[test]
    fn transit_chart_relates_transits_to_natal() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let natal = BirthInput {
            year: 1990,
            month: 3,
            day: 15,
            hour: 14,
            minute: 30,
            second: 0,
            timezone: "Asia/Kolkata".into(),
            latitude: 13.0827,
            longitude: 80.2707,
            ayanamsa: None,
            node: None,
            varga_methods: None,
            karaka_scheme: None,
            calc: None,
            calendar: None,
            sex: None,
        };
        let at = TransitAt {
            year: 2026,
            month: 7,
            day: 20,
            hour: 12,
            minute: 0,
            second: 0,
            timezone: "Asia/Kolkata".into(),
            latitude: 13.0827,
            longitude: 80.2707,
        };
        let r = transit_chart(natal, at).unwrap();
        assert_eq!(r.rows.len(), 9);
        assert!(!r.transit_lagna_rashi.is_empty());
        assert!((0.0..30.0).contains(&r.transit_lagna_degree));
        for row in &r.rows {
            assert!((1..=12).contains(&row.house_from_moon));
            assert!((1..=12).contains(&row.house_from_lagna));
            assert!(row.sav <= 56); // no sign exceeds its max bindu load
                                    // A benefic result can only be obstructed when the house is favorable.
            assert!(!row.obstructed || row.favorable);
        }
        // The Moon's house from the natal Moon is self-consistent: whatever sign
        // the transit Moon occupies, counting must land back in 1..=12.
        let moon = r.rows.iter().find(|r| r.graha == "Moon").unwrap();
        assert!(moon.bav.is_some()); // Moon has a BAV row; nodes don't
        let rahu = r.rows.iter().find(|r| r.graha == "Rahu").unwrap();
        assert!(rahu.bav.is_none());
        assert!(!rahu.obstructed); // nodes never carry vedha
    }

    #[test]
    fn dst_warning_flags_only_pre_standardization_dst() {
        let check = |tz: &str, y, m, d| check_dst_warning(tz.into(), y, m, d, 12, 0, 0, None);
        // 1953 Nebraska (the Lehman case): IANA applies CDT before the Uniform
        // Time Act — warn, offering the flat standard offset.
        let w = check("America/Chicago", 1953, 9, 9).unwrap();
        assert_eq!(w.iana_offset, "-05:00");
        assert_eq!(w.standard_offset, "-06:00");
        // 1946 NYC (the Trump case): IANA is likely right (the city did keep
        // DST), but observance was still local — flag it, user decides.
        let w = check("America/New_York", 1946, 6, 14).unwrap();
        assert_eq!(w.standard_offset, "-05:00");
        // Post-1966 US DST is uniform and reliable: no warning.
        assert!(check("America/Chicago", 1968, 7, 1).is_none());
        // Winter date pre-1966: standard time anyway, nothing suspect.
        assert!(check("America/Chicago", 1953, 1, 9).is_none());
        // India War Time (1942–45): always suspect vs JHora's flat +5:30.
        let w = check("Asia/Kolkata", 1945, 8, 3).unwrap();
        assert_eq!(w.iana_offset, "+06:30");
        assert_eq!(w.standard_offset, "+05:30");
        // European summer time was national law — deliberately never warned.
        assert!(check("Europe/Berlin", 1943, 7, 1).is_none());
        // Fixed offsets and unknown zones can't warn.
        assert!(check("-06:00", 1953, 9, 9).is_none());
        // Garbage partial input (live typing) is silent, not an error.
        assert!(check("America/Chicago", 1953, 13, 40).is_none());
    }

    #[test]
    fn parse_zone_accepts_iana_and_fixed_offsets() {
        assert!(matches!(parse_zone("America/Chicago"), Ok(Zone::Iana(_))));
        // Fixed offsets, for historical charts that IANA DST rules misdate.
        assert_eq!(parse_zone("-06:00"), Ok(Zone::FixedMinutes(-360)));
        assert_eq!(parse_zone("UTC-6"), Ok(Zone::FixedMinutes(-360)));
        assert_eq!(parse_zone("-6"), Ok(Zone::FixedMinutes(-360)));
        assert_eq!(parse_zone("+5:30"), Ok(Zone::FixedMinutes(330)));
        assert_eq!(parse_zone("UTC+0"), Ok(Zone::FixedMinutes(0)));
        assert!(parse_zone("Not/AZone").is_err());
        assert!(parse_zone("-15:00").is_err());
    }

    #[test]
    fn ephemeris_search_returns_matching_intervals() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let start_jd = julian_day_ut(2024, 1, 1, 0, 0, 0.0);
        let target = graha_position(start_jd, Graha::Moon, Settings::default()).unwrap().rashi.to_string();
        let results = search_ephemeris_inner(EphemerisSearchInput {
            body: "Moon".into(),
            kind: "sign".into(),
            target: target.clone(),
            start_date: "2024-01-01".into(),
            end_date: "2024-01-07".into(),
            ayanamsa: "Lahiri".into(),
            node: "Mean".into(),
            calc: None,
            latitude: None,
            longitude: None,
        })
        .unwrap();

        assert!(!results.is_empty());
        assert!((results[0].start_jd - start_jd).abs() < 1e-9);
        for interval in results {
            assert!(interval.start_jd < interval.end_jd);
            let p = graha_position((interval.start_jd + interval.end_jd) / 2.0, Graha::Moon, Settings::default())
                .unwrap();
            assert_eq!(p.rashi.to_string(), target);
        }
    }

    #[test]
    fn persistence_json_roundtrip_and_missing_defaults() {
        let dir = std::env::temp_dir().join(format!("jyotish-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("charts.json");
        let _ = std::fs::remove_file(&path);

        // Missing file yields the default (empty list / default settings).
        let empty: Vec<SavedChart> = read_json(&path).unwrap();
        assert!(empty.is_empty());
        let settings: AppSettings = read_json(&dir.join("nope.json")).unwrap();
        assert!(settings.style.is_none() && settings.ayanamsa.is_none());

        // Round-trip a chart list through disk.
        let charts = vec![SavedChart {
            id: "abc".into(),
            name: "Test".into(),
            place: "New Delhi".into(),
            date: "1990-03-15".into(),
            time: "14:30:00".into(),
            timezone: "Asia/Kolkata".into(),
            latitude: 28.6139,
            longitude: 77.209,
            category: Some("Engineers".into()),
            rodden_rating: Some("AA".into()),
            calendar: None,
            sex: None,
        }];
        write_json(&path, &charts).unwrap();
        let back: Vec<SavedChart> = read_json(&path).unwrap();
        assert_eq!(back.len(), 1);
        assert_eq!(back[0].name, "Test");
        assert_eq!(back[0].timezone, "Asia/Kolkata");
        assert_eq!(back[0].category.as_deref(), Some("Engineers"));
        assert_eq!(back[0].rodden_rating.as_deref(), Some("AA"));
        let _ = std::fs::remove_file(&path);
    }
}

/// Checkable menu items grouped so a selection acts as a radio group. Held in
/// app state so `on_menu_event` can update the checkmarks.
struct MenuChecks {
    style: Vec<(String, CheckMenuItem<Wry>)>,
    ayanamsa: Vec<(String, CheckMenuItem<Wry>)>,
    node: Vec<(String, CheckMenuItem<Wry>)>,
    /// All per-varga method items, id `vm:<code>:<num>` (one radio group per varga).
    varga: Vec<(String, CheckMenuItem<Wry>)>,
    /// Chart-text-size items, id `font:<scale>` (checkable radio group).
    font: Vec<(String, CheckMenuItem<Wry>)>,
    /// Chara-karaka-scheme items, id `karaka:<7|8>` (checkable radio group).
    karaka: Vec<(String, CheckMenuItem<Wry>)>,
    /// Bhava-arudha-method items, id `arudha:<sign|degree|rao>` (radio group).
    arudha: Vec<(String, CheckMenuItem<Wry>)>,
    /// Calculation-preference items, id `calc:<key>:<value>` (a radio group per
    /// key).
    calc: Vec<(String, CheckMenuItem<Wry>)>,
    /// View → Uranus, Neptune and Pluto (a lone toggle).
    outer: CheckMenuItem<Wry>,
    /// View → chart labels: nakshatras instead of signs, chara karakas.
    label_nakshatras: CheckMenuItem<Wry>,
    label_karakas: CheckMenuItem<Wry>,
    /// View → Planet Symbols (glyphs instead of two-letter names).
    planet_symbols: CheckMenuItem<Wry>,
    /// View → Chart Theme (a radio group).
    chart_theme: Vec<(String, CheckMenuItem<Wry>)>,
}

/// Check exactly the item whose id equals `selected`, unchecking the rest.
/// The File, View and Calculation menus, also opened from the in-app menu bar
/// (`nav_menu_model`, `activate_nav_item`), so both share one set of items and checkmarks.
struct NavMenus {
    file: Submenu<Wry>,
    view: Submenu<Wry>,
    calc: Submenu<Wry>,
}

/// One entry of a menu, for the in-app menu bar to draw.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum NavItem {
    Item { id: String, text: String, enabled: bool },
    Check { id: String, text: String, enabled: bool, checked: bool },
    Submenu { text: String, enabled: bool, items: Vec<NavItem> },
    Separator,
}

fn nav_items(items: Vec<tauri::menu::MenuItemKind<Wry>>) -> Vec<NavItem> {
    use tauri::menu::MenuItemKind as K;
    items
        .into_iter()
        .filter_map(|it| {
            Some(match it {
                K::MenuItem(m) => NavItem::Item {
                    id: m.id().0.clone(),
                    text: m.text().ok()?,
                    enabled: m.is_enabled().unwrap_or(true),
                },
                K::Check(m) => NavItem::Check {
                    id: m.id().0.clone(),
                    text: m.text().ok()?,
                    enabled: m.is_enabled().unwrap_or(true),
                    checked: m.is_checked().unwrap_or(false),
                },
                K::Submenu(m) => NavItem::Submenu {
                    text: m.text().ok()?,
                    enabled: m.is_enabled().unwrap_or(true),
                    items: nav_items(m.items().ok()?),
                },
                // Of the predefined items these menus hold only separators and
                // Close Window.
                K::Predefined(m) => match m.text().ok().filter(|t| !t.is_empty()) {
                    None => NavItem::Separator,
                    Some(text) => NavItem::Item { id: "__close_window".into(), text, enabled: true },
                },
                K::Icon(_) => return None,
            })
        })
        .collect()
}

fn nav_menu(menus: &NavMenus, name: &str) -> Result<Submenu<Wry>, String> {
    Ok(match name {
        "file" => menus.file.clone(),
        "view" => menus.view.clone(),
        "calculation" => menus.calc.clone(),
        _ => return Err(format!("no menu named {name}")),
    })
}

/// One of the File, View and Calculation menus, with its current checkmarks,
/// for the in-app menu bar.
#[tauri::command]
fn nav_menu_model(menus: tauri::State<NavMenus>, name: String) -> Result<Vec<NavItem>, String> {
    Ok(nav_items(nav_menu(&menus, &name)?.items().map_err(|e| e.to_string())?))
}

/// Pick a menu item from the in-app menu bar: a checkbox flips as it would in
/// the native menu, then the item acts exactly as if picked there.
#[tauri::command]
fn activate_nav_item(
    app: AppHandle,
    window: tauri::Window,
    menus: tauri::State<NavMenus>,
    id: String,
) -> Result<(), String> {
    if id == "__close_window" {
        return window.close().map_err(|e| e.to_string());
    }
    fn find(items: Vec<tauri::menu::MenuItemKind<Wry>>, id: &str) -> Option<tauri::menu::MenuItemKind<Wry>> {
        items.into_iter().find_map(|it| match &it {
            tauri::menu::MenuItemKind::Submenu(m) => find(m.items().ok()?, id),
            _ if it.id().0 == id => Some(it),
            _ => None,
        })
    }
    let all: Vec<_> =
        [&menus.file, &menus.view, &menus.calc].into_iter().flat_map(|m| m.items().unwrap_or_default()).collect();
    let item = find(all, &id).ok_or_else(|| format!("no menu item {id}"))?;
    if let tauri::menu::MenuItemKind::Check(c) = &item {
        let _ = c.set_checked(!c.is_checked().unwrap_or(false));
    }
    handle_menu(&app, &id);
    Ok(())
}

/// What a menu item does, whether it was picked in the native menu bar or in
/// the in-app menu bar.
fn handle_menu(app: &AppHandle, id: &str) {
    match id {
        "new_chart" => {
            let _ = app.emit("menu-new-chart", ());
        }
        "open_chart" => {
            let _ = app.emit("menu-open-chart", ());
        }
        "save_chart" => {
            let _ = app.emit("menu-save-chart", ());
        }
        "check_updates" => {
            let _ = app.emit("menu-check-updates", ());
        }
        "special-points" => {
            let _ = app.emit("menu-special-points", ());
        }
        "style_north" | "style_south" | "style_circle" => {
            check_only(&app.state::<MenuChecks>().style, id);
            let _ = app.emit("menu-style", id.trim_start_matches("style_"));
        }
        _ if id.starts_with("ayan:") => {
            check_only(&app.state::<MenuChecks>().ayanamsa, id);
            let _ = app.emit("menu-ayanamsa", &id["ayan:".len()..]);
        }
        _ if id.starts_with("node:") => {
            check_only(&app.state::<MenuChecks>().node, id);
            let _ = app.emit("menu-node", &id["node:".len()..]);
        }
        _ if id.starts_with("vm:") => {
            check_varga(&app.state::<MenuChecks>().varga, id);
            // Payload "code:num" (e.g. "D9:3").
            let _ = app.emit("menu-varga-method", &id["vm:".len()..]);
        }
        "outer-planets" => {
            let on = app.state::<MenuChecks>().outer.is_checked().unwrap_or(false);
            let _ = app.emit("menu-outer-planets", on);
        }
        "label-nakshatras" => {
            let on = app.state::<MenuChecks>().label_nakshatras.is_checked().unwrap_or(false);
            let _ = app.emit("menu-label-nakshatras", on);
        }
        "planet-symbols" => {
            let on = app.state::<MenuChecks>().planet_symbols.is_checked().unwrap_or(false);
            let _ = app.emit("menu-planet-symbols", on);
        }
        "label-karakas" => {
            let on = app.state::<MenuChecks>().label_karakas.is_checked().unwrap_or(false);
            let _ = app.emit("menu-label-karakas", on);
        }
        _ if id.starts_with("theme:") => {
            check_only(&app.state::<MenuChecks>().chart_theme, id);
            let _ = app.emit("menu-chart-theme", &id["theme:".len()..]);
        }
        _ if id.starts_with("font:") => {
            check_only(&app.state::<MenuChecks>().font, id);
            // Payload is the scale, e.g. "1.2".
            let _ = app.emit("menu-font-scale", &id["font:".len()..]);
        }
        "preset:default" | "preset:author" => {
            let p = preset_payload(if id == "preset:author" { &PRESET_AUTHOR } else { &PRESET_DEFAULT });
            let checks = app.state::<MenuChecks>();
            check_only(&checks.ayanamsa, &format!("ayan:{}", p.ayanamsa));
            check_only(&checks.node, &format!("node:{}", p.node));
            check_only(&checks.karaka, &format!("karaka:{}", p.karaka_scheme));
            check_only(&checks.arudha, &format!("arudha:{}", p.arudha_mode));
            for (code, m) in &p.varga_methods {
                check_varga(&checks.varga, &format!("vm:{code}:{m}"));
            }
            for (key, v) in &p.calc {
                check_varga(&checks.calc, &format!("calc:{key}:{v}"));
            }
            let _ = app.emit("menu-calc-preset", &p);
        }
        _ if id.starts_with("calc:") => {
            check_varga(&app.state::<MenuChecks>().calc, id);
            // Payload "key:value" (e.g. "SunriseDefinition:2").
            let _ = app.emit("menu-calc-pref", &id["calc:".len()..]);
        }
        _ if id.starts_with("arudha:") => {
            check_only(&app.state::<MenuChecks>().arudha, id);
            // Payload is the method, "sign", "degree" or "rao".
            let _ = app.emit("menu-arudha-mode", &id["arudha:".len()..]);
        }
        _ if id.starts_with("karaka:") => {
            check_only(&app.state::<MenuChecks>().karaka, id);
            // Payload is the scheme count, "7" or "8".
            let _ = app.emit("menu-karaka-scheme", &id["karaka:".len()..]);
        }
        _ => {}
    }
}

fn check_only(group: &[(String, CheckMenuItem<Wry>)], selected: &str) {
    for (id, item) in group {
        let _ = item.set_checked(id == selected);
    }
}

/// Radio-check within one varga's group: `selected` is `vm:<code>:<num>`;
/// only items sharing the `vm:<code>:` prefix are touched.
fn check_varga(group: &[(String, CheckMenuItem<Wry>)], selected: &str) {
    let Some(cut) = selected.rfind(':') else { return };
    let prefix = &selected[..=cut]; // "vm:<code>:"
    for (id, item) in group {
        if id.starts_with(prefix) {
            let _ = item.set_checked(id == selected);
        }
    }
}

/// The persisted style/ayanamsa/node/varga-methods/font-scale/karaka-scheme, for
/// the initial checkmarks.
fn saved_selection(
    handle: &AppHandle,
) -> (String, String, String, BTreeMap<String, u8>, f64, u8, BTreeMap<String, u8>) {
    let settings: AppSettings =
        config_dir(handle).and_then(|d| read_json(&d.join("settings.json"))).unwrap_or_default();
    (
        settings.style.unwrap_or_else(|| "north".into()),
        settings.ayanamsa.unwrap_or_else(|| "Lahiri".into()),
        settings.node.unwrap_or_else(|| "Mean".into()),
        settings.varga_methods.unwrap_or_default(),
        settings.font_scale.unwrap_or(1.0),
        settings.karaka_scheme.unwrap_or(8),
        settings.calc_prefs.unwrap_or_default(),
    )
}

/// A varga's available calculation methods, for the UI (badges/labels).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct VargaMethodInfo {
    varga: String,
    /// Each method as `(number, full label, short badge code)`.
    methods: Vec<(u8, String, String)>,
}

/// When the (possibly divisional) lagna sign changes: how long ago it entered
/// the current sign and how soon it moves to the next.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct LagnaTransit {
    varga: String,
    current_sign: String,
    prev_sign: String,
    next_sign: String,
    /// Minutes since the lagna entered the current sign.
    minutes_before: f64,
    /// Minutes until the lagna moves to the next sign.
    minutes_after: f64,
}

/// Step from `jd` in `dir` (±1) until the varga-lagna sign leaves `current`,
/// then bisect for the exact boundary. Returns `(minutes away, the other sign)`.
fn find_lagna_change<F: Fn(f64) -> Result<Rashi, String>>(
    jd: f64,
    dir: f64,
    current: Rashi,
    sign_at: &F,
) -> Result<(f64, Rashi), String> {
    let step = dir * (0.5 / 1440.0); // ±½ minute, in days
    let mut prev_t = jd;
    for i in 1..=1440 {
        // up to 12 hours either way
        let t = jd + step * i as f64;
        let s = sign_at(t)?;
        if s != current {
            // Bisect [prev_t (current) … t (s)] for the crossing.
            let (mut a, mut b) = (prev_t, t);
            for _ in 0..24 {
                let mid = 0.5 * (a + b);
                if sign_at(mid)? == current {
                    a = mid;
                } else {
                    b = mid;
                }
            }
            let edge = 0.5 * (a + b);
            return Ok(((edge - jd).abs() * 1440.0, s));
        }
        prev_t = t;
    }
    Err("Lagna stays in the current sign for over 12 hours".into())
}

/// For a chart, when does the (divisional) lagna change sign — minutes before
/// (when it entered) and after (when it leaves).
/// `base` (optional) makes this a sub-divisional lagna: the ascendant is mapped
/// through `base` then `varga` (e.g. the lagna of the D10-of-D9).
#[tauri::command]
fn lagna_transit(birth: BirthInput, varga: String, base: Option<String>) -> Result<LagnaTransit, String> {
    let sub_v = varga_from_code(&varga).ok_or_else(|| format!("Unknown chart: {varga}"))?;
    let base_v = match base.as_deref() {
        Some(b) => Some(varga_from_code(b).ok_or_else(|| format!("Unknown chart: {b}"))?),
        None => None,
    };
    let bd = birthdata_from(&birth)?;
    let jd = bd.julian_day_ut().map_err(|e| e.to_string())?;
    check_jd_range(jd)?;
    let settings = settings_for(&birth);
    let sub_m = varga_method(&birth, sub_v);
    let base_m = base_v.map(|bv| varga_method(&birth, bv));
    let (lat, lon) = (birth.latitude, birth.longitude);
    let sign_at = |t: f64| -> Result<Rashi, String> {
        let asc = jyotish_ephemeris::lagna(t, lat, lon, settings).map_err(|e| e.to_string())?.longitude;
        // Apply the base varga first (if any), then the (sub) varga.
        let l = match (base_v, base_m) {
            (Some(bv), Some(bm)) => varga_position_with(asc, bv, bm, varga_options(&birth)).longitude(),
            _ => asc,
        };
        Ok(varga_position_with(l, sub_v, sub_m, varga_options(&birth)).rashi)
    };
    let current = sign_at(jd)?;
    let (minutes_after, next) = find_lagna_change(jd, 1.0, current, &sign_at)?;
    let (minutes_before, prev) = find_lagna_change(jd, -1.0, current, &sign_at)?;
    let label = match base.as_deref() {
        Some(b) => format!("{varga} of {b}"),
        None => varga,
    };
    Ok(LagnaTransit {
        varga: label,
        current_sign: current.to_string(),
        prev_sign: prev.to_string(),
        next_sign: next.to_string(),
        minutes_before,
        minutes_after,
    })
}

/// The TP instant as local wall-clock parts, so the UI can build a birth
/// payload for it and reuse the normal dasha machinery.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct MomentParts {
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
}

/// A chart with every graha and the lagna moved by `delta`° — how JHora's
/// dasa-based progressions shift the natal chart.
fn rotate_chart(chart: &Chart, delta: f64) -> Chart {
    let mv = |lon: f64| (lon + delta).rem_euclid(360.0);
    Chart {
        jd_ut: chart.jd_ut,
        grahas: chart
            .grahas
            .iter()
            .map(|p| jyotish_ephemeris::GrahaPosition {
                longitude: mv(p.longitude),
                rashi: Rashi::from_longitude(mv(p.longitude)),
                nakshatra_longitude: mv(p.nakshatra_longitude),
                nakshatra: jyotish_core::NakshatraPosition::from_longitude(mv(p.nakshatra_longitude)),
                ..*p
            })
            .collect(),
        lagna: jyotish_ephemeris::Lagna {
            longitude: mv(chart.lagna.longitude),
            rashi: Rashi::from_longitude(mv(chart.lagna.longitude)),
            nakshatra_longitude: mv(chart.lagna.nakshatra_longitude),
            nakshatra: jyotish_core::NakshatraPosition::from_longitude(mv(chart.lagna.nakshatra_longitude)),
        },
        settings: chart.settings,
    }
}

/// Options for [`progressed_chart`].
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProgressionOpts {
    /// "solar", "nakshatra", "scd" (Sudarsana Chakra) or "bhrigu" (Bhrigu Pada).
    kind: String,
    /// Solar: the varga whose Sun moves one sign a year (rate 30°/divisions
    /// in the rasi). Default D1.
    #[serde(default)]
    varga: Option<String>,
    /// Nakshatra: the dasha system. Default Vimshottari.
    #[serde(default)]
    dasha: Option<String>,
    /// Nakshatra: the seed body. Default Moon.
    #[serde(default)]
    seed_body: Option<String>,
}

/// A progressed chart and how it was reached.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProgressionResponse {
    /// JHora-style title, e.g. "Progressed (30 deg)" or "Progressed (Yogini)".
    label: String,
    /// Solar: the progressed moment (birth zone); nakshatra: the natal moment.
    moment: String,
    parts: MomentParts,
    /// Age at the chosen date, in solar years.
    age_years: f64,
    /// Solar: degrees the Sun moved from birth; nakshatra: the rotation applied.
    arc: f64,
    chart: ChartResponse,
}

/// A progressed chart for the date `at`, after JHora's "Progressions":
/// - **solar**: the chart for the moment after birth when the Sun had moved
///   (age × 30°/D), D the chosen varga's divisions — so that varga's Sun moves
///   one sign a year. Age is the Sun's actual travel since birth / 360.
/// - **nakshatra**: the natal chart rotated so the seed body sits where the
///   running dasha puts it: the seed nakshatra's start, plus one nakshatra per
///   mahadasha, each lower level splitting its parent's arc equally among its
///   periods, interpolated by time in the sixth level (JHora's depth).
/// - **scd** (Sudarsana Chakra): the natal chart rotated one sign per year of
///   age, continuously (the Sun's travel / 12).
/// - **bhrigu** (Bhrigu Pada): each of the seven planets advanced by 360° per
///   its own cycle — Sun 19, Moon 45, Mars 14, Mercury 46, Jupiter 83, Venus
///   27, Saturn 30 years; the lagna, nodes and special points stay natal.
#[tauri::command]
fn progressed_chart(
    birth: BirthInput,
    at: TransitAt,
    opts: ProgressionOpts,
) -> Result<ProgressionResponse, String> {
    let bd = birthdata_from(&birth)?;
    let zone = bd.zone;
    let birth_jd = bd.julian_day_ut().map_err(|e| e.to_string())?;
    check_jd_range(birth_jd)?;
    // The date to progress to is written in the chart's calendar.
    let at_cal = Calendar::from_name(birth.calendar.as_deref());
    let (at_year, at_month, at_day) =
        jyotish_core::calendar::convert(at_cal, Calendar::Gregorian, at.year, at.month, at.day).ok_or_else(
            || format!("{}-{:02}-{:02} is not a date in the {at_cal:?} calendar.", at.year, at.month, at.day),
        )?;
    let at_bd = BirthData {
        year: at_year,
        month: at_month,
        day: at_day,
        hour: at.hour,
        minute: at.minute,
        second: at.second,
        zone: parse_zone(&at.timezone)?,
        latitude: at.latitude,
        longitude: at.longitude,
    };
    let at_jd = at_bd.julian_day_ut().map_err(|e| e.to_string())?;
    check_jd_range(at_jd)?;
    if at_jd < birth_jd {
        return Err("Progressions run forward from birth — choose a date after it.".into());
    }
    let settings = settings_for(&birth);
    let sun_at = |jd: f64| -> Result<f64, String> {
        let g = compute_grahas(jd, settings).map_err(|e| e.to_string())?;
        Ok(g.iter().find(|p| p.graha == Graha::Sun).unwrap().longitude)
    };
    let sun0 = sun_at(birth_jd)?;
    // The Sun's actual travel since birth: its longitude difference, unwrapped
    // to the whole turns nearest the mean motion.
    let mean = (at_jd - birth_jd) * 0.985_647_359;
    let d = (sun_at(at_jd)? - sun0).rem_euclid(360.0);
    let travel = d + 360.0 * ((mean - d) / 360.0).round();
    let age_years = travel / 360.0;
    let cal = Calendar::from_name(birth.calendar.as_deref());
    let parts_of = |jd: f64| -> Result<(String, MomentParts), String> {
        let parts = local_parts(jd, zone, cal).ok_or("Could not resolve the moment")?;
        Ok((parts.stamp(true), parts))
    };

    match opts.kind.as_str() {
        "solar" => {
            let varga = varga_from_code(opts.varga.as_deref().unwrap_or("D1"))
                .ok_or("Unknown varga for the solar progression")?;
            let rate = 30.0 / varga.divisions() as f64;
            let arc = age_years * rate;
            let jd = refine_return(birth_jd + arc / 0.985_647, sun0 + arc, 0.985_647, &sun_at)?;
            let grahas = compute_grahas(jd, settings).map_err(|e| e.to_string())?;
            let lagna = compute_lagna(jd, birth.latitude, birth.longitude, settings).map_err(|e| e.to_string())?;
            let chart = Chart { jd_ut: jd, grahas, lagna, settings };
            let (moment, parts) = parts_of(jd)?;
            let label = if rate.fract().abs() < 1e-9 {
                format!("Progressed ({} deg)", rate as i64)
            } else {
                format!("Progressed ({}:{:02} deg)", rate.trunc() as i64, (rate.fract() * 60.0).round() as i64)
            };
            Ok(ProgressionResponse {
                label,
                moment,
                parts,
                age_years,
                arc,
                chart: build_chart_response(&chart, &birth)?,
            })
        }
        "nakshatra" => {
            let dasha = opts.dasha.unwrap_or_else(|| "Vimshottari".into());
            let scheme = scheme_by_name(&dasha).ok_or_else(|| format!("Unknown dasha: {dasha}"))?;
            let dopts = DashaOpts {
                starting_point: opts.seed_body.unwrap_or_else(|| "Moon".into()),
                varga: "D1".into(),
                seed: scheme.seed.to_string(),
                backward: scheme.backward,
                annual_days: None,
                seed_birth: None,
                seed_shift: 0,
                antar_order: 0,
                antizodiacal: false,
            };
            let (jd, seed_lon, seed) = seed_context(&birth, &dopts)?;
            let span = 360.0 / 27.0;
            // Forward schemes start at the seed nakshatra's beginning and move
            // ahead; backward ones start at its end and move back (JHora).
            let (mut lon, mut arc) = if scheme.backward {
                (((seed_lon / span).floor() + 1.0) * span, -span)
            } else {
                ((seed_lon / span).floor() * span, span)
            };
            let mut level = dasha_mahadashas(
                scheme,
                jd,
                seed_lon,
                settings,
                seed,
                scheme.backward,
                None,
                Reckoning::default(),
            )
            .map_err(|e| e.to_string())?;
            const DEPTH: usize = 5;
            for depth in 0..=DEPTH {
                let i = level
                    .iter()
                    .position(|p| p.start_jd <= at_jd && at_jd < p.end_jd)
                    .ok_or("The date is outside the dasha's range")?;
                let p = level[i];
                lon += i as f64 * arc;
                if depth == DEPTH {
                    lon += (at_jd - p.start_jd) / (p.end_jd - p.start_jd) * arc;
                    break;
                }
                level = dasha_subdivide(
                    scheme,
                    jd,
                    seed_lon,
                    settings,
                    seed,
                    scheme.backward,
                    None,
                    Reckoning::default(),
                    p.span_start,
                    p.span_end,
                    p.lord,
                )
                .map_err(|e| e.to_string())?;
                arc /= level.len() as f64;
            }
            let delta = lon - seed_lon;
            let natal = engine_cast(&bd, settings).map_err(|e| e.to_string())?;
            let rotated = rotate_chart(&natal, delta);
            let (moment, parts) = parts_of(birth_jd)?;
            Ok(ProgressionResponse {
                label: format!("Progressed ({})", scheme.name),
                moment,
                parts,
                age_years,
                arc: delta.rem_euclid(360.0),
                chart: build_chart_response_rotated(&rotated, &birth, Some((&natal, delta)))?,
            })
        }
        "scd" => {
            let delta = travel / 12.0;
            let natal = engine_cast(&bd, settings).map_err(|e| e.to_string())?;
            let rotated = rotate_chart(&natal, delta);
            let (moment, parts) = parts_of(birth_jd)?;
            Ok(ProgressionResponse {
                label: "Progressed (SCD)".into(),
                moment,
                parts,
                age_years,
                arc: delta.rem_euclid(360.0),
                chart: build_chart_response_rotated(&rotated, &birth, Some((&natal, delta)))?,
            })
        }
        "bhrigu" => {
            const CYCLE_YEARS: [f64; 7] = [19.0, 45.0, 14.0, 46.0, 83.0, 27.0, 30.0];
            let natal = engine_cast(&bd, settings).map_err(|e| e.to_string())?;
            let mut chart = natal.clone();
            for p in chart.grahas.iter_mut() {
                let Some(&cycle) = CYCLE_YEARS.get(p.graha.index()) else { continue };
                let d = travel / cycle;
                let lon = (p.longitude + d).rem_euclid(360.0);
                let nlon = (p.nakshatra_longitude + d).rem_euclid(360.0);
                p.longitude = lon;
                p.rashi = Rashi::from_longitude(lon);
                p.nakshatra_longitude = nlon;
                p.nakshatra = jyotish_core::NakshatraPosition::from_longitude(nlon);
            }
            let (moment, parts) = parts_of(birth_jd)?;
            Ok(ProgressionResponse {
                label: "Progressed (Bhrigu)".into(),
                moment,
                parts,
                age_years,
                arc: travel,
                chart: build_chart_response_rotated(&chart, &birth, Some((&natal, 0.0)))?,
            })
        }
        other => Err(format!("Unknown progression: {other}")),
    }
}

/// The Tithi Pravesha annual chart plus its moment and the natal tithi.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct TithiPraveshaResponse {
    year: i32,
    /// The TP instant in the birth time zone, "YYYY-MM-DD HH:MM".
    moment: String,
    /// The same instant as date/time parts (in the birth time zone).
    parts: MomentParts,
    /// Days until the next Tithi Pravesha — the span the annual dashas fill.
    year_length_days: f64,
    /// The natal tithi, e.g. "Shukla Panchami".
    natal_tithi: String,
    chart: ChartResponse,
}

/// Signed angular difference `a - b`, wrapped to `(-180, 180]`.
fn angular_diff(a: f64, b: f64) -> f64 {
    (a - b + 180.0).rem_euclid(360.0) - 180.0
}

/// Newton-refine `jd` until `value_at(jd)` equals `target` (mod 360°), given an
/// approximate rate of change in degrees/day. Used for the solar and tithi
/// returns, whose rates (~1°/day, ~12.19°/day) are near-constant locally.
fn refine_return<F: Fn(f64) -> Result<f64, String>>(
    mut jd: f64,
    target: f64,
    rate: f64,
    value_at: &F,
) -> Result<f64, String> {
    for _ in 0..40 {
        let diff = angular_diff(value_at(jd)?, target);
        if diff.abs() < 1e-7 {
            break;
        }
        jd -= diff / rate;
    }
    Ok(jd)
}

/// A Julian Day (UT) as a local `HH:MM` string in `tz`.
/// Convert a Julian Day (UT) to local wall-clock time in the given zone,
/// honouring either an IANA zone's DST history or a fixed UTC offset.
fn jd_to_local(jd: f64, zone: Zone) -> Option<chrono::DateTime<chrono::FixedOffset>> {
    let unix = (jd - 2_440_587.5) * 86_400.0;
    let utc = chrono::DateTime::from_timestamp(unix.round() as i64, 0)?;
    Some(match zone {
        Zone::Iana(tz) => utc.with_timezone(&tz).fixed_offset(),
        Zone::FixedMinutes(mins) => utc.with_timezone(&chrono::FixedOffset::east_opt(mins.checked_mul(60)?)?),
    })
}

/// A moment as local wall-clock parts in the chart's zone and calendar: what
/// the frontend shows, and re-casts from (with the same zone and calendar).
fn local_parts(jd: f64, zone: Zone, cal: Calendar) -> Option<MomentParts> {
    use chrono::{Datelike, Timelike};
    let local = jd_to_local(jd, zone)?;
    let (year, month, day) =
        jyotish_core::calendar::convert(Calendar::Gregorian, cal, local.year(), local.month(), local.day())?;
    Some(MomentParts { year, month, day, hour: local.hour(), minute: local.minute(), second: local.second() })
}

impl MomentParts {
    /// "YYYY-MM-DD HH:MM", with ":SS" when `seconds`.
    fn stamp(&self, seconds: bool) -> String {
        let hm = format!("{:04}-{:02}-{:02} {:02}:{:02}", self.year, self.month, self.day, self.hour, self.minute);
        if seconds {
            format!("{hm}:{:02}", self.second)
        } else {
            hm
        }
    }
}

fn jd_to_local_hm(jd: f64, zone: Zone) -> Option<String> {
    jd_to_local(jd, zone).map(|dt| dt.format("%H:%M").to_string())
}

/// The tithi name for a Moon−Sun elongation, e.g. 54° → "Shukla Panchami".
/// Delegates to the engine so the label logic has a single source.
fn tithi_name(elongation: f64) -> String {
    jyotish_core::Tithi::from_elongation(elongation).to_string()
}

/// Tithi Pravesha: the annual chart cast for the moment the natal tithi (the
/// Moon−Sun elongation at birth) recurs nearest the solar return in `year`.
#[tauri::command]
fn tithi_pravesha(birth: BirthInput, year: i32) -> Result<TithiPraveshaResponse, String> {
    let zone = parse_zone(&birth.timezone)?;
    let bd = birthdata_from(&birth)?;
    let birth_jd = bd.julian_day_ut().map_err(|e| e.to_string())?;
    check_jd_range(birth_jd)?;
    let settings = settings_for(&birth);

    // Elongation and Sun-longitude probes (elongation is ayanamsa-independent).
    let lon_of = |jd: f64, graha: Graha| -> Result<f64, String> {
        let g = compute_grahas(jd, settings).map_err(|e| e.to_string())?;
        Ok(g.iter().find(|p| p.graha == graha).unwrap().longitude)
    };
    let sun_at = |jd: f64| lon_of(jd, Graha::Sun);
    let elong_at = |jd: f64| -> Result<f64, String> {
        Ok((lon_of(jd, Graha::Moon)? - lon_of(jd, Graha::Sun)?).rem_euclid(360.0))
    };

    let sun0 = sun_at(birth_jd)?;
    let phi0 = elong_at(birth_jd)?;
    // The TP for a given year: the tithi return (elongation = φ₀) nearest that
    // year's solar return (Sun = natal longitude).
    let tp_of = |yr: i32| -> Result<f64, String> {
        let approx = birth_jd + (yr - birth.year) as f64 * 365.2564;
        let solar_return = refine_return(approx, sun0, 0.985_647, &sun_at)?;
        refine_return(solar_return, phi0, 12.190_749, &elong_at)
    };
    let tp_jd = tp_of(year)?;
    check_jd_range(tp_jd)?;
    // The annual chart runs until the next Tithi Pravesha; that interval (12 or
    // 13 lunar months, ~354 or ~384 days) is the span the dashas consolidate into.
    let year_length_days = tp_of(year + 1)? - tp_jd;

    // Cast the full chart for the TP instant at the birth place.
    let grahas = compute_grahas(tp_jd, settings).map_err(|e| e.to_string())?;
    let lg = compute_lagna(tp_jd, birth.latitude, birth.longitude, settings).map_err(|e| e.to_string())?;
    let chart = Chart { jd_ut: tp_jd, grahas, lagna: lg, settings };
    let response = build_chart_response(&chart, &birth)?;

    let parts = local_parts(tp_jd, zone, Calendar::from_name(birth.calendar.as_deref()))
        .ok_or("Could not resolve the Tithi Pravesha moment")?;
    Ok(TithiPraveshaResponse {
        year,
        moment: parts.stamp(false),
        parts,
        year_length_days,
        natal_tithi: tithi_name(phi0),
        chart: response,
    })
}

/// Tajaka options, after JHora's "Tajaka Calculation Options" dialog.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TajakaOpts {
    /// "exact" (default) or "mean" solar motion.
    #[serde(default)]
    motion: Option<String>,
    /// "tropical" (default) or "sidereal" solar year.
    #[serde(default)]
    solar_year: Option<String>,
    /// "varga" (default): Muntha from each varga chart's own lagna; "rasi": the
    /// progressed rasi lagna, the same sign in every varga.
    #[serde(default)]
    muntha: Option<String>,
}

/// The five Tajaka office-bearers, as graha names.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct OfficeBearersDto {
    muntha_lord: String,
    janma_lagna_lord: String,
    varsha_lagna_lord: String,
    tri_rasi_lord: String,
    dina_ratri_lord: String,
    day: bool,
}

/// One planet's Tajaka strengths in the annual chart.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct TajakaStrengthDto {
    graha: String,
    /// House from the annual lagna, 1–12.
    house: u8,
    /// Pancha Vargeeya Bala, 0–20, and JHora's class for it (0–4).
    pancha_vargeeya: f64,
    pancha_vargeeya_class: u8,
    /// Harsha Bala, 0–20 in steps of 5.
    harsha: u8,
    /// Whether it aspects the annual lagna (Tajaka aspect).
    aspects_lagna: bool,
}

/// A Tajaka (Varshaphala) annual chart plus its moment, Muntha and office-bearers.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct TajakaResponse {
    year: i32,
    /// Month of the Tajaka year: 0 for the annual chart, 1–11 for a monthly one.
    month: u32,
    /// Completed years at the annual moment (the Muntha's progression).
    years_completed: i32,
    /// The annual instant in the birth time zone, "YYYY-MM-DD HH:MM:SS".
    moment: String,
    parts: MomentParts,
    /// Days until the next chart (the next year's, or for a monthly chart the
    /// next month's) — the span the dashas fill.
    year_length_days: f64,
    /// The D1 Muntha sign.
    muntha: String,
    office_bearers: OfficeBearersDto,
    /// The year lord (Varsheshvara), chosen from the office-bearers.
    year_lord: String,
    /// Strengths of the seven planets, Sun..Saturn.
    strengths: Vec<TajakaStrengthDto>,
    /// The annual chart; each varga carries a "Muntha" special point.
    chart: ChartResponse,
}

/// Tajaka annual chart for the year whose return falls in calendar `year`:
/// the Sun's return to its natal tropical or sidereal longitude (exact), or
/// birth plus whole mean years (mean), cast at the birth place. With `month`
/// 1–11, that year's monthly chart instead: the Sun at its natal longitude +
/// 30° × month (exact), or a twelfth of a mean year per month (mean) — JHora's
/// rules.
#[tauri::command]
fn tajaka_chart(
    birth: BirthInput,
    year: i32,
    opts: Option<TajakaOpts>,
    month: Option<u32>,
) -> Result<TajakaResponse, String> {
    use jyotish_core::tajaka::{self, SolarMotion, SolarYear};
    let opts = opts.unwrap_or_default();
    let motion = match opts.motion.as_deref() {
        Some("mean") => SolarMotion::Mean,
        _ => SolarMotion::Exact,
    };
    let solar_year = match opts.solar_year.as_deref() {
        Some("sidereal") => SolarYear::Sidereal,
        _ => SolarYear::Tropical,
    };
    let per_varga_muntha = opts.muntha.as_deref() != Some("rasi");

    let bd = birthdata_from(&birth)?;
    let zone = bd.zone;
    let birth_jd = bd.julian_day_ut().map_err(|e| e.to_string())?;
    check_jd_range(birth_jd)?;
    let settings = settings_for(&birth);
    // The Sun is followed in the zodiac the year is measured in.
    let sun_settings = match solar_year {
        SolarYear::Tropical => Settings { ayanamsa: Ayanamsa::Tropical, nakshatra_ayanamsa: None, ..settings },
        SolarYear::Sidereal => settings,
    };
    let sun_at = |jd: f64| -> Result<f64, String> {
        let g = compute_grahas(jd, sun_settings).map_err(|e| e.to_string())?;
        Ok(g.iter().find(|p| p.graha == Graha::Sun).unwrap().longitude)
    };
    let sun0 = sun_at(birth_jd)?;
    let year_days = solar_year.mean_days();
    // The chart `k` months after birth (k = 12 × years + month).
    let chart_jd = |k: i32| -> Result<f64, String> {
        let mean = birth_jd + k as f64 / 12.0 * year_days;
        match motion {
            SolarMotion::Mean => Ok(mean),
            SolarMotion::Exact => refine_return(mean, sun0 + 30.0 * k.rem_euclid(12) as f64, 0.985_647, &sun_at),
        }
    };
    let n = year - birth.year;
    let month = month.unwrap_or(0).min(11);
    let k = 12 * n + month as i32;
    let jd = chart_jd(k)?;
    check_jd_range(jd)?;
    // The span to the next chart of the same kind: a year, or a month.
    let year_length_days = chart_jd(if month == 0 { k + 12 } else { k + 1 })? - jd;
    // Muntha's progression: whole signs per year and month (per-varga mode), or
    // the rasi lagna moved 30° a year — 2.5° a month (rasi mode), as in JHora.
    let muntha_signs = n + month as i32;
    let rasi_progress = 30.0 * (n as f64 + month as f64 / 12.0);

    // Natal lagna (D1 and every varga) for the Muntha.
    let natal_lagna =
        compute_lagna(birth_jd, birth.latitude, birth.longitude, settings).map_err(|e| e.to_string())?;
    let natal_d1 = Rashi::from_longitude(natal_lagna.longitude);
    let muntha_d1 = if per_varga_muntha {
        tajaka::muntha(natal_d1, muntha_signs)
    } else {
        Rashi::from_longitude(natal_lagna.longitude + rasi_progress)
    };

    let grahas = compute_grahas(jd, settings).map_err(|e| e.to_string())?;
    let lagna = compute_lagna(jd, birth.latitude, birth.longitude, settings).map_err(|e| e.to_string())?;
    let lon = |g: Graha| grahas.iter().find(|p| p.graha == g).unwrap().longitude;
    let ob = tajaka::office_bearers(natal_d1, muntha_d1, lagna.longitude, lon(Graha::Sun), lon(Graha::Moon));
    // Strengths of the seven planets in the annual chart. The drekkana and
    // navamsa follow the chart's selected D3/D9 methods, as in JHora.
    let annual_lagna = Rashi::from_longitude(lagna.longitude);
    let house_of = |g: Graha| house_from(annual_lagna, Rashi::from_longitude(lon(g)));
    let strengths: Vec<TajakaStrengthDto> = Graha::ALL[..7]
        .iter()
        .map(|&g| {
            let l = lon(g);
            let d3 = varga_position(l, Varga::D3, varga_method(&birth, Varga::D3)).rashi;
            let d9 = varga_position(l, Varga::D9, varga_method(&birth, Varga::D9)).rashi;
            let pvb = tajaka::pancha_vargeeya_bala(g, l, d3, d9);
            TajakaStrengthDto {
                graha: g.to_string(),
                house: house_of(g),
                pancha_vargeeya: pvb,
                pancha_vargeeya_class: tajaka::pancha_vargeeya_class(pvb),
                harsha: tajaka::harsha_bala(g, house_of(g), Rashi::from_longitude(l), ob.day),
                aspects_lagna: tajaka::tajaka_aspects_lagna(house_of(g)),
            }
        })
        .collect();
    let pvb_of = |g: Graha| strengths.get(g.index()).map_or(0.0, |s| s.pancha_vargeeya);
    let year_lord = tajaka::year_lord(&ob, pvb_of, house_of);
    let chart = Chart { jd_ut: jd, grahas, lagna, settings };
    let mut response = build_chart_response(&chart, &birth)?;

    // Muntha in each varga: that varga's natal lagna progressed (keeping its
    // degree), or the rasi Muntha in every varga.
    for (v, dto) in Varga::ALL.iter().zip(response.vargas.iter_mut()) {
        let m = if per_varga_muntha {
            varga_position_with(natal_lagna.longitude, *v, varga_method(&birth, *v), varga_options(&birth))
                .longitude()
                + 30.0 * muntha_signs as f64
        } else {
            natal_lagna.longitude + rasi_progress
        }
        .rem_euclid(360.0);
        let nak = chart.nakshatra_of(m);
        dto.special_points.insert(
            0,
            SpecialPointRow {
                name: "Muntha".into(),
                rashi: Rashi::from_longitude(m).to_string(),
                degree_in_sign: m.rem_euclid(30.0),
                nakshatra: nak.nakshatra.to_string(),
                pada: nak.pada,
            },
        );
    }

    let parts = local_parts(jd, zone, Calendar::from_name(birth.calendar.as_deref()))
        .ok_or("Could not resolve the annual moment")?;
    Ok(TajakaResponse {
        year,
        month,
        years_completed: n,
        moment: parts.stamp(true),
        parts,
        year_length_days,
        muntha: muntha_d1.to_string(),
        office_bearers: OfficeBearersDto {
            muntha_lord: ob.muntha_lord.to_string(),
            janma_lagna_lord: ob.janma_lagna_lord.to_string(),
            varsha_lagna_lord: ob.varsha_lagna_lord.to_string(),
            tri_rasi_lord: ob.tri_rasi_lord.to_string(),
            dina_ratri_lord: ob.dina_ratri_lord.to_string(),
            day: ob.day,
        },
        year_lord: year_lord.to_string(),
        strengths,
        chart: response,
    })
}

/// A "mixed" / sub-divisional chart: apply `base` varga to the rasi positions,
/// then `sub` varga to that (e.g. the D10 of the D9). Each varga uses its
/// selected method. Returned in the same shape as the regular divisional charts.
#[tauri::command]
fn mixed_chart(birth: BirthInput, base: String, sub: String) -> Result<VargaChartDto, String> {
    let base_v = varga_from_code(&base).ok_or_else(|| format!("Unknown chart: {base}"))?;
    let sub_v = varga_from_code(&sub).ok_or_else(|| format!("Unknown chart: {sub}"))?;
    let bd = birthdata_from(&birth)?;
    check_jd_range(bd.julian_day_ut().map_err(|e| e.to_string())?)?;
    let chart = engine_cast(&bd, settings_for(&birth)).map_err(|e| e.to_string())?;
    let (bm, sm) = (varga_method(&birth, base_v), varga_method(&birth, sub_v));
    // Chain: D1 longitude → base varga → sub varga.
    let map = |lon: f64| {
        let l1 = varga_position_with(lon, base_v, bm, varga_options(&birth)).longitude();
        varga_position_with(l1, sub_v, sm, varga_options(&birth))
    };

    // Chara karakas (D1-based) for the karaka column.
    let mut d1_lons = [0.0f64; 9];
    for p in &chart.grahas {
        d1_lons[p.graha as usize] = p.longitude;
    }
    let karakas = chara_karakas(&d1_lons, karaka_scheme_of(birth.karaka_scheme));

    let mut planets = BTreeMap::new();
    let mut grahas = Vec::with_capacity(chart.grahas.len());
    let mut psigns = [Rashi::Mesha; 7];
    for p in &chart.grahas {
        let vp = map(p.longitude);
        if (p.graha as usize) < 7 {
            psigns[p.graha as usize] = vp.rashi;
        }
        let nak = chart.nakshatra_of(vp.longitude());
        let name = p.graha.to_string();
        planets.insert(name.clone(), PlanetDto { position: vp.longitude(), is_retrograde: p.retrograde });
        grahas.push(VargaGrahaRow {
            graha: name,
            rashi: vp.rashi.to_string(),
            degree_in_sign: vp.degree_in_sign,
            retrograde: p.retrograde,
            nakshatra: nak.nakshatra.to_string(),
            pada: nak.pada,
            karaka: karakas[p.graha as usize].clone(),
        });
    }
    let vlagna = map(chart.lagna.longitude);
    let vlagna_nak = chart.nakshatra_of(vlagna.longitude());
    let (bav, sav) = ashtakavarga_tables(psigns, vlagna.rashi, ashtakavarga_options(&birth));
    Ok(VargaChartDto {
        code: format!("{sub} of {base}"),
        name: format!("{} of {}", sub_v.name(), base_v.name()),
        divisions: sub_v.divisions(),
        outer: outer_rows(&chart, 0.0, map)?,
        planets,
        ascendant: vlagna.longitude(),
        grahas,
        lagna: VargaLagnaDto {
            rashi: vlagna.rashi.to_string(),
            degree_in_sign: vlagna.degree_in_sign,
            nakshatra: vlagna_nak.nakshatra.to_string(),
            pada: vlagna_nak.pada,
        },
        // Sub-divisional ("mixed") charts don't surface special points/arudhas.
        special_points: Vec::new(),
        arudhas: Vec::new(),
        // Badhaka only needs the lagna sign, so it holds in mixed charts too.
        badhaka: jyotish_core::badhaka(vlagna.rashi).into(),
        aspects: Vec::new(),
        aspect_rel: Vec::new(),
        dignities: Vec::new(),
        bav,
        sav,
    })
}

/// The per-varga method table (mirrors the native menu) for the frontend.
#[tauri::command]
fn list_varga_methods() -> Vec<VargaMethodInfo> {
    VARGA_METHODS
        .iter()
        .map(|(code, methods)| VargaMethodInfo {
            varga: code.to_string(),
            methods: methods.iter().map(|(n, l, a)| (*n, l.to_string(), a.to_string())).collect(),
        })
        .collect()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
/// Turn off WebKit's "Prefer Page Rendering Updates near 60fps" flag, so page
/// rendering (painting newly scrolled-in content, animation frames) can keep
/// pace with a 120 Hz display. This is private WebKit API (the one behind
/// Safari's Develop → Feature Flags), so it does nothing if this macOS's WebKit
/// lacks it.
#[cfg(target_os = "macos")]
fn allow_full_rate_rendering(window: &tauri::WebviewWindow) {
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2::{msg_send, sel};
    use objc2_foundation::{NSArray, NSString};

    const FLAG: &str = "PreferPageRenderingUpdatesNear60FPSEnabled";
    let _ = window.with_webview(|wv| unsafe {
        let webview = wv.inner() as *mut AnyObject;
        let config: *mut AnyObject = msg_send![webview, configuration];
        let prefs: *mut AnyObject = msg_send![config, preferences];
        let Some(cls) = AnyClass::get(c"WKPreferences") else { return };
        let listable: bool = msg_send![cls, respondsToSelector: sel!(_features)];
        let settable: bool = msg_send![prefs, respondsToSelector: sel!(_setEnabled:forFeature:)];
        if !listable || !settable {
            eprintln!("[webview] feature-flag API unavailable; {FLAG} unchanged");
            return;
        }
        let features: *mut NSArray<AnyObject> = msg_send![cls, _features];
        let Some(features) = features.as_ref() else { return };
        for f in features.iter() {
            let key: *mut NSString = msg_send![&*f, key];
            if key.as_ref().is_some_and(|k| k.to_string() == FLAG) {
                let readable: bool = msg_send![prefs, respondsToSelector: sel!(_isEnabledForFeature:)];
                let read = |prefs: *mut AnyObject| -> Option<bool> {
                    readable.then(|| msg_send![prefs, _isEnabledForFeature: &*f])
                };
                let before = read(prefs);
                let _: () = msg_send![prefs, _setEnabled: false, forFeature: &*f];
                eprintln!("[webview] {FLAG}: {before:?} -> {:?}", read(prefs));
                return;
            }
        }
        eprintln!("[webview] {FLAG} not found in this WebKit");
    });
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        // Updates: the frontend checks the release manifest, downloads and
        // installs a signed update, then relaunches.
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .menu(|handle| {
            // Config lives in the native menu bar, keeping the canvas for outputs.
            let check_updates = MenuItemBuilder::with_id("check_updates", "Check for Updates…").build(handle)?;
            let app_menu = SubmenuBuilder::new(handle, "jyotish-rs")
                .about(None)
                .item(&check_updates)
                .separator()
                .hide()
                .hide_others()
                .show_all()
                .separator()
                .quit()
                .build()?;

            let new_chart =
                MenuItemBuilder::with_id("new_chart", "New Chart…").accelerator("CmdOrCtrl+N").build(handle)?;
            let open_chart =
                MenuItemBuilder::with_id("open_chart", "Open Chart…").accelerator("CmdOrCtrl+O").build(handle)?;
            let save_chart =
                MenuItemBuilder::with_id("save_chart", "Save Chart").accelerator("CmdOrCtrl+S").build(handle)?;
            #[allow(unused_mut)]
            let mut file_builder =
                SubmenuBuilder::new(handle, "File").item(&new_chart).item(&open_chart).item(&save_chart);
            // Off macOS there's no app menu to hold Check for Updates (the
            // in-app menu bar shows File, View and Calculation), so File does.
            #[cfg(not(target_os = "macos"))]
            {
                let check = MenuItemBuilder::with_id("check_updates", "Check for Updates…").build(handle)?;
                file_builder = file_builder.separator().item(&check);
            }
            let file_menu = file_builder.separator().close_window().build()?;

            let edit_menu = SubmenuBuilder::new(handle, "Edit")
                .undo()
                .redo()
                .separator()
                .cut()
                .copy()
                .paste()
                .select_all()
                .build()?;

            // Default checkmarks; the persisted selection is applied in `setup`
            // (the path resolver isn't available yet here).
            // View → Chart Style → North / South / Circle (checkable radio group).
            let mut style_items: Vec<(String, CheckMenuItem<Wry>)> = Vec::new();
            let mut style_builder = SubmenuBuilder::new(handle, "Chart Style");
            for (id, label) in [
                ("style_north", "North Indian"),
                ("style_south", "South Indian"),
                ("style_circle", "Circle (Western)"),
            ] {
                let value = id.trim_start_matches("style_"); // "north" / "south" / "circle"
                let item = CheckMenuItemBuilder::with_id(id, label).checked(value == "north").build(handle)?;
                style_builder = style_builder.item(&item);
                style_items.push((id.to_string(), item));
            }
            let style_menu = style_builder.build()?;

            // Calculation → Ayanamsa (checkable radio group; emits to the frontend).
            let ayan_defs = [
                ("Lahiri", "Lahiri"),
                ("TrueChitraPaksha", "True Chitra Paksha"),
                ("PushyaPaksha", "Pushya-Paksha (True Pushya)"),
                ("RohiniPaksha", "Rohini-Paksha (Aldebaran)"),
                ("Jagannatha", "Jagannatha (Spica, solar-system plane)"),
                ("DevaDatta", "Deva-datta"),
                ("TrueRevati", "True Revati"),
                ("TrueMula", "True Mula (Chandra Hari)"),
                ("Raman", "Raman"),
                ("Krishnamurti", "Krishnamurti (KP)"),
                ("KrishnamurtiSenthil", "Krishnamurti (KP-Senthil)"),
                ("FaganBradley", "Fagan–Bradley"),
                ("UshaShashi", "Usha–Shashi"),
                ("Yukteshwar", "Sri Yukteshwar"),
                ("SuryaSiddhanta", "Surya Siddhanta"),
                ("SuryaSiddhantaMeanSun", "Surya Siddhanta (mean Sun)"),
                ("Aryabhata", "Aryabhata"),
                ("AryabhataMeanSun", "Aryabhata (mean Sun)"),
                ("SsCitra", "SS Citra"),
                ("SsRevati", "SS Revati"),
                ("JnBhasin", "J. N. Bhasin"),
                ("DeLuce", "De Luce"),
                ("DjwhalKhul", "Djwhal Khul"),
                ("Aldebaran15Tau", "Aldebaran at 15° Taurus"),
                ("GalacticCentre0Sag", "Galactic Centre at 0° Sagittarius"),
                ("Hipparchos", "Hipparchos"),
                ("Sassanian", "Sassanian"),
            ];
            let mut ayan_items: Vec<(String, CheckMenuItem<Wry>)> = Vec::new();
            let mut ayan_builder = SubmenuBuilder::new(handle, "Ayanamsa");
            for (scheme, label) in ayan_defs {
                let id = format!("ayan:{scheme}");
                let item = CheckMenuItemBuilder::with_id(&id, label).checked(scheme == "Lahiri").build(handle)?;
                ayan_builder = ayan_builder.item(&item);
                ayan_items.push((id, item));
            }
            // The tropical zodiac, below the sidereal schemes: plain, or with
            // nakshatras kept sidereal (anchored to Spica) so they don't follow
            // the tropical signs.
            ayan_builder = ayan_builder.separator();
            for (scheme, label) in [("Tropical", "Tropical"), ("TropicalSpica", "Tropical + Spica nakshatras")] {
                let id = format!("ayan:{scheme}");
                let item = CheckMenuItemBuilder::with_id(&id, label).checked(false).build(handle)?;
                ayan_builder = ayan_builder.item(&item);
                ayan_items.push((id, item));
            }
            let ayan_menu = ayan_builder.build()?;

            // Calculation → Node → Mean / True (Rahu & Ketu model; checkable group).
            let mut node_items: Vec<(String, CheckMenuItem<Wry>)> = Vec::new();
            let mut node_builder = SubmenuBuilder::new(handle, "Node (Rahu/Ketu)");
            for (scheme, label) in [("Mean", "Mean Node"), ("True", "True Node"), ("Custom", "Custom (rectified)")]
            {
                let id = format!("node:{scheme}");
                let item = CheckMenuItemBuilder::with_id(&id, label).checked(scheme == "Mean").build(handle)?;
                node_builder = node_builder.item(&item);
                node_items.push((id, item));
            }
            let node_menu = node_builder.build()?;

            // Calculation → Varga Methods → <each varga> → <its methods> (radio groups).
            let mut varga_items: Vec<(String, CheckMenuItem<Wry>)> = Vec::new();
            let mut varga_builder = SubmenuBuilder::new(handle, "Varga Methods");
            for (code, methods) in VARGA_METHODS {
                let mut sub = SubmenuBuilder::new(handle, *code);
                for (num, label, _abbr) in *methods {
                    let id = format!("vm:{code}:{num}");
                    let item = CheckMenuItemBuilder::with_id(&id, *label).checked(*num == 1).build(handle)?;
                    sub = sub.item(&item);
                    varga_items.push((id, item));
                }
                varga_builder = varga_builder.item(&sub.build()?);
            }
            let varga_menu = varga_builder.build()?;

            // View → Chart Text Size (checkable radio group; scales chart label
            // fonts via the --vedic-font-scale CSS variable).
            let mut font_items: Vec<(String, CheckMenuItem<Wry>)> = Vec::new();
            let mut font_builder = SubmenuBuilder::new(handle, "Chart Text Size");
            for (scale, label) in [("0.85", "Small"), ("1", "Medium"), ("1.2", "Large"), ("1.4", "Extra Large")] {
                let id = format!("font:{scale}");
                let item = CheckMenuItemBuilder::with_id(&id, label).checked(scale == "1").build(handle)?;
                font_builder = font_builder.item(&item);
                font_items.push((id, item));
            }
            let font_menu = font_builder.build()?;

            // View → Chart Theme (checkable radio group; the frontend swaps the
            // chart colours by a data attribute on the document).
            let mut theme_items: Vec<(String, CheckMenuItem<Wry>)> = Vec::new();
            let mut theme_builder = SubmenuBuilder::new(handle, "Chart Theme");
            for (key, label) in [
                ("light", "Light"),
                ("dark", "Dark"),
                ("midnight", "Midnight"),
                ("ink", "Ink"),
                ("cosmic", "Cosmic"),
            ] {
                let id = format!("theme:{key}");
                let item = CheckMenuItemBuilder::with_id(&id, label).checked(key == "light").build(handle)?;
                theme_builder = theme_builder.item(&item);
                theme_items.push((id, item));
            }
            let theme_menu = theme_builder.build()?;

            // Calculation → Chara Karakas → 8 / 7 (checkable radio group).
            let mut karaka_items: Vec<(String, CheckMenuItem<Wry>)> = Vec::new();
            let mut karaka_builder = SubmenuBuilder::new(handle, "Chara Karakas");
            for (n, label) in [
                ("8", "8 Karakas (with Rahu)"),
                ("7", "7 Karakas (no PiK, K.N. Rao)"),
                ("2", "7 Karakas (PK merged with MK)"),
                ("3", "Mixed 7/8 Karakas (Parasara)"),
            ] {
                let id = format!("karaka:{n}");
                let item = CheckMenuItemBuilder::with_id(&id, label).checked(n == "8").build(handle)?;
                karaka_builder = karaka_builder.item(&item);
                karaka_items.push((id, item));
            }
            let karaka_menu = karaka_builder.build()?;

            // Calculation → Arudha Padas → method (checkable radio group), for
            // every chart; the chart card's AP button only shows/hides them.
            let mut arudha_items: Vec<(String, CheckMenuItem<Wry>)> = Vec::new();
            let mut arudha_builder = SubmenuBuilder::new(handle, "Arudha Padas");
            for (key, label) in [
                ("sign", "Sign-based (Jaimini counting)"),
                ("degree", "Degree-based (PVR reflection)"),
                ("rao", "PVR Rao Varga (lords from D1)"),
            ] {
                let id = format!("arudha:{key}");
                let item = CheckMenuItemBuilder::with_id(&id, label).checked(key == "degree").build(handle)?;
                arudha_builder = arudha_builder.item(&item);
                arudha_items.push((id, item));
            }
            let arudha_menu = arudha_builder.build()?;

            // Calculation → JHora's calculation preferences, a radio group per key.
            let mut calc_items: Vec<(String, CheckMenuItem<Wry>)> = Vec::new();
            // The zodiac, nodes, karakas and varga methods lead; JHora's
            // grouped preferences follow, then its two presets.
            // Calculation → Special Points… opens the frontend's picker for the
            // special lagnas and upagrahas drawn on the charts.
            let special_points_item =
                MenuItemBuilder::with_id("special-points", "Special Points on Charts…").build(handle)?;
            // Calculation → Uranus, Neptune and Pluto (shown alongside the grahas).
            let outer_item = CheckMenuItemBuilder::with_id("outer-planets", "Uranus, Neptune and Pluto")
                .checked(false)
                .build(handle)?;
            let mut calc_builder = SubmenuBuilder::new(handle, "Calculation")
                .item(&ayan_menu)
                .item(&node_menu)
                .item(&karaka_menu)
                .item(&arudha_menu)
                .item(&varga_menu)
                .item(&special_points_item)
                .item(&outer_item)
                .separator();
            let mut groups: Vec<&str> = Vec::new();
            for p in CALC_PREFS {
                if !groups.contains(&p.0) {
                    groups.push(p.0);
                }
            }
            for group in groups {
                let mut gsub = SubmenuBuilder::new(handle, group);
                for (_, key, label, choices, default) in CALC_PREFS.iter().filter(|p| p.0 == group) {
                    let mut sub = SubmenuBuilder::new(handle, *label);
                    for (value, text) in *choices {
                        let id = format!("calc:{key}:{value}");
                        let item =
                            CheckMenuItemBuilder::with_id(&id, *text).checked(value == default).build(handle)?;
                        sub = sub.item(&item);
                        calc_items.push((id, item));
                    }
                    gsub = gsub.item(&sub.build()?);
                }
                calc_builder = calc_builder.item(&gsub.build()?);
            }
            let preset_default =
                MenuItemBuilder::with_id("preset:default", "Restore JHora's Default Calculation Options")
                    .build(handle)?;
            let preset_author = MenuItemBuilder::with_id(
                "preset:author",
                "Set Calculation Options as Recommended by JHora's Author",
            )
            .build(handle)?;
            let calc_menu = calc_builder.separator().item(&preset_default).item(&preset_author).build()?;

            // View → what the chart labels show besides each body's degree.
            let label_nakshatras =
                CheckMenuItemBuilder::with_id("label-nakshatras", "Nakshatras Instead of Signs")
                    .checked(false)
                    .build(handle)?;
            let label_karakas = CheckMenuItemBuilder::with_id("label-karakas", "Chara Karakas on Charts")
                .checked(false)
                .build(handle)?;
            let planet_symbols =
                CheckMenuItemBuilder::with_id("planet-symbols", "Planet Symbols").checked(false).build(handle)?;

            handle.manage(MenuChecks {
                style: style_items,
                ayanamsa: ayan_items,
                node: node_items,
                varga: varga_items,
                font: font_items,
                karaka: karaka_items,
                arudha: arudha_items,
                calc: calc_items,
                outer: outer_item.clone(),
                label_nakshatras: label_nakshatras.clone(),
                label_karakas: label_karakas.clone(),
                planet_symbols: planet_symbols.clone(),
                chart_theme: theme_items,
            });

            // View holds only display options; everything that changes the
            // calculation lives under Calculation.
            let view_menu = SubmenuBuilder::new(handle, "View")
                .item(&style_menu)
                .item(&font_menu)
                .item(&theme_menu)
                .separator()
                .item(&label_nakshatras)
                .item(&label_karakas)
                .item(&planet_symbols)
                .build()?;

            handle.manage(NavMenus { file: file_menu.clone(), view: view_menu.clone(), calc: calc_menu.clone() });

            let window_menu = SubmenuBuilder::new(handle, "Window").minimize().separator().fullscreen().build()?;

            MenuBuilder::new(handle)
                .items(&[&app_menu, &file_menu, &edit_menu, &view_menu, &calc_menu, &window_menu])
                .build()
        })
        .setup(|app| {
            #[cfg(target_os = "macos")]
            if let Some(w) = app.get_webview_window("main") {
                allow_full_rate_rendering(&w);
            }

            // Point the Swiss Ephemeris at the bundled .se1 data files so charts
            // use the full ephemeris instead of the Moshier fallback.
            let ephe = app.path().resolve("ephe", tauri::path::BaseDirectory::Resource);
            match ephe {
                Ok(dir) if dir.join("semo_18.se1").exists() => {
                    if let Some(path) = dir.to_str() {
                        jyotish_ephemeris::set_ephemeris_path(path);
                        eprintln!("[ephemeris] full Swiss Ephemeris loaded from {path}");
                    }
                }
                Ok(dir) => {
                    eprintln!("[ephemeris] .se1 files not found at {} — using Moshier fallback", dir.display())
                }
                Err(e) => eprintln!("[ephemeris] resource dir unresolved ({e}) — using Moshier fallback"),
            }

            // The in-app menu bar replaces the in-window menu bar on Windows;
            // hidden, its keyboard shortcuts still work. (macOS keeps its
            // menu bar at the top of the screen, as Mac apps do.)
            #[cfg(not(target_os = "macos"))]
            for w in app.webview_windows().values() {
                let _ = w.hide_menu();
            }

            // Path resolver is ready here, so apply the persisted selection to
            // the (default-checked) menu items.
            let (style, ayan, node, vargas, font, karaka, calc) = saved_selection(app.handle());
            let checks = app.state::<MenuChecks>();
            check_only(&checks.style, &format!("style_{style}"));
            check_only(&checks.ayanamsa, &format!("ayan:{ayan}"));
            check_only(&checks.node, &format!("node:{node}"));
            check_only(&checks.font, &format!("font:{font}"));
            check_only(&checks.karaka, &format!("karaka:{karaka}"));
            // Each varga defaults to method 1; apply any persisted overrides.
            for (code, _) in VARGA_METHODS {
                let m = vargas.get(*code).copied().unwrap_or(1);
                check_varga(&checks.varga, &format!("vm:{code}:{m}"));
            }
            for (_, key, _, _, default) in CALC_PREFS {
                let v = calc.get(*key).copied().unwrap_or(*default);
                check_varga(&checks.calc, &format!("calc:{key}:{v}"));
            }
            // A fresh install starts with the default charts.
            if let Err(e) = config_dir(app.handle()).and_then(|d| seed_default_charts(&d)) {
                eprintln!("[charts] couldn't add the default charts: {e}");
            }
            let saved: AppSettings =
                config_dir(app.handle()).and_then(|d| read_json(&d.join("settings.json"))).unwrap_or_default();
            let _ = checks.outer.set_checked(saved.outer_planets.unwrap_or(false));
            let _ = checks.label_nakshatras.set_checked(saved.chart_nakshatras.unwrap_or(false));
            let _ = checks.label_karakas.set_checked(saved.chart_karakas.unwrap_or(false));
            let _ = checks.planet_symbols.set_checked(saved.planet_symbols.unwrap_or(false));
            check_only(&checks.chart_theme, &format!("theme:{}", saved.chart_theme.as_deref().unwrap_or("light")));
            check_only(&checks.arudha, &format!("arudha:{}", saved.arudha_mode.as_deref().unwrap_or("degree")));
            Ok(())
        })
        .on_menu_event(|app, event| handle_menu(app, event.id().as_ref()))
        .invoke_handler(tauri::generate_handler![
            nav_menu_model,
            activate_nav_item,
            cast_chart,
            transit_chart,
            check_dst_warning,
            search_cities,
            search_ephemeris,
            list_dashas,
            list_nakshatras,
            list_varga_methods,
            node_span,
            check_node_menu,
            mixed_chart,
            lagna_transit,
            tithi_pravesha,
            tajaka_chart,
            progressed_chart,
            get_dasha,
            expand_dasha,
            assess_conditional_dashas,
            list_rasi_dashas,
            get_patyayini,
            get_shadbala,
            graha_details,
            pushkara_table,
            get_chakras,
            get_bhava_chalit,
            get_yogas,
            rasi_dasha_strengths,
            get_rasi_dasha,
            load_settings,
            save_settings,
            list_charts,
            save_chart,
            delete_chart,
            analyze_category,
            list_categories,
            save_categories,
            rename_category
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
