//! Ephemeris layer for jyotish-rs.
//!
//! Wraps the Swiss Ephemeris (via the [`sweph`] crate) to produce **sidereal**
//! planetary positions for the jyotish engine. The Swiss Ephemeris applies the
//! chosen ayanamsa internally, so this layer hands back sidereal longitudes
//! ready to be resolved into rashis, nakshatras, and padas by `jyotish-core`.
//!
//! # Units and time
//!
//! All positions are ecliptic longitudes in degrees within `[0, 360)`. All
//! times are **Universal Time (UT)**; see [`julian_day_ut`].
//!
//! # A note on global state
//!
//! The Swiss Ephemeris keeps the active ayanamsa in process-global state. The
//! functions here set it from [`Settings`] before each computation. In a
//! multi-threaded program that computes charts with *different* ayanamsas
//! concurrently, serialize those calls; a typical single-user desktop app has
//! nothing to worry about.
//!
//! # Data files
//!
//! No Swiss Ephemeris data files are required: when `.se1` files are absent the
//! backend transparently falls back to its built-in Moshier analytical
//! ephemeris (accurate to about an arcsecond). Drop `.se1` files in and set the
//! path to get full precision later.

mod error;
mod time;

pub use error::EphemerisError;
pub use time::julian_day_ut;

// Re-export the dasha types so callers get the whole chart pipeline from here.
pub use jyotish_core::{scheme_by_name, DashaScheme, DashaSpan, Nakshatra, TrueDasha, SCHEMES};

use jyotish_core::{normalize_degrees, Ayanamsa, Graha, NakshatraPosition, Rashi};

/// Result alias for this crate.
pub type Result<T> = std::result::Result<T, EphemerisError>;

/// Which lunar-node model to use for Rahu and Ketu.
///
/// Jyotish traditionally uses the **mean** node, which is why it is the default
/// here. Note that Jagannatha Hora reports the *true* node — charts compared
/// against it need [`NodeModel::True`], or Rahu and Ketu disagree by up to
/// ~1.8°, enough to cross a sign boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeModel {
    /// Mean lunar node (smoothed) — the jyotish default.
    Mean,
    /// True (osculating) lunar node.
    True,
}

/// Which ephemeris source to request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// Swiss Ephemeris data files. **Requires the `.se1` files to be present**
    /// (set the path with the C library first). Without them the C library's
    /// silent Moshier fallback is not fully graceful — e.g. a true-star
    /// ayanamsa (True Chitra/Pushya) combined with the osculating true node
    /// errors — so prefer [`Source::Moshier`] until data files are bundled.
    SwissWithFallback,
    /// The built-in Moshier analytical ephemeris (no data files). Accurate to
    /// well under an arcsecond for our purposes and robust across all
    /// ayanamsa/node combinations.
    Moshier,
}

/// Configuration for a set of computations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    /// Ayanamsa used to obtain sidereal longitudes.
    pub ayanamsa: Ayanamsa,
    /// Node model for Rahu/Ketu.
    pub node: NodeModel,
    /// Ephemeris source.
    pub source: Source,
}

impl Default for Settings {
    /// Lahiri ayanamsa, mean node, and Swiss-with-Moshier-fallback: full Swiss
    /// Ephemeris once [`set_ephemeris_path`] has been called, otherwise the
    /// robust built-in Moshier ephemeris.
    fn default() -> Self {
        Settings {
            ayanamsa: Ayanamsa::Lahiri,
            node: NodeModel::Mean,
            source: Source::SwissWithFallback,
        }
    }
}

/// The computed position of a graha at a moment in UT.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GrahaPosition {
    /// Which graha this is.
    pub graha: Graha,
    /// Sidereal ecliptic longitude in degrees, `[0, 360)`.
    pub longitude: f64,
    /// Longitudinal speed in degrees per day (negative when retrograde).
    pub speed: f64,
    /// Whether the graha is retrograde (moving backward through the zodiac).
    pub retrograde: bool,
    /// The rashi (sign) containing the longitude.
    pub rashi: Rashi,
    /// The nakshatra and pada containing the longitude.
    pub nakshatra: NakshatraPosition,
}

