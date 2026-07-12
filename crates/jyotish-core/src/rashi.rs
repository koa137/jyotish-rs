//! Rashis — the twelve signs of the sidereal zodiac.

use crate::angle::normalize_degrees;
use std::fmt;

/// Number of degrees spanned by a single rashi.
pub const RASHI_SPAN_DEG: f64 = 30.0;

/// The twelve rashis (zodiac signs), each spanning 30° of the sidereal zodiac.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Rashi {
    /// Aries — Mesha
    Mesha,
    /// Taurus — Vrishabha
    Vrishabha,
    /// Gemini — Mithuna
    Mithuna,
    /// Cancer — Karka
    Karka,
    /// Leo — Simha
    Simha,
    /// Virgo — Kanya
    Kanya,
    /// Libra — Tula
    Tula,
    /// Scorpio — Vrishchika
    Vrishchika,
    /// Sagittarius — Dhanu
    Dhanu,
    /// Capricorn — Makara
    Makara,
    /// Aquarius — Kumbha
    Kumbha,
    /// Pisces — Meena
    Meena,
}

impl Rashi {
    /// All twelve rashis in zodiacal order, starting from Mesha (Aries).
    pub const ALL: [Rashi; 12] = [
        Rashi::Mesha,
        Rashi::Vrishabha,
        Rashi::Mithuna,
        Rashi::Karka,
        Rashi::Simha,
        Rashi::Kanya,
        Rashi::Tula,
        Rashi::Vrishchika,
        Rashi::Dhanu,
        Rashi::Makara,
        Rashi::Kumbha,
        Rashi::Meena,
    ];

    /// The rashi containing the given sidereal ecliptic longitude (degrees).
    ///
    /// The longitude is normalized to `[0, 360)` first, so any real input is
    /// accepted.
    ///
    /// ```
    /// use jyotish_core::Rashi;
    /// assert_eq!(Rashi::from_longitude(0.0), Rashi::Mesha);
    /// assert_eq!(Rashi::from_longitude(45.0), Rashi::Vrishabha);
    /// assert_eq!(Rashi::from_longitude(359.9), Rashi::Meena);
    /// ```
    pub fn from_longitude(sidereal_deg: f64) -> Rashi {
        let index = (normalize_degrees(sidereal_deg) / RASHI_SPAN_DEG) as usize;
        // Guard against the theoretical index==12 from floating point at exactly 360.
        Rashi::ALL[index.min(11)]
    }

    /// Zero-based index of this rashi (Mesha = 0 … Meena = 11).
    pub fn index(self) -> usize {
        Rashi::ALL.iter().position(|&r| r == self).unwrap()
    }

    /// The classical ruling graha of this sign. (Scorpio and Aquarius also have
    /// Ketu and Rahu as co-lords; this returns the traditional planet.)
    pub fn lord(self) -> crate::graha::Graha {
        use crate::graha::Graha::*;
        match self {
            Rashi::Mesha => Mars,
            Rashi::Vrishabha => Venus,
            Rashi::Mithuna => Mercury,
            Rashi::Karka => Moon,
            Rashi::Simha => Sun,
            Rashi::Kanya => Mercury,
            Rashi::Tula => Venus,
            Rashi::Vrishchika => Mars,
            Rashi::Dhanu => Jupiter,
            Rashi::Makara => Saturn,
            Rashi::Kumbha => Saturn,
            Rashi::Meena => Jupiter,
        }
    }

    /// English (Western tropical) name for this rashi — the default for display.
    pub fn english_name(self) -> &'static str {
        match self {
            Rashi::Mesha => "Aries",
            Rashi::Vrishabha => "Taurus",
            Rashi::Mithuna => "Gemini",
            Rashi::Karka => "Cancer",
            Rashi::Simha => "Leo",
            Rashi::Kanya => "Virgo",
            Rashi::Tula => "Libra",
            Rashi::Vrishchika => "Scorpio",
            Rashi::Dhanu => "Sagittarius",
            Rashi::Makara => "Capricorn",
            Rashi::Kumbha => "Aquarius",
            Rashi::Meena => "Pisces",
        }
    }

    /// Sanskrit name (romanized) for this rashi.
    pub fn sanskrit_name(self) -> &'static str {
        match self {
            Rashi::Mesha => "Mesha",
            Rashi::Vrishabha => "Vrishabha",
            Rashi::Mithuna => "Mithuna",
            Rashi::Karka => "Karka",
            Rashi::Simha => "Simha",
            Rashi::Kanya => "Kanya",
            Rashi::Tula => "Tula",
            Rashi::Vrishchika => "Vrishchika",
            Rashi::Dhanu => "Dhanu",
            Rashi::Makara => "Makara",
            Rashi::Kumbha => "Kumbha",
            Rashi::Meena => "Meena",
        }
    }
}

impl fmt::Display for Rashi {
    /// Defaults to the English name; use [`Rashi::sanskrit_name`] for Sanskrit.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.english_name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boundaries_map_to_correct_rashi() {
        assert_eq!(Rashi::from_longitude(0.0), Rashi::Mesha);
        assert_eq!(Rashi::from_longitude(29.999), Rashi::Mesha);
        assert_eq!(Rashi::from_longitude(30.0), Rashi::Vrishabha);
        assert_eq!(Rashi::from_longitude(330.0), Rashi::Meena);
        assert_eq!(Rashi::from_longitude(360.0), Rashi::Mesha); // wraps
    }

    #[test]
    fn display_defaults_to_english() {
        assert_eq!(Rashi::Mesha.to_string(), "Aries");
        assert_eq!(Rashi::Vrishchika.to_string(), "Scorpio");
        assert_eq!(Rashi::Mesha.sanskrit_name(), "Mesha");
    }

    #[test]
    fn index_round_trips() {
        for (i, r) in Rashi::ALL.iter().enumerate() {
            assert_eq!(r.index(), i);
        }
    }
}
