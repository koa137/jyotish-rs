//! Ayanamsa — the offset between the tropical and sidereal zodiacs.
//!
//! Jyotish uses the sidereal zodiac, fixed against the stars. Ephemeris
//! libraries typically return tropical longitudes, so a chosen ayanamsa is
//! subtracted to obtain sidereal longitude:
//!
//! ```text
//! sidereal_longitude = tropical_longitude - ayanamsa
//! ```
//!
//! Different schools use different ayanamsa definitions. The exact value for a
//! given instant is time-dependent and will be sourced from the ephemeris
//! layer once integrated; this enum names the schemes we intend to support.

use crate::angle::normalize_degrees;
use std::fmt;

/// Selectable ayanamsa schemes.
///
/// The variants mirror the most widely used definitions in jyotish software.
/// The numeric value for a given date is not encoded here — it comes from the
/// ephemeris — but [`Ayanamsa::apply`] performs the sidereal conversion once a
/// value is known.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ayanamsa {
    /// Lahiri / Chitrapaksha — the Indian government standard, most common.
    Lahiri,
    /// B. V. Raman's ayanamsa.
    Raman,
    /// K. S. Krishnamurti (KP system).
    Krishnamurti,
    /// Fagan–Bradley (Western sidereal).
    FaganBradley,
    /// True Chitra Paksha (Chitra star fixed at exactly 180°).
    TrueChitraPaksha,
    /// Pushya-Paksha (P. V. R. Narasimha Rao, 2013): Delta Cancri (Asellus
    /// Australis) fixed at 16° Cancer (106°).
    PushyaPaksha,
}

impl Ayanamsa {
    /// Human-readable name.
    pub fn name(self) -> &'static str {
        match self {
            Ayanamsa::Lahiri => "Lahiri (Chitrapaksha)",
            Ayanamsa::Raman => "Raman",
            Ayanamsa::Krishnamurti => "Krishnamurti (KP)",
            Ayanamsa::FaganBradley => "Fagan–Bradley",
            Ayanamsa::TrueChitraPaksha => "True Chitra Paksha",
            Ayanamsa::PushyaPaksha => "Pushya-Paksha",
        }
    }

    /// Convert a tropical longitude to sidereal by subtracting `ayanamsa_deg`
    /// (the ayanamsa value in degrees for the relevant instant), normalizing
    /// the result to `[0, 360)`.
    ///
    /// ```
    /// use jyotish_core::Ayanamsa;
    /// // With a ~24° ayanamsa, tropical 30° becomes sidereal ~6°.
    /// let sidereal = Ayanamsa::Lahiri.apply(30.0, 24.0);
    /// assert!((sidereal - 6.0).abs() < 1e-9);
    /// ```
    pub fn apply(self, tropical_deg: f64, ayanamsa_deg: f64) -> f64 {
        normalize_degrees(tropical_deg - ayanamsa_deg)
    }
}

impl fmt::Display for Ayanamsa {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl Default for Ayanamsa {
    fn default() -> Self {
        Ayanamsa::Lahiri
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_lahiri() {
        assert_eq!(Ayanamsa::default(), Ayanamsa::Lahiri);
    }

    #[test]
    fn apply_subtracts_and_wraps() {
        // Tropical 10° with a 24° ayanamsa wraps to 346° sidereal.
        let s = Ayanamsa::Lahiri.apply(10.0, 24.0);
        assert!((s - 346.0).abs() < 1e-9);
    }
}
