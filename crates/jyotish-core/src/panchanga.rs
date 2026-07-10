//! Panchanga — the five limbs of the Vedic day (tithi, vara, nakshatra, yoga,
//! karana). Pure functions of the sidereal Sun and Moon longitudes; no I/O.

use std::fmt;

/// Fortnight (waxing/waning).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paksha {
    Shukla,
    Krishna,
}

/// The 15 tithi names within a paksha (index 14 = the full/new-moon tithi).
const TITHI_NAMES: [&str; 15] = [
    "Pratipada", "Dwitiya", "Tritiya", "Chaturthi", "Panchami", "Shashthi", "Saptami", "Ashtami",
    "Navami", "Dashami", "Ekadashi", "Dwadashi", "Trayodashi", "Chaturdashi", "Purnima",
];

/// A tithi (lunar day): 0..30 over the synodic month.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tithi {
    /// 0..=29 (0 = first tithi of Shukla paksha).
    pub index: u8,
    pub paksha: Paksha,
}

/// Signed-free elongation Moon−Sun, wrapped to `[0, 360)`.
pub(crate) fn elongation(sun: f64, moon: f64) -> f64 {
    (moon - sun).rem_euclid(360.0)
}

impl Tithi {
    /// The tithi for a Moon−Sun elongation (degrees). Elongation is
    /// ayanamsa-independent, so this holds for sidereal or tropical inputs.
    pub fn from_elongation(elongation_deg: f64) -> Tithi {
        let idx = ((elongation_deg.rem_euclid(360.0) / 12.0).floor() as i64).rem_euclid(30) as u8;
        let paksha = if idx < 15 { Paksha::Shukla } else { Paksha::Krishna };
        Tithi { index: idx, paksha }
    }
}

impl fmt::Display for Tithi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let idx = self.index as usize;
        // Preserves the historical labels: index 14 -> "Shukla Purnima",
        // index 29 -> "Krishna Amavasya".
        if idx < 15 {
            write!(f, "Shukla {}", TITHI_NAMES[idx])
        } else if idx == 29 {
            f.write_str("Krishna Amavasya")
        } else {
            write!(f, "Krishna {}", TITHI_NAMES[idx - 15])
        }
    }
}

/// The tithi from sidereal Sun and Moon longitudes.
pub fn tithi(sun_longitude: f64, moon_longitude: f64) -> Tithi {
    Tithi::from_elongation(elongation(sun_longitude, moon_longitude))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tithi_names_and_paksha() {
        // Elongation 54° -> Shukla Panchami (5th).
        let t = tithi(0.0, 54.0);
        assert_eq!(t.index, 4);
        assert_eq!(t.paksha, Paksha::Shukla);
        assert_eq!(t.to_string(), "Shukla Panchami");
        // New moon -> Shukla Pratipada.
        assert_eq!(tithi(100.0, 100.0).to_string(), "Shukla Pratipada");
        // Elongation 180° -> Krishna Pratipada.
        assert_eq!(tithi(0.0, 180.0).to_string(), "Krishna Pratipada");
        // Just short of new moon -> Krishna Amavasya (30th).
        let a = tithi(0.0, 354.0);
        assert_eq!(a.index, 29);
        assert_eq!(a.paksha, Paksha::Krishna);
        assert_eq!(a.to_string(), "Krishna Amavasya");
        // Full moon -> Shukla Purnima.
        assert_eq!(tithi(0.0, 174.0).to_string(), "Shukla Purnima");
    }
}
