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
pub use panchanga::{panchanga, Panchanga};
pub use sahama::sahamas;
pub use special_points::{special_points, SpecialPoint};

/// The Swiss Ephemeris sidereal mode is process-global, so tests across this
/// crate that cast with different ayanamsas must share one lock — a per-module
/// mutex would let them run concurrently and corrupt the global mode.
#[cfg(test)]
pub(crate) static SIDEREAL_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

// Re-export the time-zone type so callers can name zones without depending on
// `chrono_tz` directly: `"Asia/Kolkata".parse::<Tz>()`.
pub use chrono_tz::Tz;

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

/// Cast a full sidereal chart from birth data.
pub fn cast_chart(birth: &BirthData, settings: Settings) -> Result<Chart, ChartError> {
    let jd_ut = birth.julian_day_ut()?;
    let grahas = compute_grahas(jd_ut, settings)?;
    let lagna = lagna(jd_ut, birth.latitude, birth.longitude, settings)?;
    Ok(Chart {
        jd_ut,
        grahas,
        lagna,
        settings,
    })
}