impl GrahaPosition {
    /// Degrees traversed into the current rashi, `[0, 30)`.
    pub fn degrees_in_rashi(&self) -> f64 {
        self.longitude.rem_euclid(360.0) % 30.0
    }
}

/// The ascendant (lagna) — the rising point of the sidereal ecliptic.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lagna {
    /// Sidereal ecliptic longitude of the ascendant, `[0, 360)`.
    pub longitude: f64,
    /// The rashi containing the ascendant — the lagna sign.
    pub rashi: Rashi,
    /// The nakshatra and pada containing the ascendant.
    pub nakshatra: NakshatraPosition,
}

// --- internal mapping helpers ------------------------------------------------

/// The Swiss Ephemeris sidereal-mode id (`SE_SIDM_*`) for each ayanamsa. The
/// safe `sweph` enum exposes only a handful, so we set every mode through raw
/// FFI (`swe_set_sid_mode`) for one uniform path. Ids verified against
/// pyswisseph's `SIDM_*` constants.
fn raw_sid_mode(a: Ayanamsa) -> std::os::raw::c_int {
    match a {
        Ayanamsa::FaganBradley => 0,
        Ayanamsa::Lahiri => 1,
        Ayanamsa::Raman => 3,
        Ayanamsa::UshaShashi => 4,
        Ayanamsa::Krishnamurti => 5,
        Ayanamsa::Yukteshwar => 7,
        Ayanamsa::SuryaSiddhanta => 21,
        Ayanamsa::SuryaSiddhantaMeanSun => 22,
        Ayanamsa::Aryabhata => 23,
        Ayanamsa::AryabhataMeanSun => 24,
        Ayanamsa::SsRevati => 25,
        Ayanamsa::SsCitra => 26,
        Ayanamsa::TrueChitraPaksha => 27,
        Ayanamsa::TrueRevati => 28,
        Ayanamsa::PushyaPaksha => 29,
        Ayanamsa::TrueMula => 35,
        Ayanamsa::KrishnamurtiSenthil => 45,
    }
}

fn node_body(node: NodeModel) -> sweph::Body {
    match node {
        NodeModel::Mean => sweph::Body::MeanNode,
        NodeModel::True => sweph::Body::TrueNode,
    }
}

/// The Swiss Ephemeris body for a graha, or `None` for Ketu (which is derived
/// as the point opposite Rahu rather than being a body in its own right).
fn graha_body(graha: Graha, node: NodeModel) -> Option<sweph::Body> {
    use sweph::Body;
    Some(match graha {
        Graha::Sun => Body::Sun,
        Graha::Moon => Body::Moon,
        Graha::Mars => Body::Mars,
        Graha::Mercury => Body::Mercury,
        Graha::Jupiter => Body::Jupiter,
        Graha::Venus => Body::Venus,
        Graha::Saturn => Body::Saturn,
        Graha::Rahu => node_body(node),
        Graha::Ketu => return None,
    })
}

