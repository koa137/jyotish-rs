//! Ephemeris layer for jyotish-rs.
//!
//! Wraps the Swiss Ephemeris (via the [`sweph`] crate) to produce **sidereal**
//! planetary positions for the jyotish engine. The Swiss Ephemeris applies the
//! chosen ayanamsa internally, so this layer hands back sidereal longitudes
//! ready to be resolved into rashis, nakshatras, and padas by `jyotish-core`.
//!
//! # Two frames
//!
//! Signs and nakshatras are normally read off the same longitude. Choosing
//! [`Ayanamsa::Tropical`] with a [`Settings::nakshatra_ayanamsa`] decouples
//! them: signs (and everything built on signs) are tropical, while nakshatras
//! stay anchored to the stars. Every position therefore carries a
//! `nakshatra_longitude` beside its `longitude`, and anything reckoned by
//! nakshatra — the nakshatra and pada, the nakshatra dashas, the panchanga's
//! nakshatra and yoga — must read that one. See [`nakshatra_offset`].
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
pub use jyotish_core::{scheme_by_name, DashaScheme, DashaSpan, Nakshatra, Reckoning, TrueDasha, SCHEMES};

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
    /// A rectified node between the two: per-mille of the way from the mean
    /// node (0) to the true node (1000), along the shorter arc. Values above
    /// 1000 are treated as 1000.
    Custom(u16),
}

/// The longitude `permille`/1000 of the way from `mean` to `true_`, along the
/// shorter arc (so 359.5° → 0.8° passes through 0°, not 180°).
fn blend_longitude(mean: f64, true_: f64, permille: u16) -> f64 {
    let arc = (true_ - mean + 540.0).rem_euclid(360.0) - 180.0;
    normalize_degrees(mean + arc * f64::from(permille.min(1000)) / 1000.0)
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

/// An observer on the Earth's surface, for topocentric positions. Stored in
/// micro-degrees and metres so [`Settings`] stays `Eq`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Observer {
    latitude_micro: i64,
    longitude_micro: i64,
    altitude_m: i32,
}

impl Observer {
    /// An observer at a latitude and longitude (degrees; north and east
    /// positive) and an altitude in metres.
    pub fn new(latitude: f64, longitude: f64, altitude_m: f64) -> Observer {
        Observer {
            latitude_micro: (latitude * 1e6).round() as i64,
            longitude_micro: (longitude * 1e6).round() as i64,
            altitude_m: altitude_m.round() as i32,
        }
    }

    fn degrees(self) -> (f64, f64, f64) {
        (self.latitude_micro as f64 / 1e6, self.longitude_micro as f64 / 1e6, self.altitude_m as f64)
    }
}

/// How planetary positions are reckoned — Jagannatha Hora's "Planet
/// Calculation Options". The default is JHora's: geocentric true positions
/// with nutation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PositionOptions {
    /// Where the planet really is (`true`) rather than where it appears, which
    /// adds light-time, annual aberration and gravitational deflection.
    pub true_positions: bool,
    /// Apply nutation (it only matters for the tropical zodiac).
    pub nutation: bool,
    /// Apply annual aberration of light to apparent positions.
    pub aberration: bool,
    /// Apply gravitational deflection to apparent positions.
    pub deflection: bool,
    /// Reckon from this observer instead of the Earth's centre.
    pub topocentric: Option<Observer>,
    /// Apply atmospheric refraction to apparent positions, as seen by this
    /// observer (JHora's `ApparentRefraction`; no effect on true positions).
    pub refraction: Option<Observer>,
}

impl Default for PositionOptions {
    fn default() -> Self {
        PositionOptions {
            true_positions: true,
            nutation: true,
            aberration: true,
            deflection: true,
            topocentric: None,
            refraction: None,
        }
    }
}

/// What "sunrise" means (JHora's sunrise definition): the centre or the upper
/// limb of the Sun's disc, truly (no refraction) or apparently (with
/// refraction) on the eastern horizon. Sunset is defined to match.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SunriseDefinition {
    /// The centre of the disc is truly on the horizon (JHora's default).
    #[default]
    CentreTrue,
    /// The upper limb is truly on the horizon.
    LimbTrue,
    /// The upper limb appears on the horizon (refraction applied).
    LimbApparent,
    /// The centre appears on the horizon (refraction applied).
    CentreApparent,
}

/// How the sidereal ascendant is found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AscendantMethod {
    /// As Jagannatha Hora reports it: the tropical ascendant less the
    /// planets' own ayanamsa (their tropical − sidereal longitude), plus the
    /// nutation in longitude. Matches JHora to well under an arcsecond.
    #[default]
    Jhora,
    /// The Swiss Ephemeris sidereal ascendant (tropical ascendant less its
    /// mean, nutation-free ayanamsa).
    SwissSidereal,
}

/// Configuration for a set of computations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    /// The zodiac signs are reckoned in: a sidereal ayanamsa, or
    /// [`Ayanamsa::Tropical`].
    pub ayanamsa: Ayanamsa,
    /// The zodiac nakshatras are reckoned in, when it differs from the signs'
    /// — e.g. tropical signs with nakshatras anchored to Spica
    /// ([`Ayanamsa::TrueChitraPaksha`]). `None` reads both off one longitude.
    pub nakshatra_ayanamsa: Option<Ayanamsa>,
    /// Node model for Rahu/Ketu.
    pub node: NodeModel,
    /// Ephemeris source.
    pub source: Source,
    /// How planetary positions are reckoned.
    pub positions: PositionOptions,
    /// What sunrise (and sunset) means.
    pub sunrise: SunriseDefinition,
    /// How the sidereal ascendant is found.
    pub ascendant: AscendantMethod,
}

impl Default for Settings {
    /// Lahiri ayanamsa, mean node, and Swiss-with-Moshier-fallback: full Swiss
    /// Ephemeris once [`set_ephemeris_path`] has been called, otherwise the
    /// robust built-in Moshier ephemeris.
    fn default() -> Self {
        Settings {
            ayanamsa: Ayanamsa::Lahiri,
            nakshatra_ayanamsa: None,
            node: NodeModel::Mean,
            source: Source::SwissWithFallback,
            positions: PositionOptions::default(),
            sunrise: SunriseDefinition::default(),
            ascendant: AscendantMethod::default(),
        }
    }
}

impl Settings {
    /// The same settings with the signs reckoned in the nakshatra frame, so
    /// that a position's `longitude` *is* its nakshatra longitude. Identity
    /// when the two frames coincide.
    pub fn nakshatra_frame(self) -> Settings {
        Settings { ayanamsa: self.nakshatra_ayanamsa.unwrap_or(self.ayanamsa), nakshatra_ayanamsa: None, ..self }
    }

