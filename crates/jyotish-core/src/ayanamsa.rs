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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Ayanamsa {
    /// Lahiri / Chitrapaksha — the Indian government standard, most common.
    #[default]
    Lahiri,
    /// B. V. Raman's ayanamsa.
    Raman,
    /// K. S. Krishnamurti (KP system).
    Krishnamurti,
    /// Fagan–Bradley (Western sidereal).
    FaganBradley,
    /// True Chitra Paksha (Chitra star fixed at exactly 180°).
    TrueChitraPaksha,
    /// Pushya-Paksha / True Pushya (P. V. R. Narasimha Rao, 2013): Delta Cancri
    /// (Asellus Australis) fixed at 16° Cancer (106°).
    PushyaPaksha,
    /// Rohini-Paksha (JHora): Aldebaran fixed in the middle of Rohini, 16°40′
    /// Taurus (46°40′).
    RohiniPaksha,
    /// Jagannatha (JHora): Spica fixed at 180°, with longitudes measured on
    /// the solar system's invariable plane rather than the ecliptic.
    Jagannatha,
    /// Deva-datta (JHora): Lahiri less 0°22′37″.
    DevaDatta,
    /// True Revati (ζ Piscium fixed at 359°50′).
    TrueRevati,
    /// True Mula (Chandra Hari): λ Scorpii (Shaula) fixed at 0° Sagittarius.
    TrueMula,
    /// Krishnamurti–Senthil (KP variant; Swiss `KRISHNAMURTI_VP291`).
    KrishnamurtiSenthil,
    /// Usha–Shashi.
    UshaShashi,
    /// Sri Yukteshwar (from *The Holy Science*).
    Yukteshwar,
    /// Surya Siddhanta.
    SuryaSiddhanta,
    /// Surya Siddhanta with the mean Sun.
    SuryaSiddhantaMeanSun,
    /// Aryabhata.
    Aryabhata,
    /// Aryabhata with the mean Sun.
    AryabhataMeanSun,
    /// Surya Siddhanta, Citra-based.
    SsCitra,
    /// Surya Siddhanta, Revati-based.
    SsRevati,
    /// J. N. Bhasin.
    JnBhasin,
    /// De Luce.
    DeLuce,
    /// Djwhal Khul.
    DjwhalKhul,
    /// Aldebaran at 15° Taurus.
    Aldebaran15Tau,
    /// The galactic centre at 0° Sagittarius.
    GalacticCentre0Sag,
    /// Hipparchos.
    Hipparchos,
    /// Sassanian.
    Sassanian,
    /// No ayanamsa: the tropical zodiac, reckoned from the vernal equinox.
    /// Its value is zero at every instant.
    Tropical,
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
            Ayanamsa::PushyaPaksha => "Pushya-Paksha (True Pushya)",
            Ayanamsa::TrueRevati => "True Revati",
            Ayanamsa::RohiniPaksha => "Rohini-Paksha (Aldebaran at 16°40′ Taurus)",
            Ayanamsa::Jagannatha => "Jagannatha (Spica, solar-system plane)",
            Ayanamsa::DevaDatta => "Deva-datta",
            Ayanamsa::TrueMula => "True Mula (Chandra Hari)",
            Ayanamsa::KrishnamurtiSenthil => "Krishnamurti (KP-Senthil)",
            Ayanamsa::UshaShashi => "Usha–Shashi",
            Ayanamsa::Yukteshwar => "Sri Yukteshwar",
            Ayanamsa::SuryaSiddhanta => "Surya Siddhanta",
            Ayanamsa::SuryaSiddhantaMeanSun => "Surya Siddhanta (mean Sun)",
            Ayanamsa::Aryabhata => "Aryabhata",
            Ayanamsa::AryabhataMeanSun => "Aryabhata (mean Sun)",
            Ayanamsa::SsCitra => "SS Citra",
            Ayanamsa::SsRevati => "SS Revati",
            Ayanamsa::JnBhasin => "J. N. Bhasin",
            Ayanamsa::DeLuce => "De Luce",
            Ayanamsa::DjwhalKhul => "Djwhal Khul",
            Ayanamsa::Aldebaran15Tau => "Aldebaran at 15° Taurus",
            Ayanamsa::GalacticCentre0Sag => "Galactic Centre at 0° Sagittarius",
            Ayanamsa::Hipparchos => "Hipparchos",
            Ayanamsa::Sassanian => "Sassanian",
            Ayanamsa::Tropical => "Tropical",
        }
    }

    /// Whether this is the tropical zodiac rather than a sidereal one.
    pub fn is_tropical(self) -> bool {
        self == Ayanamsa::Tropical
    }

    /// Every sidereal ayanamsa, in menu order (Lahiri first). [`Ayanamsa::Tropical`]
    /// is not among them: it is the absence of an ayanamsa.
    pub const SIDEREAL: [Ayanamsa; 27] = [
        Ayanamsa::Lahiri,
        Ayanamsa::TrueChitraPaksha,
        Ayanamsa::PushyaPaksha,
        Ayanamsa::RohiniPaksha,
        Ayanamsa::Jagannatha,
        Ayanamsa::DevaDatta,
        Ayanamsa::TrueRevati,
        Ayanamsa::TrueMula,
        Ayanamsa::Raman,
        Ayanamsa::Krishnamurti,
        Ayanamsa::KrishnamurtiSenthil,
        Ayanamsa::FaganBradley,
        Ayanamsa::UshaShashi,
        Ayanamsa::Yukteshwar,
        Ayanamsa::SuryaSiddhanta,
        Ayanamsa::SuryaSiddhantaMeanSun,
        Ayanamsa::Aryabhata,
        Ayanamsa::AryabhataMeanSun,
        Ayanamsa::SsCitra,
        Ayanamsa::SsRevati,
        Ayanamsa::JnBhasin,
        Ayanamsa::DeLuce,
        Ayanamsa::DjwhalKhul,
        Ayanamsa::Aldebaran15Tau,
        Ayanamsa::GalacticCentre0Sag,
        Ayanamsa::Hipparchos,
        Ayanamsa::Sassanian,
    ];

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