/// Whether Swiss Ephemeris `.se1` data files have been made available via
/// [`set_ephemeris_path`]. Until they are, `SwissWithFallback` stays on Moshier
/// (the C library's silent SWISS→Moshier fallback is not fully graceful).
static EPHE_AVAILABLE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Point the Swiss Ephemeris at a directory of `.se1` data files. Once set,
/// [`Source::SwissWithFallback`] computes from the full Swiss Ephemeris; until
/// then it uses the robust built-in Moshier ephemeris.
pub fn set_ephemeris_path(path: &str) {
    sweph::set_ephe_path(path);
    EPHE_AVAILABLE.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// Whether the full Swiss Ephemeris data files have been loaded (else positions
/// come from the built-in Moshier fallback, ~arcsecond precision).
pub fn ephemeris_available() -> bool {
    EPHE_AVAILABLE.load(std::sync::atomic::Ordering::Relaxed)
}

fn flags_for(source: Source) -> sweph::Flags {
    // TRUE_POSITIONS gives the geometric position — where the body actually is
    // — rather than the apparent position the Swiss Ephemeris returns by
    // default, which adds light-time, aberration and gravitational deflection
    // to show where it is *seen* from Earth. Jyotish reckons from the former,
    // and Jagannatha Hora agrees: see `tests/jhora_reference.rs` in
    // `jyotish-chart`, where two charts fourteen years apart match JHora to
    // under an arcsecond this way and are wrong by 5–50" without it.
    //
    // The ascendant is unaffected — it is a direction, not a body, so no
    // light-time or aberration applies to it (and the C houses path ignores
    // this flag regardless).
    let base = sweph::Flags::SIDEREAL | sweph::Flags::TRUE_POSITIONS;
    let use_swiss = matches!(source, Source::SwissWithFallback)
        && EPHE_AVAILABLE.load(std::sync::atomic::Ordering::Relaxed);
    if use_swiss {
        base | sweph::Flags::SWISS
    } else {
        base | sweph::Flags::MOSHIER
    }
}

/// Set the process-global sidereal mode from settings. Must be called before
/// any sidereal calc/houses call.
///
/// Like all sidereal mode state, this is process-global; the crate docs note
/// that concurrent charts with *different* ayanamsas must be serialized.
fn apply_sidereal_mode(ayanamsa: Ayanamsa) -> Result<()> {
    // Raw FFI for every mode; our calc path (`sweph::calc_with` with SIDEREAL)
    // reads this process-global sidereal mode.
    unsafe {
        sweph_sys::swe_set_sid_mode(raw_sid_mode(ayanamsa), 0.0, 0.0);
    }
    Ok(())
}

fn make_position(graha: Graha, longitude: f64, speed: f64) -> GrahaPosition {
    let longitude = normalize_degrees(longitude);
    GrahaPosition {
        graha,
        longitude,
        speed,
        retrograde: speed < 0.0,
        rashi: Rashi::from_longitude(longitude),
        nakshatra: NakshatraPosition::from_longitude(longitude),
    }
}

/// Compute one graha, assuming the sidereal mode has already been set.
fn calc_graha(jd_ut: f64, graha: Graha, node: NodeModel, flags: sweph::Flags) -> Result<GrahaPosition> {
    match graha_body(graha, node) {
        Some(body) => {
            let pos = sweph::calc_with(jd_ut, body, flags)?;
            Ok(make_position(graha, pos.longitude, pos.speed_longitude))
        }
        None => {
            // Ketu: opposite Rahu. Shares Rahu's speed (they move together).
            let rahu = sweph::calc_with(jd_ut, node_body(node), flags)?;
            Ok(make_position(Graha::Ketu, rahu.longitude + 180.0, rahu.speed_longitude))
        }
    }
}

// --- public API --------------------------------------------------------------

/// Compute a single graha's sidereal position at a Julian Day (UT).
pub fn graha_position(jd_ut: f64, graha: Graha, settings: Settings) -> Result<GrahaPosition> {
    apply_sidereal_mode(settings.ayanamsa)?;
    calc_graha(jd_ut, graha, settings.node, flags_for(settings.source))
}

/// Compute all nine grahas at a Julian Day (UT), in the conventional order
/// ([`Graha::ALL`]).
pub fn compute_grahas(jd_ut: f64, settings: Settings) -> Result<Vec<GrahaPosition>> {
    apply_sidereal_mode(settings.ayanamsa)?;
    let flags = flags_for(settings.source);
    Graha::ALL
        .iter()
        .map(|&g| calc_graha(jd_ut, g, settings.node, flags))
        .collect()
}

/// Compute the ascendant (lagna) for a Julian Day (UT) and geographic position
/// (degrees; north and east positive).
///
/// The ascendant longitude is independent of house system; whole-sign houses
/// (the jyotish norm) are used internally.
pub fn lagna(jd_ut: f64, latitude: f64, longitude: f64, settings: Settings) -> Result<Lagna> {
    apply_sidereal_mode(settings.ayanamsa)?;
    let houses = sweph::houses_with(
        jd_ut,
        latitude,
        longitude,
        sweph::HouseSystem::WholeSign,
        sweph::Flags::SIDEREAL,
    )?;
    let asc = normalize_degrees(houses.ascendant);
    Ok(Lagna {
        longitude: asc,
        rashi: Rashi::from_longitude(asc),
        nakshatra: NakshatraPosition::from_longitude(asc),
    })
}

// `swe_rise_trans` and its `SE_CALC_*` flags are compiled into the linked Swiss
// Ephemeris C library (swecl.c) but are not declared by the hand-written
// `sweph-sys` bindings, so we declare the single entry point we need here.
const SE_CALC_RISE: std::os::raw::c_int = 1;
const SE_CALC_SET: std::os::raw::c_int = 2;
// SE_BIT_HINDU_RISING = SE_BIT_DISC_CENTER | SE_BIT_NO_REFRACTION |
// SE_BIT_GEOCTR_NO_ECL_LAT (256 | 512 | 128): centre of the disc at the
// geometric horizon, no refraction. The book recommends upper-limb, but JHora's
// GUI actually uses this disc-centre convention (matched empirically), so the
// time-based points and the Vara agree with it.
const SE_BIT_HINDU_RISING: std::os::raw::c_int = 256 | 512 | 128;

extern "C" {
    fn swe_rise_trans(
        tjd_ut: std::os::raw::c_double,
        ipl: std::os::raw::c_int,
        starname: *mut std::os::raw::c_char,
        epheflag: std::os::raw::c_int,
        rsmi: std::os::raw::c_int,
        geopos: *mut std::os::raw::c_double,
        atpress: std::os::raw::c_double,
        attemp: std::os::raw::c_double,
        tret: *mut std::os::raw::c_double,
        serr: *mut std::os::raw::c_char,
    ) -> std::os::raw::c_int;
}

/// The next sunrise / sunset after a moment, as Julian Days (UT).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RiseSet {
    /// Next sunrise strictly after the query instant, or `None` if the Sun is
    /// circumpolar (no rise in the search window — polar day/night).
    pub sunrise: Option<f64>,
    /// Next sunset strictly after the query instant, or `None` if circumpolar.
    pub sunset: Option<f64>,
}