    /// Whether nakshatras are reckoned in a different zodiac from the signs.
    fn split_frames(self) -> bool {
        self.nakshatra_ayanamsa.is_some_and(|n| n != self.ayanamsa)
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
    /// Longitude in the nakshatra frame ([`Settings::nakshatra_ayanamsa`]);
    /// equal to `longitude` unless the two frames are split.
    pub nakshatra_longitude: f64,
    /// The nakshatra and pada containing `nakshatra_longitude`.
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
    /// The ascendant in the nakshatra frame; equal to `longitude` unless the
    /// frames are split (see [`Settings::nakshatra_ayanamsa`]).
    pub nakshatra_longitude: f64,
    /// The nakshatra and pada containing `nakshatra_longitude`.
    pub nakshatra: NakshatraPosition,
}

// --- internal mapping helpers ------------------------------------------------

/// The Swiss Ephemeris sidereal-mode id (`SE_SIDM_*`) for each ayanamsa. The
/// safe `sweph` enum exposes only a handful, so we set every mode through raw
/// FFI (`swe_set_sid_mode`) for one uniform path. Ids verified against
/// pyswisseph's `SIDM_*` constants.
/// `None` for [`Ayanamsa::Tropical`], which has no sidereal mode.
fn raw_sid_mode(a: Ayanamsa) -> Option<std::os::raw::c_int> {
    Some(match a {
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
        // JHora casts these in a base frame and then shifts every longitude
        // (see `frame_anchor`): Lahiri for Rohini-Paksha and Deva-datta, and
        // the solar-system plane (SE_SIDBIT_SSY_PLANE over mode 0) for
        // Jagannatha.
        Ayanamsa::RohiniPaksha | Ayanamsa::DevaDatta => 1,
        Ayanamsa::Jagannatha => SE_SIDBIT_SSY_PLANE,
        Ayanamsa::TrueMula => 35,
        Ayanamsa::KrishnamurtiSenthil => 45,
        Ayanamsa::DeLuce => 2,
        Ayanamsa::DjwhalKhul => 6,
        Ayanamsa::JnBhasin => 8,
        Ayanamsa::Aldebaran15Tau => 14,
        Ayanamsa::Hipparchos => 15,
        Ayanamsa::Sassanian => 16,
        Ayanamsa::GalacticCentre0Sag => 17,
        Ayanamsa::Tropical => return None,
    })
}

/// `SE_SIDBIT_SSY_PLANE`: longitudes projected onto the solar system's
/// invariable plane instead of the ecliptic.
const SE_SIDBIT_SSY_PLANE: std::os::raw::c_int = 512;

/// How JHora pins an ayanamsa that the Swiss Ephemeris has no mode for: after
/// casting in the base frame (`raw_sid_mode`), every longitude moves so that
/// a star sits on a fixed degree, or by a fixed offset.
#[derive(Clone, Copy)]
enum Anchor {
    /// The star (a Swiss Ephemeris catalogue name) and its sidereal longitude.
    Star(&'static str, f64),
    /// Degrees added to every longitude.
    Offset(f64),
}

/// The anchor of an ayanamsa JHora defines on top of a base frame (its
/// `FUN_0049aaa0`/`FUN_0049a3a0`), if any.
fn frame_anchor(a: Ayanamsa) -> Option<Anchor> {
    match a {
        // Aldebaran in the middle of Rohini, 16°40' Taurus.
        Ayanamsa::RohiniPaksha => Some(Anchor::Star("Aldebaran", 46.0 + 40.0 / 60.0)),
        Ayanamsa::Jagannatha => Some(Anchor::Star("Spica", 180.0)),
        // Lahiri less 0°22'37" (JHora's constant 0.37694444…).
        Ayanamsa::DevaDatta => Some(Anchor::Offset(0.376_944_444_444_444_47)),
        _ => None,
    }
}

/// Degrees the current frame's longitudes move by (see [`Anchor`]); set with
/// the sidereal mode, under the Swiss Ephemeris lock, and added to every
/// sidereal longitude.
static FRAME_SHIFT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn frame_shift() -> f64 {
    f64::from_bits(FRAME_SHIFT.load(std::sync::atomic::Ordering::Relaxed))
}

fn set_frame_shift(d: f64) {
    FRAME_SHIFT.store(d.to_bits(), std::sync::atomic::Ordering::Relaxed);
}

/// The Swiss Ephemeris fixed-star catalogue, for stars it has no built-in
/// record of (Aldebaran). Written once to a temporary directory that joins
/// the ephemeris search path.
const STAR_CATALOGUE: &str = include_str!("../data/sefstars.txt");

fn star_dir() -> Option<&'static str> {
    static DIR: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("jyotish-rs-stars-{}", env!("CARGO_PKG_VERSION")));
        let file = dir.join("sefstars.txt");
        let ok = file.exists()
            || (std::fs::create_dir_all(&dir).is_ok() && std::fs::write(&file, STAR_CATALOGUE).is_ok());
        ok.then(|| dir.to_string_lossy().into_owned())
    })
    .as_deref()
}

/// The `.se1` directory given to [`set_ephemeris_path`], if any.
static EPHE_DIR: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// Point the Swiss Ephemeris at the `.se1` directory (if set) and the star
/// catalogue. Call with the lock held.
fn configure_search_path() {
    let sep = if cfg!(windows) { ";" } else { ":" };
    let dirs: Vec<String> = EPHE_DIR
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .cloned()
        .chain(star_dir().map(str::to_owned))
        .collect();
    if let Ok(path) = std::ffi::CString::new(dirs.join(sep)) {
        unsafe { sweph_sys::swe_set_ephe_path(path.as_ptr()) };
    }
}

/// Make sure the star catalogue is on the search path (once).
fn ensure_star_catalogue() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(configure_search_path);
}

extern "C" {
    fn swe_fixstar2_ut(
        star: *mut std::os::raw::c_char,
        tjd_ut: f64,
        iflag: i32,
        xx: *mut f64,
        serr: *mut std::os::raw::c_char,
    ) -> i32;
}

/// A fixed star's longitude in the current frame (before any shift).
fn star_longitude(jd_ut: f64, star: &str, flags: i32) -> Result<f64> {
    let _guard = swe_lock();
    ensure_star_catalogue();
    let mut name = [0 as std::os::raw::c_char; 256];
    for (d, b) in name.iter_mut().zip(star.bytes()) {
        *d = b as std::os::raw::c_char;
    }
    let mut xx = [0.0f64; 6];
    let mut serr = [0 as std::os::raw::c_char; 256];
    // SAFETY: a 256-byte name buffer (the routine writes the full name back),
    // 6 output doubles and 256 bytes of error text.
    let ret = unsafe { swe_fixstar2_ut(name.as_mut_ptr(), jd_ut, flags, xx.as_mut_ptr(), serr.as_mut_ptr()) };
    if ret < 0 {
        let msg = unsafe { std::ffi::CStr::from_ptr(serr.as_ptr()) }.to_string_lossy().into_owned();
        return Err(EphemerisError::Backend(format!("star {star}: {msg}")));
    }
    Ok(xx[0])
}

