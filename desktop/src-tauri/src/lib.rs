//! Tauri backend for jyotish-rs: exposes the calculation engine to the UI.

use std::collections::BTreeMap;

use jyotish_chart::cast_chart as engine_cast;
use jyotish_core::{Nakshatra, Rashi, Varga, VargaPlacements};
use jyotish_service::*;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::menu::{CheckMenuItem, CheckMenuItemBuilder, MenuBuilder, MenuItemBuilder, Submenu, SubmenuBuilder};
use tauri::{AppHandle, Emitter, Manager, Wry};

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

/// Tick a Node menu item (`"Mean"`, `"True"` or `"Custom"`) when the choice is
/// made outside the menu, e.g. by the rectified-node slider.
#[tauri::command]
fn check_node_menu(checks: tauri::State<MenuChecks>, node: String) {
    check_only(&checks.node, &format!("node:{node}"));
}

#[tauri::command]
fn node_span(birth: BirthInput) -> Result<NodeSpan, String> {
    jyotish_service::node_span(birth)
}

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
    jyotish_service::check_dst_warning(timezone, year, month, day, hour, minute, second, calendar)
}

#[tauri::command]
fn cast_chart(birth: BirthInput) -> Result<ChartResponse, String> {
    jyotish_service::cast_chart(birth)
}

#[tauri::command]
fn transit_chart(natal: BirthInput, at: TransitAt) -> Result<TransitResponse, String> {
    jyotish_service::transit_chart(natal, at)
}

#[tauri::command]
fn list_dashas() -> Vec<DashaInfo> {
    jyotish_service::list_dashas()
}

#[tauri::command]
fn list_nakshatras() -> Vec<String> {
    jyotish_service::list_nakshatras()
}