/// The raw ephemeris flag for rise/set. Sunrise is ayanamsa-independent, so this
/// is the plain Swiss/Moshier flag with NO sidereal bit.
fn rise_ephe_flag(source: Source) -> i32 {
    let use_swiss = matches!(source, Source::SwissWithFallback)
        && EPHE_AVAILABLE.load(std::sync::atomic::Ordering::Relaxed);
    let flag = if use_swiss {
        sweph_sys::SEFLG_SWIEPH
    } else {
        sweph_sys::SEFLG_MOSEPH
    };
    flag as i32
}

/// One `swe_rise_trans` call. `rsmi` selects rise vs set (`SE_CALC_RISE` /
/// `SE_CALC_SET`). Returns `Ok(None)` when the event does not occur
/// (circumpolar), `Ok(Some(jd))` otherwise.
fn rise_trans(
    jd_ut: f64,
    latitude: f64,
    longitude: f64,
    rsmi: i32,
    epheflag: i32,
) -> Result<Option<f64>> {
    let mut geopos = [longitude, latitude, 0.0f64];
    let mut tret = [0.0f64; 3];
    let mut serr = [0 as std::os::raw::c_char; 256];
    // Swiss Ephemeris: OK(0) on success, -2 if the event does not occur
    // (circumpolar), ERR(-1) on error.
    let ret = unsafe {
        swe_rise_trans(
            jd_ut,
            sweph_sys::SE_SUN,
            std::ptr::null_mut(),
            epheflag,
            rsmi,
            geopos.as_mut_ptr(),
            0.0,
            0.0,
            tret.as_mut_ptr(),
            serr.as_mut_ptr(),
        )
    };
    if ret == -2 {
        Ok(None)
    } else if ret < 0 {
        Err(EphemerisError::Backend(
            "failed to compute sunrise/sunset".into(),
        ))
    } else {
        Ok(Some(tret[0]))
    }
}

/// The next sunrise and next sunset strictly after `jd_ut` at a location
/// (degrees; north and east positive). Works with both the Swiss and Moshier
/// sources, so it does not require the `.se1` data files.
pub fn sun_rise_set(
    jd_ut: f64,
    latitude: f64,
    longitude: f64,
    settings: Settings,
) -> Result<RiseSet> {
    let epheflag = rise_ephe_flag(settings.source);
    let sunrise = rise_trans(jd_ut, latitude, longitude, SE_CALC_RISE | SE_BIT_HINDU_RISING, epheflag)?;
    let sunset = rise_trans(jd_ut, latitude, longitude, SE_CALC_SET | SE_BIT_HINDU_RISING, epheflag)?;
    Ok(RiseSet { sunrise, sunset })
}