/// Whether Swiss Ephemeris `.se1` data files have been made available via
/// [`set_ephemeris_path`]. Until they are, `SwissWithFallback` stays on Moshier
/// (the C library's silent SWISS→Moshier fallback is not fully graceful).
static EPHE_AVAILABLE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Point the Swiss Ephemeris at a directory of `.se1` data files. Once set,
/// [`Source::SwissWithFallback`] computes from the full Swiss Ephemeris; until
/// then it uses the robust built-in Moshier ephemeris.
pub fn set_ephemeris_path(path: &str) {
    let _swe = swe_lock(); // one atomic step: mode + calculations
    *EPHE_DIR.lock().unwrap_or_else(|e| e.into_inner()) = Some(path.to_owned());
    configure_search_path();
    EPHE_AVAILABLE.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// Whether the full Swiss Ephemeris data files have been loaded (else positions
/// come from the built-in Moshier fallback, ~arcsecond precision).
pub fn ephemeris_available() -> bool {
    EPHE_AVAILABLE.load(std::sync::atomic::Ordering::Relaxed)
}

fn flags_for(settings: Settings) -> i32 {
    // TRUE_POSITIONS (JHora's default "true positions") gives the geometric
    // position — where the body actually is — rather than the apparent one,
    // which adds light-time, aberration and gravitational deflection to show
    // where it is *seen* from Earth. With it, `tests/jhora_reference.rs` in
    // `jyotish-chart` matches JHora to under an arcsecond; without it charts
    // are off by 5–50".
    //
    // The ascendant is unaffected — it is a direction, not a body, so no
    // light-time or aberration applies to it (and the C houses path ignores
    // these flags regardless).
    let p = settings.positions;
    let mut flags = zodiac_flag(settings.ayanamsa).bits() | ephe_flag(settings.source);
    if p.true_positions {
        flags |= sweph_sys::SEFLG_TRUEPOS;
    }
    if !p.nutation {
        flags |= sweph_sys::SEFLG_NONUT;
    }
    if !p.aberration {
        flags |= sweph_sys::SEFLG_NOABERR;
    }
    if !p.deflection {
        flags |= sweph_sys::SEFLG_NOGDEFL;
    }
    if let Some(o) = p.topocentric {
        let (lat, lon, alt) = o.degrees();
        let _guard = swe_lock();
        unsafe { sweph_sys::swe_set_topo(lon, lat, alt) };
        flags |= sweph_sys::SEFLG_TOPOCTR;
    }
    flags
}

/// The Swiss or Moshier ephemeris bit for a source.
fn ephe_flag(source: Source) -> i32 {
    let use_swiss =
        matches!(source, Source::SwissWithFallback) && EPHE_AVAILABLE.load(std::sync::atomic::Ordering::Relaxed);
    if use_swiss {
        sweph_sys::SEFLG_SWIEPH
    } else {
        sweph_sys::SEFLG_MOSEPH
    }
}

/// The Swiss Ephemeris body id (`SE_*`) of a graha's body.
fn body_id(graha: Graha, node: NodeModel) -> i32 {
    match graha {
        Graha::Sun => sweph_sys::SE_SUN,
        Graha::Moon => sweph_sys::SE_MOON,
        Graha::Mars => sweph_sys::SE_MARS,
        Graha::Mercury => sweph_sys::SE_MERCURY,
        Graha::Jupiter => sweph_sys::SE_JUPITER,
        Graha::Venus => sweph_sys::SE_VENUS,
        Graha::Saturn => sweph_sys::SE_SATURN,
        Graha::Rahu | Graha::Ketu => match node {
            // A custom node is blended from both in `calc_graha`.
            NodeModel::Mean | NodeModel::Custom(_) => sweph_sys::SE_MEAN_NODE,
            NodeModel::True => sweph_sys::SE_TRUE_NODE,
        },
    }
}

/// The Swiss Ephemeris is not thread-safe, and its sidereal mode and observer
/// are process-global. Every call this crate makes into it holds this lock,
/// and every public entry point holds it from setting the mode to its last
/// calculation, so a cast on one thread can't pick up another thread's
/// ayanamsa. It is reentrant per thread, so entry points can nest. (The safe
/// `sweph` wrapper keeps its own lock as well.)
static SWE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

thread_local! {
    /// This thread's hold on [`SWE_LOCK`] and how many guards share it.
    static SWE_HELD: std::cell::RefCell<(usize, Option<std::sync::MutexGuard<'static, ()>>)> =
        const { std::cell::RefCell::new((0, None)) };
}

/// A hold on [`SWE_LOCK`]; the lock is released when this thread's last guard
/// drops. `!Send`: it counts this thread's holds, so it must drop here.
#[must_use]
struct SweGuard(std::marker::PhantomData<*const ()>);

impl Drop for SweGuard {
    fn drop(&mut self) {
        SWE_HELD.with(|h| {
            let mut h = h.borrow_mut();
            h.0 -= 1;
            if h.0 == 0 {
                h.1 = None;
            }
        });
    }
}

fn swe_lock() -> SweGuard {
    SWE_HELD.with(|h| {
        let mut h = h.borrow_mut();
        if h.0 == 0 {
            h.1 = Some(SWE_LOCK.lock().unwrap_or_else(|e| e.into_inner()));
        }
        h.0 += 1;
    });
    SweGuard(std::marker::PhantomData)
}

/// `swe_calc_ut` with raw flags (the safe wrapper can't express aberration or
/// deflection): `(longitude, longitude speed)`.
fn calc_raw(jd_ut: f64, body: i32, flags: i32) -> Result<(f64, f64)> {
    let mut xx = [0.0f64; 6];
    let mut serr = [0 as std::os::raw::c_char; 256];
    let _guard = swe_lock();
    let ret = unsafe {
        sweph_sys::swe_calc_ut(jd_ut, body, flags | sweph_sys::SEFLG_SPEED, xx.as_mut_ptr(), serr.as_mut_ptr())
    };
    if ret < 0 {
        let msg = unsafe { std::ffi::CStr::from_ptr(serr.as_ptr()) }.to_string_lossy().into_owned();
        return Err(EphemerisError::Backend(msg));
    }
    let shift = if flags & sweph_sys::SEFLG_SIDEREAL != 0 { frame_shift() } else { 0.0 };
    Ok((xx[0] + shift, xx[3]))
}

/// `SIDEREAL` for a sidereal ayanamsa; no flag for the tropical zodiac.
fn zodiac_flag(ayanamsa: Ayanamsa) -> sweph::Flags {
    if ayanamsa.is_tropical() {
        sweph::Flags::NONE
    } else {
        sweph::Flags::SIDEREAL
    }
}

/// Set the process-global sidereal mode from settings. Must be called before
/// any sidereal calc/houses call. A no-op for the tropical zodiac.
///
/// Like all sidereal mode state, this is process-global; the crate docs note
/// that concurrent charts with *different* ayanamsas must be serialized.
fn apply_sidereal_mode(jd_ut: f64, settings: Settings) -> Result<()> {
    // Raw FFI for every mode; our calc path (`swe_calc_ut` with SIDEREAL)
    // reads this process-global sidereal mode.
    set_frame_shift(0.0);
    if let Some(mode) = raw_sid_mode(settings.ayanamsa) {
        unsafe {
            sweph_sys::swe_set_sid_mode(mode, 0.0, 0.0);
        }
    }
    let shift = match frame_anchor(settings.ayanamsa) {
        None => 0.0,
        Some(Anchor::Offset(d)) => d,
        // The star as the planets are reckoned (same flags), moved onto its degree.
        Some(Anchor::Star(star, at)) => at - star_longitude(jd_ut, star, flags_for(settings))?,
    };
    set_frame_shift(shift);
    Ok(())
}

/// A position whose nakshatra frame sits `offset` degrees behind its sign
/// frame (see [`nakshatra_offset`]).
fn make_position(graha: Graha, longitude: f64, speed: f64, offset: f64) -> GrahaPosition {
    let longitude = normalize_degrees(longitude);
    let nakshatra_longitude = normalize_degrees(longitude - offset);
    GrahaPosition {
        graha,
        longitude,
        speed,
        retrograde: speed < 0.0,
        rashi: Rashi::from_longitude(longitude),
        nakshatra_longitude,
        nakshatra: NakshatraPosition::from_longitude(nakshatra_longitude),
    }
}

// Swiss Ephemeris horizontal coordinates and refraction (in the linked C
// library; `sweph-sys` doesn't bind them).
extern "C" {
    fn swe_azalt(
        tjd_ut: f64,
        calc_flag: std::os::raw::c_int,
        geopos: *mut f64,
        atpress: f64,
        attemp: f64,
        xin: *mut f64,
        xaz: *mut f64,
    );
    fn swe_azalt_rev(tjd_ut: f64, calc_flag: std::os::raw::c_int, geopos: *mut f64, xin: *mut f64, xout: *mut f64);
    fn swe_refrac(inalt: f64, atpress: f64, attemp: f64, calc_flag: std::os::raw::c_int) -> f64;
}

/// JHora's atmosphere for refraction: 1013.25 mbar at 20 °C.
const REFRACTION_PRESSURE: f64 = 1013.25;
const REFRACTION_TEMPERATURE: f64 = 20.0;

/// A body's apparent longitude with atmospheric refraction, as JHora finds it:
/// the tropical ecliptic position turned to the observer's horizon, its
/// altitude refracted, and turned back; returned in the zodiac of `flags`
/// (whose own position is `longitude`).
fn refracted(jd_ut: f64, body: i32, flags: i32, longitude: f64, observer: Observer) -> Result<f64> {
    let tropical = flags & !sweph_sys::SEFLG_SIDEREAL;
    let mut xx = [0.0f64; 6];
    let mut serr = [0 as std::os::raw::c_char; 256];
    let _guard = swe_lock();
    // SAFETY: buffers sized as the Swiss Ephemeris requires (6 doubles out, 3
    // in/out for the horizontal routines, 256 bytes of error text).
    let ret = unsafe { sweph_sys::swe_calc_ut(jd_ut, body, tropical, xx.as_mut_ptr(), serr.as_mut_ptr()) };
    if ret < 0 {
        let msg = unsafe { std::ffi::CStr::from_ptr(serr.as_ptr()) }.to_string_lossy().into_owned();
        return Err(EphemerisError::Backend(msg));
    }
    let (lat, lon, alt) = observer.degrees();
    let mut geopos = [lon, lat, alt];
    let mut xin = [xx[0], xx[1], xx[2]];
    let mut xaz = [0.0f64; 3];
    let mut out = [0.0f64; 3];
    unsafe {
        swe_azalt(
            jd_ut,
            0,
            geopos.as_mut_ptr(),
            REFRACTION_PRESSURE,
            REFRACTION_TEMPERATURE,
            xin.as_mut_ptr(),
            xaz.as_mut_ptr(),
        );
        xaz[1] = swe_refrac(xaz[1], REFRACTION_PRESSURE, REFRACTION_TEMPERATURE, 0);
        swe_azalt_rev(jd_ut, 0, geopos.as_mut_ptr(), xaz.as_mut_ptr(), out.as_mut_ptr());
    }
    // Back into the cast's zodiac by the same frame difference.
    Ok(normalize_degrees(out[0] + (longitude - xx[0])))
}

/// Compute one graha, assuming the sidereal mode has already been set.
fn calc_graha(
    jd_ut: f64,
    graha: Graha,
    node: NodeModel,
    flags: i32,
    offset: f64,
    refraction: Option<Observer>,
) -> Result<GrahaPosition> {
    let raw = |node: NodeModel| -> Result<(f64, f64)> {
        let body = body_id(graha, node);
        let (longitude, speed) = calc_raw(jd_ut, body, flags)?;
        let longitude = match refraction {
            Some(o) => refracted(jd_ut, body, flags, longitude, o)?,
            None => longitude,
        };
        Ok((longitude, speed))
    };
    let (longitude, speed) = match node {
        NodeModel::Custom(p) if matches!(graha, Graha::Rahu | Graha::Ketu) => {
            let (ml, ms) = raw(NodeModel::Mean)?;
            let (tl, ts) = raw(NodeModel::True)?;
            let f = f64::from(p.min(1000)) / 1000.0;
            (blend_longitude(ml, tl, p), ms + f * (ts - ms))
        }
        _ => raw(node)?,
    };
    // Ketu: opposite Rahu, sharing its speed (they move together).
    let longitude = if graha == Graha::Ketu { longitude + 180.0 } else { longitude };
    Ok(make_position(graha, longitude, speed, offset))
}

/// The Sun's longitude in the zodiac `settings.ayanamsa` names. Sets the
/// global sidereal mode, so callers must re-apply theirs afterwards.
fn sun_longitude_in(jd_ut: f64, settings: Settings) -> Result<f64> {
    apply_sidereal_mode(jd_ut, settings)?;
    Ok(calc_raw(jd_ut, sweph_sys::SE_SUN, flags_for(settings))?.0)
}

// --- public API --------------------------------------------------------------

/// Compute a single graha's sidereal position at a Julian Day (UT).
pub fn graha_position(jd_ut: f64, graha: Graha, settings: Settings) -> Result<GrahaPosition> {
    let _swe = swe_lock(); // one atomic step: mode + calculations
    let offset = nakshatra_offset(jd_ut, settings)?;
    apply_sidereal_mode(jd_ut, settings)?;
    calc_graha(jd_ut, graha, settings.node, flags_for(settings), offset, refraction_for(settings))
}

/// The observer to refract for: only for apparent positions.
fn refraction_for(settings: Settings) -> Option<Observer> {
    settings.positions.refraction.filter(|_| !settings.positions.true_positions)
}

/// How far the nakshatra frame sits behind the sign frame at a moment, in
/// degrees: subtract it from any sign-frame longitude (a graha, the lagna, or
/// a divisional-chart position) to reckon its nakshatra. Zero unless
/// [`Settings::nakshatra_ayanamsa`] names a different zodiac.
///
/// Measured on the Sun rather than taken from [`ayanamsa_value`], so that it
/// carries exactly the frame difference the Swiss Ephemeris applies to every
/// body (nutation included) — a graha's nakshatra longitude found this way
/// equals the longitude a cast in the nakshatra zodiac would give. The lagna
/// uses the same offset, so one anchor fixes every point; a sidereal cast's
/// ascendant instead omits nutation and so sits up to ~17" from it.
pub fn nakshatra_offset(jd_ut: f64, settings: Settings) -> Result<f64> {
    let _swe = swe_lock(); // one atomic step: mode + calculations
    if !settings.split_frames() {
        return Ok(0.0);
    }
    let sign_frame = sun_longitude_in(jd_ut, settings)?;
    let nakshatra_frame = sun_longitude_in(jd_ut, settings.nakshatra_frame())?;
    Ok(normalize_degrees(sign_frame - nakshatra_frame + 180.0) - 180.0)
}

/// Compute all nine grahas at a Julian Day (UT), in the conventional order
/// ([`Graha::ALL`]).
pub fn compute_grahas(jd_ut: f64, settings: Settings) -> Result<Vec<GrahaPosition>> {
    let _swe = swe_lock(); // one atomic step: mode + calculations
    let offset = nakshatra_offset(jd_ut, settings)?;
    apply_sidereal_mode(jd_ut, settings)?;
    let flags = flags_for(settings);
    Graha::ALL
        .iter()
        .map(|&g| calc_graha(jd_ut, g, settings.node, flags, offset, refraction_for(settings)))
        .collect()
}

/// One of the outer planets (Uranus, Neptune, Pluto), which the jyotish
/// grahas leave out but charts can show alongside them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OuterPlanet {
    pub name: &'static str,
    /// Longitude in the cast's zodiac, degrees `[0, 360)`.
    pub longitude: f64,
    /// Degrees per day; negative when retrograde.
    pub speed: f64,
}

/// Uranus, Neptune and Pluto at a Julian Day (UT), reckoned like the grahas
/// (same zodiac, position options and refraction).
pub fn outer_planets(jd_ut: f64, settings: Settings) -> Result<Vec<OuterPlanet>> {
    let _swe = swe_lock(); // one atomic step: mode + calculations
    apply_sidereal_mode(jd_ut, settings)?;
    let flags = flags_for(settings);
    [("Uranus", sweph_sys::SE_URANUS), ("Neptune", sweph_sys::SE_NEPTUNE), ("Pluto", sweph_sys::SE_PLUTO)]
        .iter()
        .map(|&(name, body)| {
            let (lon, speed) = calc_raw(jd_ut, body, flags)?;
            let longitude = match refraction_for(settings) {
                Some(o) => refracted(jd_ut, body, flags, lon, o)?,
                None => normalize_degrees(lon),
            };
            Ok(OuterPlanet { name, longitude, speed })
        })
        .collect()
}

/// The twelve house cusps (house 1 first) of a Swiss Ephemeris house system,
/// given by its letter ('O' Porphyry, 'P' Placidus, 'X' axial rotation …), in
/// the lagna's frame: JHora takes the tropical cusps less the ayanamsa that
/// puts the ascendant on its lagna, so the ascendant here is [`lagna`] (the
/// first cusp too, except in systems such as axial rotation).
pub fn house_cusps(
    jd_ut: f64,
    latitude: f64,
    longitude: f64,
    system: u8,
    settings: Settings,
) -> Result<[f64; 12]> {
    let _swe = swe_lock(); // one atomic step: mode + calculations
                           // Gauquelin sectors ('G') are 36 "houses": swe_houses would write 37
                           // cusps into the 13-slot buffer below.
    if system == b'G' {
        return Err(EphemerisError::Backend("Gauquelin sectors are not a 12-house system".into()));
    }
    let first = lagna(jd_ut, latitude, longitude, settings)?.longitude;
    let _guard = swe_lock();
    let mut cusps = [0.0f64; 13];
    let mut ascmc = [0.0f64; 10];
    // SAFETY: 13 cusp slots and 10 ascmc slots, as swe_houses writes for any
    // 12-house system ('G', the only other kind, is refused above).
    unsafe {
        sweph_sys::swe_houses(jd_ut, latitude, longitude, system as i32, cusps.as_mut_ptr(), ascmc.as_mut_ptr());
    }
    let shift = ascmc[0] - first;
    Ok(std::array::from_fn(|i| normalize_degrees(cusps[i + 1] - shift)))
}

/// Compute the ascendant (lagna) for a Julian Day (UT) and geographic position
/// (degrees; north and east positive).
///
/// The ascendant longitude is independent of house system; whole-sign houses
/// (the jyotish norm) are used internally.
pub fn lagna(jd_ut: f64, latitude: f64, longitude: f64, settings: Settings) -> Result<Lagna> {
    let _swe = swe_lock(); // one atomic step: mode + calculations
    let offset = nakshatra_offset(jd_ut, settings)?;
    let jhora = settings.ascendant == AscendantMethod::Jhora && !settings.ayanamsa.is_tropical();
    // JHora: the planets' ayanamsa, measured on the Sun.
    let planets_ayanamsa = if jhora {
        let tropical = Settings { ayanamsa: Ayanamsa::Tropical, nakshatra_ayanamsa: None, ..settings };
        (sun_longitude_in(jd_ut, tropical)? - sun_longitude_in(jd_ut, settings)?).rem_euclid(360.0)
    } else {
        0.0
    };
    apply_sidereal_mode(jd_ut, settings)?;
    let _guard = swe_lock();
    let flag = if jhora { sweph::Flags::NONE } else { zodiac_flag(settings.ayanamsa) };
    let houses = sweph::houses_with(jd_ut, latitude, longitude, sweph::HouseSystem::WholeSign, flag)?;
    let asc = if jhora {
        let nutation = if settings.positions.nutation { nutation_in_longitude(jd_ut) } else { 0.0 };
        normalize_degrees(houses.ascendant - planets_ayanamsa + nutation)
    } else {
        normalize_degrees(houses.ascendant + frame_shift())
    };
    let nakshatra_longitude = normalize_degrees(asc - offset);
    Ok(Lagna {
        longitude: asc,
        rashi: Rashi::from_longitude(asc),
        nakshatra_longitude,
        nakshatra: NakshatraPosition::from_longitude(nakshatra_longitude),
    })
}

/// The nutation in longitude at a moment, degrees (`SE_ECL_NUT`). Call with
/// the Swiss Ephemeris lock held.
fn nutation_in_longitude(jd_ut: f64) -> f64 {
    const SE_ECL_NUT: i32 = -1;
    let mut xx = [0.0f64; 6];
    let mut serr = [0 as std::os::raw::c_char; 256];
    let ret = unsafe { sweph_sys::swe_calc_ut(jd_ut, SE_ECL_NUT, 0, xx.as_mut_ptr(), serr.as_mut_ptr()) };
    if ret < 0 {
        0.0
    } else {
        xx[2]
    }
}

// `swe_rise_trans` and its `SE_CALC_*` flags are compiled into the linked Swiss
// Ephemeris C library (swecl.c) but are not declared by the hand-written
// `sweph-sys` bindings, so we declare the single entry point we need here.
const SE_CALC_RISE: std::os::raw::c_int = 1;
const SE_CALC_SET: std::os::raw::c_int = 2;
// SE_BIT_DISC_CENTER and SE_BIT_NO_REFRACTION, combined per JHora's sunrise
// definition (its default: disc centre, no refraction).
const SE_BIT_DISC_CENTER: std::os::raw::c_int = 256;
const SE_BIT_NO_REFRACTION: std::os::raw::c_int = 512;

/// The rise/set bits JHora uses for each sunrise definition.
fn rise_bits(def: SunriseDefinition) -> std::os::raw::c_int {
    match def {
        SunriseDefinition::CentreTrue => SE_BIT_DISC_CENTER | SE_BIT_NO_REFRACTION,
        SunriseDefinition::LimbTrue => SE_BIT_NO_REFRACTION,
        SunriseDefinition::LimbApparent => 0,
        SunriseDefinition::CentreApparent => SE_BIT_DISC_CENTER,
    }
}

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

/// One `swe_rise_trans` call. `rsmi` selects rise vs set (`SE_CALC_RISE` /
/// `SE_CALC_SET`). Returns `Ok(None)` when the event does not occur
/// (circumpolar), `Ok(Some(jd))` otherwise.
fn rise_trans(jd_ut: f64, latitude: f64, longitude: f64, rsmi: i32, epheflag: i32) -> Result<Option<f64>> {
    let mut geopos = [longitude, latitude, 0.0f64];
    let mut tret = [0.0f64; 3];
    let mut serr = [0 as std::os::raw::c_char; 256];
    // Swiss Ephemeris: OK(0) on success, -2 if the event does not occur
    // (circumpolar), ERR(-1) on error.
    let _guard = swe_lock();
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
        Err(EphemerisError::Backend("failed to compute sunrise/sunset".into()))
    } else {
        Ok(Some(tret[0]))
    }
}