#[tauri::command]
async fn search_ephemeris(input: EphemerisSearchInput) -> Result<Vec<EphemerisMatch>, String> {
    tauri::async_runtime::spawn_blocking(move || jyotish_service::search_ephemeris(input))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn get_dasha(birth: BirthInput, dasha: String, opts: DashaOpts) -> Result<Vec<DashaSpanDto>, String> {
    jyotish_service::get_dasha(birth, dasha, opts)
}

#[tauri::command]
fn expand_dasha(
    birth: BirthInput,
    dasha: String,
    opts: DashaOpts,
    span_start: f64,
    span_end: f64,
    lord: String,
) -> Result<Vec<DashaSpanDto>, String> {
    jyotish_service::expand_dasha(birth, dasha, opts, span_start, span_end, lord)
}

#[tauri::command]
fn assess_conditional_dashas(
    birth: BirthInput,
    varga: String,
    house_rule: Option<String>,
) -> Result<ConditionalAssessmentDto, String> {
    jyotish_service::assess_conditional_dashas(birth, varga, house_rule)
}

#[tauri::command]
fn list_rasi_dashas() -> Vec<String> {
    jyotish_service::list_rasi_dashas()
}

#[tauri::command]
fn get_rasi_dasha(
    birth: BirthInput,
    system: String,
    annual_days: Option<f64>,
    overrides: Option<RasiOverridesDto>,
    varga: Option<String>,
    graha_options: Option<GrahaOptionsDto>,
) -> Result<Vec<RasiMahaDto>, String> {
    jyotish_service::get_rasi_dasha(birth, system, annual_days, overrides, varga, graha_options)
}

#[tauri::command]
fn rasi_dasha_strengths(
    birth: BirthInput,
    system: String,
    varga: Option<String>,
) -> Result<RasiStrengthsDto, String> {
    jyotish_service::rasi_dasha_strengths(birth, system, varga)
}

#[tauri::command]
fn get_patyayini(birth: BirthInput, annual_days: Option<f64>) -> Result<Vec<RasiMahaDto>, String> {
    jyotish_service::get_patyayini(birth, annual_days)
}

#[tauri::command]
fn get_shadbala(birth: BirthInput) -> Result<ShadbalaResponse, String> {
    jyotish_service::get_shadbala(birth)
}

#[tauri::command]
fn get_yogas(birth: BirthInput, varga: Option<String>, houses: Option<String>) -> Result<Vec<YogaRow>, String> {
    jyotish_service::get_yogas(birth, varga, houses)
}

#[tauri::command]
fn get_bhava_chalit(birth: BirthInput, varga: String) -> Result<Vec<BhavaBodyDto>, String> {
    jyotish_service::get_bhava_chalit(birth, varga)
}

#[tauri::command]
fn get_chakras(birth: BirthInput) -> Result<ChakrasResponse, String> {
    jyotish_service::get_chakras(birth)
}

#[tauri::command]
fn graha_details(birth: BirthInput) -> Result<Vec<GrahaDetailRow>, String> {
    jyotish_service::graha_details(birth)
}

#[tauri::command]
fn deities_for(varga: String, longitudes: Vec<f64>) -> Result<Vec<Option<DeityDto>>, String> {
    jyotish_service::deities_for(&varga, &longitudes)
}

#[tauri::command]
fn deity_options() -> DeityOptions {
    jyotish_service::deity_options()
}

#[tauri::command]
fn pushkara_table(birth: BirthInput, varga: Option<String>) -> Result<Vec<PushkaraSignDto>, String> {
    jyotish_service::pushkara_table(birth, varga)
}

#[tauri::command]
fn search_cities(query: String, limit: Option<usize>) -> Vec<CityDto> {
    jyotish_service::search_cities(query, limit)
}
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
    /// Chart colours: "match" (follow the app theme; the default), "light",
    /// "dark", "midnight", "ink", "cosmic" or "parchment".
    #[serde(default)]
    chart_theme: Option<String>,
    /// Whole-app colours: "system" (follow the OS; the default), "parchment",
    /// "saffron", "lotus", "midnight", "tulsi" or "eclipse".
    #[serde(default)]
    theme: Option<String>,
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
    /// View → Theme (a radio group).
    app_theme: Vec<(String, CheckMenuItem<Wry>)>,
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
        _ if id.starts_with("apptheme:") => {
            let checks = app.state::<MenuChecks>();
            check_only(&checks.app_theme, id);
            // Picking a theme makes the charts match it again.
            check_only(&checks.chart_theme, "theme:match");
            let _ = app.emit("menu-app-theme", &id["apptheme:".len()..]);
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

#[tauri::command]
fn lagna_transit(birth: BirthInput, varga: String, base: Option<String>) -> Result<LagnaTransit, String> {
    jyotish_service::lagna_transit(birth, varga, base)
}

#[tauri::command]
fn progressed_chart(
    birth: BirthInput,
    at: TransitAt,
    opts: ProgressionOpts,
) -> Result<ProgressionResponse, String> {
    jyotish_service::progressed_chart(birth, at, opts)
}

#[tauri::command]
fn tithi_pravesha(birth: BirthInput, year: i32) -> Result<TithiPraveshaResponse, String> {
    jyotish_service::tithi_pravesha(birth, year)
}

#[tauri::command]
fn tajaka_chart(
    birth: BirthInput,
    year: i32,
    opts: Option<TajakaOpts>,
    month: Option<u32>,
) -> Result<TajakaResponse, String> {
    jyotish_service::tajaka_chart(birth, year, opts, month)
}

#[tauri::command]
fn mixed_chart(birth: BirthInput, base: String, sub: String) -> Result<VargaChartDto, String> {
    jyotish_service::mixed_chart(birth, base, sub)
}

#[tauri::command]
fn list_varga_methods() -> Vec<VargaMethodInfo> {
    jyotish_service::list_varga_methods()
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
                ("match", "Match Theme"),
                ("light", "Light"),
                ("dark", "Dark"),
                ("midnight", "Midnight"),
                ("ink", "Ink"),
                ("cosmic", "Cosmic"),
                ("parchment", "Parchment"),
                ("saffron", "Saffron"),
                ("lotus", "Lotus"),
                ("tulsi", "Tulsi"),
                ("eclipse", "Eclipse"),
            ] {
                let id = format!("theme:{key}");
                let item = CheckMenuItemBuilder::with_id(&id, label).checked(key == "match").build(handle)?;
                theme_builder = theme_builder.item(&item);
                theme_items.push((id, item));
            }
            let theme_menu = theme_builder.build()?;

            // View → Theme: the whole app's colours (checkable radio group).
            let mut app_theme_items: Vec<(String, CheckMenuItem<Wry>)> = Vec::new();
            let mut app_theme_builder = SubmenuBuilder::new(handle, "Theme");
            for (key, label) in [
                ("system", "System"),
                ("parchment", "Parchment"),
                ("saffron", "Saffron"),
                ("lotus", "Lotus"),
                ("midnight", "Midnight"),
                ("tulsi", "Tulsi"),
                ("eclipse", "Eclipse"),
            ] {
                let id = format!("apptheme:{key}");
                let item = CheckMenuItemBuilder::with_id(&id, label).checked(key == "system").build(handle)?;
                app_theme_builder = app_theme_builder.item(&item);
                app_theme_items.push((id, item));
            }
            let app_theme_menu = app_theme_builder.build()?;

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
                app_theme: app_theme_items,
            });

            // View holds only display options; everything that changes the
            // calculation lives under Calculation.
            let view_menu = SubmenuBuilder::new(handle, "View")
                .item(&style_menu)
                .item(&font_menu)
                .item(&app_theme_menu)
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
            check_only(&checks.chart_theme, &format!("theme:{}", saved.chart_theme.as_deref().unwrap_or("match")));
            check_only(&checks.app_theme, &format!("apptheme:{}", saved.theme.as_deref().unwrap_or("system")));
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
            deities_for,
            deity_options,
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

#[cfg(test)]
mod tests {
    use super::*;
    use jyotish_core::Ayanamsa;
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
    fn old_settings_without_node_blend_load() {
        let s: AppSettings = serde_json::from_str(r#"{"node":"True"}"#).unwrap();
        assert_eq!(s.node_blend, None);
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