/// The ayanamsa value (tropical minus sidereal longitude, in degrees) at a
/// Julian Day (UT).
pub fn ayanamsa_value(jd_ut: f64, ayanamsa: Ayanamsa) -> Result<f64> {
    let mut daya = 0.0f64;
    let mut serr = [0 as std::os::raw::c_char; 256];
    // set mode + query under one call sequence (single-threaded cast).
    let ret = unsafe {
        sweph_sys::swe_set_sid_mode(raw_sid_mode(ayanamsa), 0.0, 0.0);
        sweph_sys::swe_get_ayanamsa_ex_ut(
            jd_ut,
            sweph_sys::SEFLG_SWIEPH,
            &mut daya,
            serr.as_mut_ptr(),
        )
    };
    if ret < 0 {
        return Err(EphemerisError::Backend(format!(
            "failed to compute {ayanamsa} ayanamsa"
        )));
    }
    Ok(daya)
}

/// Build a [`TrueDasha`] context for a birth: the Sun's **actual** sidereal
/// motion drives period lengths (the Jagannatha Hora default). Validates the
/// ayanamsa up front so the Sun closure cannot fail during root-finding.
///
/// `moon_longitude` is the natal sidereal Moon longitude (from
/// [`graha_position`]); the Sun is computed internally at the same `settings`.
fn true_dasha(
    scheme: &'static DashaScheme,
    jd_ut: f64,
    moon_longitude: f64,
    settings: Settings,
    seed: Nakshatra,
    backward: bool,
    annual_days: Option<f64>,
) -> Result<TrueDasha<impl Fn(f64) -> f64>> {
    let _ = graha_position(jd_ut, Graha::Sun, settings)?;
    let sun_at = move |jd: f64| {
        graha_position(jd, Graha::Sun, settings)
            .expect("sun position (settings validated above)")
            .longitude
    };
    let td = TrueDasha::new_with(scheme, moon_longitude, jd_ut, sun_at, seed, backward);
    // Annual charts (Tithi Pravesha) consolidate the whole cycle into the given
    // number of days (this annual chart to the next) on a linear timeline.
    Ok(match annual_days {
        Some(days) => td.consolidated(days),
        None => td,
    })
}

/// The mahadashas of `scheme` for a birth (actual solar motion). `moon_longitude`
/// is the seed-point longitude (any body in any divisional chart); `seed` /
/// `backward` override the scheme's default nakshatra ownership and direction.
pub fn dasha_mahadashas(
    scheme: &'static DashaScheme,
    jd_ut: f64,
    moon_longitude: f64,
    settings: Settings,
    seed: Nakshatra,
    backward: bool,
    annual_days: Option<f64>,
) -> Result<Vec<DashaSpan>> {
    Ok(true_dasha(scheme, jd_ut, moon_longitude, settings, seed, backward, annual_days)?.mahadashas())
}