/// The next sunrise and next sunset strictly after `jd_ut` at a location
/// (degrees; north and east positive). Works with both the Swiss and Moshier
/// sources, so it does not require the `.se1` data files.
pub fn sun_rise_set(jd_ut: f64, latitude: f64, longitude: f64, settings: Settings) -> Result<RiseSet> {
    let _swe = swe_lock(); // one atomic step: mode + calculations
                           // JHora passes its planet flags (true positions etc.), without the
                           // sidereal bit, which rise/set has no use for.
    let epheflag = flags_for(Settings { ayanamsa: Ayanamsa::Tropical, ..settings });
    let bits = rise_bits(settings.sunrise);
    let sunrise = rise_trans(jd_ut, latitude, longitude, SE_CALC_RISE | bits, epheflag)?;
    let sunset = rise_trans(jd_ut, latitude, longitude, SE_CALC_SET | bits, epheflag)?;
    Ok(RiseSet { sunrise, sunset })
}

/// The ayanamsa value (tropical minus sidereal longitude, in degrees) at a
/// Julian Day (UT).
pub fn ayanamsa_value(jd_ut: f64, ayanamsa: Ayanamsa) -> Result<f64> {
    let _swe = swe_lock(); // one atomic step: mode + calculations
    if ayanamsa.is_tropical() {
        return Ok(0.0);
    }
    // The mode, and for JHora's anchored schemes the shift that moves every
    // longitude (so the ayanamsa falls by it).
    apply_sidereal_mode(jd_ut, Settings { ayanamsa, nakshatra_ayanamsa: None, ..Settings::default() })?;
    let mut daya = 0.0f64;
    let mut serr = [0 as std::os::raw::c_char; 256];
    let ret =
        unsafe { sweph_sys::swe_get_ayanamsa_ex_ut(jd_ut, sweph_sys::SEFLG_SWIEPH, &mut daya, serr.as_mut_ptr()) };
    if ret < 0 {
        return Err(EphemerisError::Backend(format!("failed to compute {ayanamsa} ayanamsa")));
    }
    Ok(daya - frame_shift())
}

