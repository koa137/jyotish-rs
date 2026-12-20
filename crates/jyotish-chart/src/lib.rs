//! Birth-data handling and chart assembly for jyotish-rs.
//!
//! This crate turns a human-friendly birth record — local date, time, time
//! zone, and place — into the UT instant the ephemeris needs, then assembles a
//! complete sidereal chart (grahas + lagna).
//!
//! ```
//! use jyotish_chart::{BirthData, Zone, cast_chart};
//! use jyotish_ephemeris::Settings;
//! use chrono_tz::Asia::Kolkata;
//!
//! let birth = BirthData {
//!     year: 2000, month: 5, day: 26, hour: 15, minute: 6, second: 0,
//!     zone: Zone::Iana(Kolkata),
//!     latitude: 28.6139, longitude: 77.2090, // New Delhi
//! };
//! let chart = cast_chart(&birth, Settings::default()).unwrap();
//! assert_eq!(chart.grahas.len(), 9);
//! ```

mod arudha;
mod birth;
mod panchanga;
mod sahama;
mod special_points;

pub use arudha::bhava_arudhas;
pub use birth::{BirthData, BirthError, Zone};
pub use panchanga::{day_bounds, panchanga, Panchanga};
pub use sahama::{is_day_birth, sahamas};
pub use special_points::{special_points, special_points_with, RisePoint, SpecialPoint, UpagrahaOptions};

/// The Swiss Ephemeris sidereal mode is process-global, so tests across this
/// crate that cast with different ayanamsas must share one lock — a per-module
/// mutex would let them run concurrently and corrupt the global mode.
#[cfg(test)]
pub(crate) static SIDEREAL_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

// Re-export the time-zone type so callers can name zones without depending on
// `chrono_tz` directly: `"Asia/Kolkata".parse::<Tz>()`.
pub use chrono_tz::Tz;

use jyotish_core::{normalize_degrees, NakshatraPosition};
use jyotish_ephemeris::{compute_grahas, lagna, GrahaPosition, Lagna, Settings};
use std::fmt;

/// Errors from casting a chart.
#[derive(Debug, Clone, PartialEq)]
pub enum ChartError {
    /// The birth data could not be resolved to a UT instant.
    Birth(BirthError),
    /// The ephemeris computation failed.
    Ephemeris(jyotish_ephemeris::EphemerisError),
}

impl fmt::Display for ChartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ChartError::Birth(e) => write!(f, "birth data: {e}"),
            ChartError::Ephemeris(e) => write!(f, "ephemeris: {e}"),
        }
    }
}

impl std::error::Error for ChartError {}

impl From<BirthError> for ChartError {
    fn from(e: BirthError) -> Self {
        ChartError::Birth(e)
    }
}

impl From<jyotish_ephemeris::EphemerisError> for ChartError {
    fn from(e: jyotish_ephemeris::EphemerisError) -> Self {
        ChartError::Ephemeris(e)
    }
}

/// A cast sidereal chart: the nine grahas and the ascendant, for a birth
/// moment and place.
#[derive(Debug, Clone, PartialEq)]
pub struct Chart {
    /// The UT Julian Day the chart was computed for.
    pub jd_ut: f64,
    /// The nine grahas, in [`jyotish_core::Graha::ALL`] order.
    pub grahas: Vec<GrahaPosition>,
    /// The ascendant (lagna).
    pub lagna: Lagna,
    /// The settings used (ayanamsa, node model, ephemeris source).
    pub settings: Settings,
}

impl Chart {
    /// How far the nakshatra frame sits behind the sign frame for this chart,
    /// in degrees — zero unless the settings split them (tropical signs with
    /// sidereal nakshatras). See [`jyotish_ephemeris::nakshatra_offset`].
    pub fn nakshatra_offset(&self) -> f64 {
        let p = &self.grahas[0];
        normalize_degrees(p.longitude - p.nakshatra_longitude + 180.0) - 180.0
    }

    /// The nakshatra-frame longitude of any sign-frame longitude in this chart
    /// — a divisional-chart position, a special point, an arudha.
    pub fn nakshatra_longitude(&self, sign_longitude: f64) -> f64 {
        normalize_degrees(sign_longitude - self.nakshatra_offset())
    }

    /// The nakshatra and pada of any sign-frame longitude in this chart.
    pub fn nakshatra_of(&self, sign_longitude: f64) -> NakshatraPosition {
        NakshatraPosition::from_longitude(self.nakshatra_longitude(sign_longitude))
    }
}

/// Cast a full sidereal chart from birth data.
pub fn cast_chart(birth: &BirthData, settings: Settings) -> Result<Chart, ChartError> {
    let jd_ut = birth.julian_day_ut()?;
    let grahas = compute_grahas(jd_ut, settings)?;
    let lagna = lagna(jd_ut, birth.latitude, birth.longitude, settings)?;
    Ok(Chart { jd_ut, grahas, lagna, settings })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono_tz::Europe::London;
    use jyotish_core::{Ayanamsa, Graha, Rashi};

    fn swindon() -> BirthData {
        BirthData {
            year: 2000,
            month: 9,
            day: 10,
            hour: 15,
            minute: 25,
            second: 30,
            zone: Zone::Iana(London),
            latitude: 51.56,
            longitude: -1.78,
        }
    }

    #[test]
    fn tropical_spica_chart_reckons_nakshatras_from_spica() {
        let _g = SIDEREAL_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let hybrid = cast_chart(
            &swindon(),
            Settings {
                ayanamsa: Ayanamsa::Tropical,
                nakshatra_ayanamsa: Some(Ayanamsa::TrueChitraPaksha),
                ..Settings::default()
            },
        )
        .unwrap();
        let sidereal =
            cast_chart(&swindon(), Settings { ayanamsa: Ayanamsa::TrueChitraPaksha, ..Settings::default() })
                .unwrap();
        // ~24° apart in 2000: the tropical Sun is in Virgo, the sidereal in Leo.
        assert!((23.5..24.5).contains(&hybrid.nakshatra_offset()));
        let sun = hybrid.grahas[Graha::Sun.index()];
        assert_eq!(sun.rashi, Rashi::Kanya);
        assert_eq!(sidereal.grahas[Graha::Sun.index()].rashi, Rashi::Simha);
        // Any sign-frame longitude maps into the Spica frame by the same offset.
        assert_eq!(hybrid.nakshatra_of(sun.longitude), sun.nakshatra);
        let moon = hybrid.grahas[Graha::Moon.index()];
        assert_eq!(moon.nakshatra.nakshatra, sidereal.grahas[Graha::Moon.index()].nakshatra.nakshatra);
    }

    #[test]
    fn single_frame_charts_have_no_offset() {
        let _g = SIDEREAL_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        for a in [Ayanamsa::Lahiri, Ayanamsa::Tropical] {
            let c = cast_chart(&swindon(), Settings { ayanamsa: a, ..Settings::default() }).unwrap();
            assert_eq!(c.nakshatra_offset(), 0.0, "{a}");
        }
    }
}