/// The sub-periods of the dasha period `[span_start, span_end]` ruled by `lord`
/// — for lazy drill-down (antardasha, pratyantardasha, and deeper).
pub fn dasha_subdivide(
    scheme: &'static DashaScheme,
    jd_ut: f64,
    moon_longitude: f64,
    settings: Settings,
    seed: Nakshatra,
    backward: bool,
    annual_days: Option<f64>,
    span_start: f64,
    span_end: f64,
    lord: Graha,
) -> Result<Vec<DashaSpan>> {
    Ok(true_dasha(scheme, jd_ut, moon_longitude, settings, seed, backward, annual_days)?
        .subdivide(span_start, span_end, lord))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Mutex, MutexGuard};

    /// The Swiss Ephemeris sidereal mode is process-global, so tests that set
    /// it (any that compute positions/ayanamsa) must run one at a time.
    static SIDEREAL_LOCK: Mutex<()> = Mutex::new(());
    fn serial() -> MutexGuard<'static, ()> {
        SIDEREAL_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The bundled full Swiss Ephemeris covers historical dates. `#[ignore]`d
    /// because it sets the process-global ephemeris path (Swiss instead of the
    /// default Moshier); run explicitly with `--ignored`. A year-1000 chart
    /// needs the `sepl_06`/`semo_06` blocks that this feature added.
    #[test]
    #[ignore]
    fn bundled_swiss_covers_historical_dates() {
        let _g = serial();
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../desktop/src-tauri/ephe");
        set_ephemeris_path(dir);
        assert!(ephemeris_available(), "ephemeris path not accepted");
        let jd = julian_day_ut(1000, 6, 15, 12, 0, 0.0);
        let grahas = compute_grahas(jd, Settings::default()).unwrap();
        assert_eq!(grahas.len(), 9);
        for p in &grahas {
            assert!(p.longitude.is_finite() && (0.0..360.0).contains(&p.longitude), "{p:?}");
        }
    }

    /// 2000-01-01 12:00 UT — the J2000 epoch, a convenient fixed reference.
    fn j2000_ut() -> f64 {
        julian_day_ut(2000, 1, 1, 12, 0, 0.0)
    }

    /// Gregorian (year, month, day) from a Julian Day (UT), for date asserts.
    fn jd_ymd(jd: f64) -> (i64, i64, i64) {
        let z = (jd + 0.5).floor();
        let a = z + 32044.0;
        let b = ((4.0 * a + 3.0) / 146097.0).floor();
        let c = a - (146097.0 * b / 4.0).floor();
        let d = ((4.0 * c + 3.0) / 1461.0).floor();
        let e = c - (1461.0 * d / 4.0).floor();
        let m = ((5.0 * e + 2.0) / 153.0).floor();
        let day = e - ((153.0 * m + 2.0) / 5.0).floor() + 1.0;
        let month = m + 3.0 - 12.0 * (m / 10.0).floor();
        let year = b * 100.0 + d - 4800.0 + (m / 10.0).floor();
        (year as i64, month as i64, day as i64)
    }

    #[test]
    fn sunrise_before_sunset_at_delhi() {
        let _g = serial();
        // Local midnight of 1990-03-15 IST is 1990-03-14 18:30 UT.
        let jd_mid = julian_day_ut(1990, 3, 14, 18, 30, 0.0);
        let rs = sun_rise_set(jd_mid, 28.6139, 77.2090, Settings::default()).unwrap();
        let sunrise = rs.sunrise.expect("sunrise exists at Delhi");
        let sunset = rs.sunset.expect("sunset exists at Delhi");
        // Both events are on the following civil day, sunrise before sunset,
        // with a plausible day length (roughly 11–13 h near the equinox).
        assert!(sunrise > jd_mid && sunrise < jd_mid + 1.0, "sunrise {sunrise}");
        assert!(sunset > sunrise, "sunset {sunset} after sunrise {sunrise}");
        let day_hours = (sunset - sunrise) * 24.0;
        assert!((10.0..14.0).contains(&day_hours), "day length {day_hours}h");
    }

    // Actual-solar-motion Vimshottari must reproduce Jagannatha Hora. For the
    // Swindon 2000-09-10 15:25:30 BST (UT 14:25:30) chart, JHora places the
    // Rahu/Venus -> Rahu/Sun switch at 2026-04-25; a flat 365.25-day year gives
    // 2026-04-28.
    #[test]
    fn true_dasha_matches_jhora_transition() {
        let _g = serial();
        let jd = julian_day_ut(2000, 9, 10, 14, 25, 30.0);
        let s = Settings::default();
        let moon = graha_position(jd, Graha::Moon, s).unwrap().longitude;
        let vim = &jyotish_core::dasha::VIMSHOTTARI;
        let md = dasha_mahadashas(vim, jd, moon, s, vim.seed, vim.backward, None).unwrap();
        let rahu = md.iter().find(|m| m.lord == Graha::Rahu).unwrap();
        // Drill into Rahu's antardashas and find the Sun sub-period.
        let ad = dasha_subdivide(
            vim,
            jd,
            moon,
            s,
            vim.seed,
            vim.backward,
            None,
            rahu.span_start,
            rahu.span_end,
            rahu.lord,
        )
        .unwrap();
        let sun_ad = ad.iter().find(|a| a.lord == Graha::Sun).unwrap();
        let (y, m, d) = jd_ymd(sun_ad.start_jd);
        assert_eq!((y, m), (2026, 4), "got {y}-{m}-{d}");
        assert!((24..=26).contains(&d), "Rahu/Sun start day was {d}, expected ~25");
    }

    // Same Swindon 2000-09-10 birth: JHora's Shat-Trimsha Sama dasa gives the
    // Venus mahadasha starting 2021-01-04. Regression for the corrected periods
    // (1..8 years, not equal 4.5).
    #[test]
    fn shattrimsa_matches_jhora() {
        let _g = serial();
        let jd = julian_day_ut(2000, 9, 10, 14, 25, 30.0);
        let s = Settings::default();
        let moon = graha_position(jd, Graha::Moon, s).unwrap().longitude;
        let sch = scheme_by_name("Shattrimsa Sama").unwrap();
        let md = dasha_mahadashas(sch, jd, moon, s, sch.seed, sch.backward, None).unwrap();
        let venus = md.iter().find(|m| m.lord == Graha::Venus).unwrap();
        let (y, m, d) = jd_ymd(venus.start_jd);
        // Periods are 1..8 (Moon..Rahu): Venus is the 7th mahadasha, ~21y in,
        // landing early 2021 — vs the old equal-4.5 bug that gave 2024. The app
        // (full Swiss Ephemeris) matches JHora's 2021-01-04 to the day; this
        // test runs on the Moshier fallback so the Moon is ~1° off, which for a
        // 1-year period shifts the balance ~a month — hence the year-only check.
        assert_eq!(y, 2021, "Venus maha starts {y}-{m}-{d}, expected 2021");
    }

    #[test]
    fn pushya_paksha_ayanamsa_is_supported_and_distinct() {
        let _g = serial();
        // Pushya-Paksha (PVR, True Pushya) fixes Delta Cancri at 16° Cancer.
        // At J2000 it is ~22°43' (22.72°) — about 1.1° less than Lahiri.
        let jd = j2000_ut();
        let pp = ayanamsa_value(jd, Ayanamsa::PushyaPaksha).unwrap();
        let lahiri = ayanamsa_value(jd, Ayanamsa::Lahiri).unwrap();
        assert!((22.0..23.0).contains(&pp), "Pushya-Paksha at J2000 was {pp}");
        assert!((lahiri - pp).abs() > 0.5, "should differ clearly from Lahiri");

        // It resolves planet positions (i.e. the sidereal mode actually applies).
        let s = Settings {
            ayanamsa: Ayanamsa::PushyaPaksha,
            ..Settings::default()
        };
        let sun = graha_position(jd, Graha::Sun, s).unwrap();
        assert!((0.0..360.0).contains(&sun.longitude));
    }

    #[test]
    fn every_ayanamsa_computes_a_plausible_value() {
        let _g = serial();
        // Every selectable ayanamsa must resolve to a finite value and yield a
        // valid sidereal Sun. All the ayanamsas we expose sit in the ~19–25°
        // band at J2000 (they only differ by a couple of degrees).
        let jd = j2000_ut();
        for a in Ayanamsa::ALL {
            let v = ayanamsa_value(jd, a).unwrap();
            assert!(v.is_finite() && (19.0..26.0).contains(&v), "{a} at J2000 = {v}");
            let s = Settings { ayanamsa: a, ..Settings::default() };
            let sun = graha_position(jd, Graha::Sun, s).unwrap();
            assert!((0.0..360.0).contains(&sun.longitude));
        }
        // The new schemes are genuinely distinct modes, not silent aliases of
        // Lahiri (which would mean a wrong sidereal-mode id).
        let lahiri = ayanamsa_value(jd, Ayanamsa::Lahiri).unwrap();
        for a in [Ayanamsa::TrueRevati, Ayanamsa::TrueMula, Ayanamsa::Yukteshwar, Ayanamsa::SuryaSiddhanta] {
            assert!((ayanamsa_value(jd, a).unwrap() - lahiri).abs() > 0.1, "{a} aliases Lahiri");
        }
    }

    #[test]
    fn true_star_ayanamsa_with_true_node_works() {
        let _g = serial();
        // Regression: True Pushya/Chitra + the osculating true node used to hit
        // a broken Swiss->Moshier fallback path and error. The Moshier default
        // handles every combination.
        let jd = julian_day_ut(2000, 9, 10, 14, 25, 30.0);
        for ayan in [Ayanamsa::PushyaPaksha, Ayanamsa::TrueChitraPaksha] {
            let s = Settings {
                ayanamsa: ayan,
                node: NodeModel::True,
                ..Settings::default()
            };
            let rahu = graha_position(jd, Graha::Rahu, s).unwrap();
            let ketu = graha_position(jd, Graha::Ketu, s).unwrap();
            assert!((0.0..360.0).contains(&rahu.longitude));
            let opp = (ketu.longitude - rahu.longitude).rem_euclid(360.0);
            assert!((opp - 180.0).abs() < 1e-6);
        }
    }

    #[test]
    fn true_chitra_ayanamsa_is_supported_and_near_lahiri() {
        let _g = serial();
        // True Chitra fixes Spica at exactly 180°; it sits within ~1' of Lahiri
        // (which approximates the same anchor) around 2000.
        let jd = j2000_ut();
        let tc = ayanamsa_value(jd, Ayanamsa::TrueChitraPaksha).unwrap();
        let lahiri = ayanamsa_value(jd, Ayanamsa::Lahiri).unwrap();
        assert!((23.0..24.5).contains(&tc), "True Chitra at J2000 was {tc}");
        assert!((tc - lahiri).abs() < 0.1, "True Chitra should be close to Lahiri");
    }

    #[test]
    fn lahiri_ayanamsa_matches_published_value_at_2000() {
        let _g = serial();
        // Lahiri ayanamsa at the start of 2000 is about 23°51′ ≈ 23.85°.
        let a = ayanamsa_value(j2000_ut(), Ayanamsa::Lahiri).unwrap();
        assert!(
            (23.8..23.9).contains(&a),
            "Lahiri ayanamsa at J2000 was {a}, expected ~23.85"
        );
    }

    #[test]
    fn sun_is_in_sagittarius_at_2000_01_01() {
        let _g = serial();
        // On 2000-01-01 the sidereal Sun sits in Dhanu (Sagittarius); it does
        // not cross into Makara (Capricorn) until Makara Sankranti ~Jan 14.
        let p = graha_position(j2000_ut(), Graha::Sun, Settings::default()).unwrap();
        assert_eq!(p.rashi, Rashi::Dhanu);
        assert_eq!(p.rashi.english_name(), "Sagittarius");
        assert!((0.0..30.0).contains(&p.degrees_in_rashi()));
    }

    #[test]
    fn ketu_is_opposite_rahu() {
        let _g = serial();
        let s = Settings::default();
        let rahu = graha_position(j2000_ut(), Graha::Rahu, s).unwrap();
        let ketu = graha_position(j2000_ut(), Graha::Ketu, s).unwrap();
        let expected = normalize_degrees(rahu.longitude + 180.0);
        assert!(
            (ketu.longitude - expected).abs() < 1e-6,
            "Ketu {} not opposite Rahu {}",
            ketu.longitude,
            rahu.longitude
        );
    }

    #[test]
    fn mean_node_is_retrograde() {
        let _g = serial();
        // The mean lunar node always regresses, so Rahu (and Ketu) are always
        // retrograde under the mean-node model.
        let rahu = graha_position(j2000_ut(), Graha::Rahu, Settings::default()).unwrap();
        assert!(rahu.retrograde, "mean-node Rahu should be retrograde");
        assert!(rahu.speed < 0.0);
    }

    #[test]
    fn compute_grahas_returns_all_nine_in_order() {
        let _g = serial();
        let all = compute_grahas(j2000_ut(), Settings::default()).unwrap();
        assert_eq!(all.len(), 9);
        for (got, &want) in all.iter().zip(Graha::ALL.iter()) {
            assert_eq!(got.graha, want);
            assert!((0.0..360.0).contains(&got.longitude));
        }
    }
}