/// Build a [`TrueDasha`] context for a birth: the Sun's **actual** sidereal
/// motion drives period lengths (the Jagannatha Hora default). Validates the
/// ayanamsa up front so the Sun closure cannot fail during root-finding.
///
/// `moon_longitude` is the natal Moon's **nakshatra-frame** longitude
/// ([`GrahaPosition::nakshatra_longitude`]). The Sun is computed internally in
/// that same frame, so with tropical signs and sidereal nakshatras the period
/// lengths still follow the sidereal year.
fn true_dasha(
    scheme: &'static DashaScheme,
    jd_ut: f64,
    moon_longitude: f64,
    settings: Settings,
    seed: Nakshatra,
    backward: bool,
    annual_days: Option<f64>,
    reckoning: Reckoning,
) -> Result<TrueDasha<impl Fn(f64) -> f64>> {
    let settings = settings.nakshatra_frame();
    // The dasha timeline asks for the Sun from the start of the birth's first
    // period (up to one full period before birth) to the end of the span the
    // periods are laid over (the cycle, repeated to ~120 years, overshooting
    // by at most one period). Check both ends now: past the ephemeris's range
    // the closure below could only panic.
    let total: f64 = scheme.periods.iter().map(|&(_, y)| y).sum();
    let longest = scheme.periods.iter().map(|&(_, y)| y).fold(0.0, f64::max);
    // (Annual charts lay exactly one cycle.)
    let laid = if annual_days.is_some() { total } else { total.max(jyotish_core::dasha::CYCLE_YEARS) };
    let span = laid + longest;
    for jd in [jd_ut, jd_ut - longest * 366.0, jd_ut + span * 366.0] {
        graha_position(jd, Graha::Sun, settings)?;
    }
    let sun_at = move |jd: f64| {
        graha_position(jd, Graha::Sun, settings)
            .expect("sun position (the dasha's span was checked above)")
            .longitude
    };
    let td = TrueDasha::new_with(scheme, moon_longitude, jd_ut, sun_at, seed, backward).reckoned(reckoning);
    // Annual charts (Tithi Pravesha) consolidate the whole cycle into the given
    // number of days (this annual chart to the next) on a linear timeline.
    Ok(match annual_days {
        Some(days) => td.consolidated(days),
        None => td,
    })
}

/// The mahadashas of `scheme` for a birth (actual solar motion). `moon_longitude`
/// is the seed-point longitude in the nakshatra frame (any body in any
/// divisional chart; see [`nakshatra_offset`]); `seed` /
/// `backward` override the scheme's default nakshatra ownership and direction;
/// `reckoning` sets the antardasa order and antizodiacal reckoning.
pub fn dasha_mahadashas(
    scheme: &'static DashaScheme,
    jd_ut: f64,
    moon_longitude: f64,
    settings: Settings,
    seed: Nakshatra,
    backward: bool,
    annual_days: Option<f64>,
    reckoning: Reckoning,
) -> Result<Vec<DashaSpan>> {
    let _swe = swe_lock(); // one atomic step: mode + calculations
    Ok(true_dasha(scheme, jd_ut, moon_longitude, settings, seed, backward, annual_days, reckoning)?.mahadashas())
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
    reckoning: Reckoning,
    span_start: f64,
    span_end: f64,
    lord: Graha,
) -> Result<Vec<DashaSpan>> {
    let _swe = swe_lock(); // one atomic step: mode + calculations
    Ok(true_dasha(scheme, jd_ut, moon_longitude, settings, seed, backward, annual_days, reckoning)?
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

    #[test]
    fn outer_planets_are_computed() {
        let _g = serial();
        let o = outer_planets(2_451_545.0, Settings::default()).unwrap();
        assert_eq!(o.iter().map(|p| p.name).collect::<Vec<_>>(), ["Uranus", "Neptune", "Pluto"]);
        // J2000 (Lahiri): Uranus in Capricorn, Neptune in Capricorn, Pluto in Scorpio.
        let sign = |p: &OuterPlanet| (p.longitude / 30.0) as usize;
        assert_eq!(sign(&o[0]), 9);
        assert_eq!(sign(&o[1]), 9);
        assert_eq!(sign(&o[2]), 7);
    }

    #[test]
    fn position_options_take_effect() {
        let _g = serial();
        let jd = 2_451_545.0;
        let sun = |p: PositionOptions| {
            graha_position(jd, Graha::Sun, Settings { positions: p, ..Settings::default() }).unwrap().longitude
        };
        let truep = sun(PositionOptions::default());
        // Apparent positions add aberration (~20.5") and light-time.
        let apparent = sun(PositionOptions { true_positions: false, ..PositionOptions::default() });
        let d = (apparent - truep).abs() * 3600.0;
        assert!(d > 15.0 && d < 30.0, "{d}");
        // Without aberration the apparent Sun sits close to the true one.
        let no_aberr =
            sun(PositionOptions { true_positions: false, aberration: false, ..PositionOptions::default() });
        assert!((no_aberr - truep).abs() * 3600.0 < 5.0);
        // A topocentric Moon differs from the geocentric by up to ~1° (parallax).
        let moon = |p: PositionOptions| {
            graha_position(jd, Graha::Moon, Settings { positions: p, ..Settings::default() }).unwrap().longitude
        };
        let topo =
            PositionOptions { topocentric: Some(Observer::new(51.5, 0.0, 0.0)), ..PositionOptions::default() };
        let dm = (moon(topo) - moon(PositionOptions::default())).abs();
        assert!(dm > 0.05 && dm < 1.1, "{dm}");
    }

    #[test]
    fn sunrise_definitions_order() {
        let _g = serial();
        let rise = |d: SunriseDefinition| {
            sun_rise_set(2_451_545.0, 51.5, 0.0, Settings { sunrise: d, ..Settings::default() })
                .unwrap()
                .sunrise
                .unwrap()
        };
        // The upper limb rises before the centre, and refraction lifts it earlier still.
        let centre = rise(SunriseDefinition::CentreTrue);
        let limb = rise(SunriseDefinition::LimbTrue);
        let limb_app = rise(SunriseDefinition::LimbApparent);
        let centre_app = rise(SunriseDefinition::CentreApparent);
        assert!(limb < centre && limb_app < limb && centre_app < centre);
        assert!((centre - limb_app) * 1440.0 > 3.0 && (centre - limb_app) * 1440.0 < 15.0);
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
    fn dasha_past_the_ephemeris_range_is_an_error_not_a_panic() {
        let _g = serial();
        // The birth is in range, but the 120-year cycle runs past it.
        let jd = julian_day_ut(2950, 1, 1, 0, 0, 0.0);
        let s = Settings { source: Source::Moshier, ..Settings::default() };
        let moon = graha_position(jd, Graha::Moon, s).unwrap().longitude;
        let vim = &jyotish_core::dasha::VIMSHOTTARI;
        let r = std::panic::catch_unwind(|| {
            dasha_mahadashas(vim, jd, moon, s, vim.seed, vim.backward, None, Reckoning::default()).is_err()
        });
        assert_eq!(r.ok(), Some(true), "expected an Err, not a panic or a result");
    }

    #[test]
    fn gauquelin_sectors_are_refused_not_written_past_the_buffer() {
        let _g = serial();
        assert!(house_cusps(j2000_ut(), 28.6, 77.2, b'G', Settings::default()).is_err());
        assert!(house_cusps(j2000_ut(), 28.6, 77.2, b'P', Settings::default()).is_ok());
    }

    #[test]
    fn true_dasha_matches_jhora_transition() {
        let _g = serial();
        let jd = julian_day_ut(2000, 9, 10, 14, 25, 30.0);
        let s = Settings::default();
        let moon = graha_position(jd, Graha::Moon, s).unwrap().longitude;
        let vim = &jyotish_core::dasha::VIMSHOTTARI;
        let md = dasha_mahadashas(vim, jd, moon, s, vim.seed, vim.backward, None, Reckoning::default()).unwrap();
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
            Reckoning::default(),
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
        let md = dasha_mahadashas(sch, jd, moon, s, sch.seed, sch.backward, None, Reckoning::default()).unwrap();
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
        let s = Settings { ayanamsa: Ayanamsa::PushyaPaksha, ..Settings::default() };
        let sun = graha_position(jd, Graha::Sun, s).unwrap();
        assert!((0.0..360.0).contains(&sun.longitude));
    }

    /// A star's longitude in a cast's zodiac, shift included.
    fn star_in(jd: f64, star: &str, ayanamsa: Ayanamsa) -> f64 {
        let s = Settings { ayanamsa, ..Settings::default() };
        let _swe = swe_lock();
        apply_sidereal_mode(jd, s).unwrap();
        normalize_degrees(star_longitude(jd, star, flags_for(s)).unwrap() + frame_shift())
    }

    #[test]
    fn jhora_star_anchored_ayanamsas_pin_their_stars() {
        let _g = serial();
        // Rohini-Paksha: Aldebaran in the middle of Rohini (16°40' Taurus);
        // Jagannatha: Spica at 180° on the solar-system plane.
        for jd in [j2000_ut(), julian_day_ut(1879, 3, 14, 10, 30, 0.0)] {
            let ald = star_in(jd, "Aldebaran", Ayanamsa::RohiniPaksha);
            assert!((ald - (46.0 + 40.0 / 60.0)).abs() < 1e-9, "Aldebaran at {ald}");
            let spica = star_in(jd, "Spica", Ayanamsa::Jagannatha);
            assert!((spica - 180.0).abs() < 1e-9, "Spica at {spica}");
        }
        // The planets follow: the Sun moves by exactly the change in ayanamsa.
        let jd = j2000_ut();
        let sun =
            |a| graha_position(jd, Graha::Sun, Settings { ayanamsa: a, ..Settings::default() }).unwrap().longitude;
        let ay = |a| ayanamsa_value(jd, a).unwrap();
        let (l, r) = (Ayanamsa::Lahiri, Ayanamsa::RohiniPaksha);
        assert!(((sun(r) - sun(l)) - (ay(l) - ay(r))).abs() < 1e-6);
        assert!((23.0..23.3).contains(&ay(r)), "Rohini-Paksha at J2000 = {}", ay(r));
    }

    #[test]
    fn deva_datta_is_lahiri_less_22_37() {
        let _g = serial();
        let jd = j2000_ut();
        let d = ayanamsa_value(jd, Ayanamsa::Lahiri).unwrap() - ayanamsa_value(jd, Ayanamsa::DevaDatta).unwrap();
        assert!((d - (22.0 / 60.0 + 37.0 / 3600.0)).abs() < 1e-6, "difference {d}");
        let sun =
            |a| graha_position(jd, Graha::Sun, Settings { ayanamsa: a, ..Settings::default() }).unwrap().longitude;
        assert!(((sun(Ayanamsa::DevaDatta) - sun(Ayanamsa::Lahiri)) - d).abs() < 1e-6);
        // The lagna moves with the planets.
        let asc = |a| lagna(jd, 28.6, 77.2, Settings { ayanamsa: a, ..Settings::default() }).unwrap().longitude;
        assert!(((asc(Ayanamsa::DevaDatta) - asc(Ayanamsa::Lahiri)) - d).abs() < 1e-4);
    }

    #[test]
    fn every_ayanamsa_computes_a_plausible_value() {
        let _g = serial();
        // Every selectable ayanamsa must resolve to a finite value and yield a
        // valid sidereal Sun. The Indian ayanamsas sit in the ~19–25° band at
        // J2000; Western ones (De Luce, Djwhal Khul, the galactic centre) reach
        // ~28°.
        let jd = j2000_ut();
        for a in Ayanamsa::SIDEREAL {
            let v = ayanamsa_value(jd, a).unwrap();
            assert!(v.is_finite() && (19.0..29.0).contains(&v), "{a} at J2000 = {v}");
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
            let s = Settings { ayanamsa: ayan, node: NodeModel::True, ..Settings::default() };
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
        assert!((23.8..23.9).contains(&a), "Lahiri ayanamsa at J2000 was {a}, expected ~23.85");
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

    /// Two threads casting in different ayanamsas must each get their own:
    /// setting the global sidereal mode and calculating are one atomic step.
    #[test]
    fn concurrent_casts_keep_their_own_ayanamsa() {
        let _g = serial();
        let jd = j2000_ut();
        let s = |ayanamsa| Settings { ayanamsa, ..Settings::default() };
        let want = compute_grahas(jd, s(Ayanamsa::Lahiri)).unwrap();
        let other = std::thread::spawn(move || {
            for _ in 0..2000 {
                compute_grahas(jd, s(Ayanamsa::FaganBradley)).unwrap();
                ayanamsa_value(jd, Ayanamsa::Raman).unwrap();
            }
        });
        let mut wrong = 0;
        for _ in 0..2000 {
            let got = compute_grahas(jd, s(Ayanamsa::Lahiri)).unwrap();
            if got.iter().zip(&want).any(|(a, b)| (a.longitude - b.longitude).abs() > 1e-9) {
                wrong += 1;
            }
        }
        other.join().unwrap();
        assert_eq!(wrong, 0, "{wrong} of 2000 Lahiri casts came out in another ayanamsa");
    }

    #[test]
    fn custom_node_endpoints_match_mean_and_true() {
        let _g = serial();
        let jd = j2000_ut();
        let s = |node| Settings { node, ..Settings::default() };
        for g in [Graha::Rahu, Graha::Ketu] {
            let m = graha_position(jd, g, s(NodeModel::Mean)).unwrap();
            let t = graha_position(jd, g, s(NodeModel::True)).unwrap();
            let c0 = graha_position(jd, g, s(NodeModel::Custom(0))).unwrap();
            let c1 = graha_position(jd, g, s(NodeModel::Custom(1000))).unwrap();
            assert!((c0.longitude - m.longitude).abs() < 1e-9 && (c0.speed - m.speed).abs() < 1e-12);
            assert!((c1.longitude - t.longitude).abs() < 1e-9 && (c1.speed - t.speed).abs() < 1e-12);
        }
    }

    #[test]
    fn custom_node_halfway_and_ketu_opposite() {
        let _g = serial();
        let jd = j2000_ut();
        let s = |node| Settings { node, ..Settings::default() };
        let m = graha_position(jd, Graha::Rahu, s(NodeModel::Mean)).unwrap();
        let t = graha_position(jd, Graha::Rahu, s(NodeModel::True)).unwrap();
        let rahu = graha_position(jd, Graha::Rahu, s(NodeModel::Custom(500))).unwrap();
        let ketu = graha_position(jd, Graha::Ketu, s(NodeModel::Custom(500))).unwrap();
        let arc = (t.longitude - m.longitude + 540.0) % 360.0 - 180.0;
        let want = (m.longitude + arc / 2.0).rem_euclid(360.0);
        assert!((rahu.longitude - want).abs() < 1e-9, "rahu {} want {want}", rahu.longitude);
        assert!((rahu.speed - (m.speed + t.speed) / 2.0).abs() < 1e-12);
        let opp = (ketu.longitude - rahu.longitude).rem_euclid(360.0);
        assert!((opp - 180.0).abs() < 1e-9, "Ketu {} not opposite Rahu {}", ketu.longitude, rahu.longitude);
    }

    #[test]
    fn blend_takes_short_way_across_aries() {
        assert!((blend_longitude(359.5, 0.8, 500) - 0.15).abs() < 1e-9);
        assert!((blend_longitude(0.8, 359.5, 500) - 0.15).abs() < 1e-9);
        assert!((blend_longitude(10.0, 12.0, 250) - 10.5).abs() < 1e-9);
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

    /// Tropical with nakshatras reckoned from Spica (True Chitra Paksha).
    fn tropical_spica() -> Settings {
        Settings {
            ayanamsa: Ayanamsa::Tropical,
            nakshatra_ayanamsa: Some(Ayanamsa::TrueChitraPaksha),
            ..Settings::default()
        }
    }

    #[test]
    fn tropical_ayanamsa_is_zero() {
        let _g = serial();
        assert_eq!(ayanamsa_value(j2000_ut(), Ayanamsa::Tropical).unwrap(), 0.0);
    }

    #[test]
    fn tropical_positions_are_sidereal_plus_the_ayanamsa() {
        let _g = serial();
        // Tropical and sidereal differ by exactly the ayanamsa, for every body
        // and for the ascendant.
        let jd = julian_day_ut(2000, 9, 10, 14, 25, 30.0);
        let trop = Settings { ayanamsa: Ayanamsa::Tropical, ..Settings::default() };
        let sid = Settings { ayanamsa: Ayanamsa::TrueChitraPaksha, ..Settings::default() };
        let offset =
            compute_grahas(jd, trop).unwrap()[0].longitude - compute_grahas(jd, sid).unwrap()[0].longitude;
        assert!((23.0..25.0).contains(&offset), "offset {offset}");
        for (t, s) in compute_grahas(jd, trop).unwrap().iter().zip(compute_grahas(jd, sid).unwrap()) {
            let d = normalize_degrees(t.longitude - s.longitude - offset + 180.0) - 180.0;
            assert!(d.abs() < 0.1 / 3600.0, "{:?}: off by {}\"", t.graha, d * 3600.0);
        }
        // The Swiss Ephemeris' sidereal ascendant is the tropical one less the
        // ayanamsa *without* nutation, whereas its sidereal planets take
        // nutation out too — so the ascendant's frame difference is the bare
        // ayanamsa, ~17" (nutation in longitude) short of the planets'.
        let tl = lagna(jd, 51.56, -1.78, trop).unwrap().longitude;
        let swiss = Settings { ascendant: AscendantMethod::SwissSidereal, ..sid };
        let sl = lagna(jd, 51.56, -1.78, swiss).unwrap().longitude;
        let ay = ayanamsa_value(jd, Ayanamsa::TrueChitraPaksha).unwrap();
        let d = normalize_degrees(tl - sl - ay + 180.0) - 180.0;
        assert!(d.abs() < 0.1 / 3600.0, "lagna off by {}\"", d * 3600.0);
        // JHora's ascendant takes the planets' ayanamsa and adds back the
        // nutation in longitude.
        let jl = lagna(jd, 51.56, -1.78, sid).unwrap().longitude;
        let nutation = {
            let _l = swe_lock();
            nutation_in_longitude(jd)
        };
        let d = normalize_degrees(tl - jl - offset + nutation + 180.0) - 180.0;
        assert!(d.abs() < 0.1 / 3600.0, "JHora lagna off by {}\"", d * 3600.0);
    }

    #[test]
    fn plain_tropical_reckons_nakshatras_from_the_equinox() {
        let _g = serial();
        let s = Settings { ayanamsa: Ayanamsa::Tropical, ..Settings::default() };
        for p in compute_grahas(j2000_ut(), s).unwrap() {
            assert_eq!(p.nakshatra_longitude, p.longitude);
        }
        assert_eq!(nakshatra_offset(j2000_ut(), s).unwrap(), 0.0);
    }

    #[test]
    fn tropical_spica_takes_signs_tropically_and_nakshatras_from_spica() {
        let _g = serial();
        let jd = julian_day_ut(2000, 9, 10, 14, 25, 30.0);
        let (lat, lon) = (51.56, -1.78);
        let trop = Settings { ayanamsa: Ayanamsa::Tropical, ..Settings::default() };
        let tc = Settings { ayanamsa: Ayanamsa::TrueChitraPaksha, ..Settings::default() };
        let hybrid = compute_grahas(jd, tropical_spica()).unwrap();
        let tropical = compute_grahas(jd, trop).unwrap();
        let sidereal = compute_grahas(jd, tc).unwrap();
        for ((h, t), s) in hybrid.iter().zip(&tropical).zip(&sidereal) {
            assert_eq!(h.longitude, t.longitude, "{:?} sign frame", h.graha);
            assert_eq!(h.rashi, t.rashi);
            let d = normalize_degrees(h.nakshatra_longitude - s.longitude + 180.0) - 180.0;
            assert!(d.abs() < 0.1 / 3600.0, "{:?}: nakshatra off by {}\"", h.graha, d * 3600.0);
            assert_eq!((h.nakshatra.nakshatra, h.nakshatra.pada), (s.nakshatra.nakshatra, s.nakshatra.pada));
        }
        // The lagna is anchored by the same offset as the grahas, so Spica
        // fixes every point alike. That leaves it within nutation (~17") of a
        // True Chitra cast's ascendant, whose frame omits nutation (see
        // `tropical_positions_are_sidereal_plus_the_ayanamsa`).
        let hl = lagna(jd, lat, lon, tropical_spica()).unwrap();
        assert_eq!(hl.longitude, lagna(jd, lat, lon, trop).unwrap().longitude);
        let offset = nakshatra_offset(jd, tropical_spica()).unwrap();
        assert_eq!(hl.nakshatra_longitude, normalize_degrees(hl.longitude - offset));
        let sl = lagna(jd, lat, lon, tc).unwrap();
        let d = normalize_degrees(hl.nakshatra_longitude - sl.longitude + 180.0) - 180.0;
        assert!(d.abs() < 20.0 / 3600.0, "lagna nakshatra off by {}\"", d * 3600.0);
        // The single-graha path agrees with the batch path.
        let moon = graha_position(jd, Graha::Moon, tropical_spica()).unwrap();
        assert_eq!(moon, hybrid[Graha::Moon.index()]);
    }

    #[test]
    fn tropical_spica_dashas_run_on_sidereal_years() {
        let _g = serial();
        // Seeded from the Spica-frame Moon, the dasha must equal the True Chitra
        // dasha exactly: period lengths follow the sidereal Sun, not the
        // tropical one (whose year is ~20 minutes shorter).
        let jd = julian_day_ut(2000, 9, 10, 14, 25, 30.0);
        let tc = Settings { ayanamsa: Ayanamsa::TrueChitraPaksha, ..Settings::default() };
        let vim = &jyotish_core::dasha::VIMSHOTTARI;
        let hybrid_moon = graha_position(jd, Graha::Moon, tropical_spica()).unwrap().nakshatra_longitude;
        let tc_moon = graha_position(jd, Graha::Moon, tc).unwrap().longitude;
        let h = dasha_mahadashas(
            vim,
            jd,
            hybrid_moon,
            tropical_spica(),
            vim.seed,
            vim.backward,
            None,
            Reckoning::default(),
        )
        .unwrap();
        let s =
            dasha_mahadashas(vim, jd, tc_moon, tc, vim.seed, vim.backward, None, Reckoning::default()).unwrap();
        for (a, b) in h.iter().zip(&s) {
            assert_eq!(a.lord, b.lord);
            assert!((a.start_jd - b.start_jd).abs() < 1e-3, "{:?} {} vs {}", a.lord, a.start_jd, b.start_jd);
        }
    }
}
