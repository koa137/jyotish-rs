//! Nakshatras — the twenty-seven lunar mansions, and their padas.

use crate::angle::normalize_degrees;
use std::fmt;

/// Number of nakshatras dividing the zodiac.
pub const NAKSHATRA_COUNT: usize = 27;

/// Degrees spanned by a single nakshatra (360 / 27 = 13°20′).
pub const NAKSHATRA_SPAN_DEG: f64 = 360.0 / NAKSHATRA_COUNT as f64;

/// Degrees spanned by a single pada — one quarter of a nakshatra (3°20′).
pub const PADA_SPAN_DEG: f64 = NAKSHATRA_SPAN_DEG / 4.0;

/// The twenty-seven nakshatras (lunar mansions), in zodiacal order beginning
/// at 0° Mesha with Ashwini.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Nakshatra {
    Ashwini,
    Bharani,
    Krittika,
    Rohini,
    Mrigashira,
    Ardra,
    Punarvasu,
    Pushya,
    Ashlesha,
    Magha,
    PurvaPhalguni,
    UttaraPhalguni,
    Hasta,
    Chitra,
    Swati,
    Vishakha,
    Anuradha,
    Jyeshtha,
    Mula,
    PurvaAshadha,
    UttaraAshadha,
    Shravana,
    Dhanishta,
    Shatabhisha,
    PurvaBhadrapada,
    UttaraBhadrapada,
    Revati,
}

impl Nakshatra {
    /// All twenty-seven nakshatras in zodiacal order.
    pub const ALL: [Nakshatra; NAKSHATRA_COUNT] = [
        Nakshatra::Ashwini,
        Nakshatra::Bharani,
        Nakshatra::Krittika,
        Nakshatra::Rohini,
        Nakshatra::Mrigashira,
        Nakshatra::Ardra,
        Nakshatra::Punarvasu,
        Nakshatra::Pushya,
        Nakshatra::Ashlesha,
        Nakshatra::Magha,
        Nakshatra::PurvaPhalguni,
        Nakshatra::UttaraPhalguni,
        Nakshatra::Hasta,
        Nakshatra::Chitra,
        Nakshatra::Swati,
        Nakshatra::Vishakha,
        Nakshatra::Anuradha,
        Nakshatra::Jyeshtha,
        Nakshatra::Mula,
        Nakshatra::PurvaAshadha,
        Nakshatra::UttaraAshadha,
        Nakshatra::Shravana,
        Nakshatra::Dhanishta,
        Nakshatra::Shatabhisha,
        Nakshatra::PurvaBhadrapada,
        Nakshatra::UttaraBhadrapada,
        Nakshatra::Revati,
    ];

    /// Zero-based index (Ashwini = 0 … Revati = 26).
    pub fn index(self) -> usize {
        Nakshatra::ALL.iter().position(|&n| n == self).unwrap()
    }

    /// Romanized name for display.
    pub fn name(self) -> &'static str {
        match self {
            Nakshatra::Ashwini => "Ashwini",
            Nakshatra::Bharani => "Bharani",
            Nakshatra::Krittika => "Krittika",
            Nakshatra::Rohini => "Rohini",
            Nakshatra::Mrigashira => "Mrigashira",
            Nakshatra::Ardra => "Ardra",
            Nakshatra::Punarvasu => "Punarvasu",
            Nakshatra::Pushya => "Pushya",
            Nakshatra::Ashlesha => "Ashlesha",
            Nakshatra::Magha => "Magha",
            Nakshatra::PurvaPhalguni => "Purva Phalguni",
            Nakshatra::UttaraPhalguni => "Uttara Phalguni",
            Nakshatra::Hasta => "Hasta",
            Nakshatra::Chitra => "Chitra",
            Nakshatra::Swati => "Swati",
            Nakshatra::Vishakha => "Vishakha",
            Nakshatra::Anuradha => "Anuradha",
            Nakshatra::Jyeshtha => "Jyeshtha",
            Nakshatra::Mula => "Mula",
            Nakshatra::PurvaAshadha => "Purva Ashadha",
            Nakshatra::UttaraAshadha => "Uttara Ashadha",
            Nakshatra::Shravana => "Shravana",
            Nakshatra::Dhanishta => "Dhanishta",
            Nakshatra::Shatabhisha => "Shatabhisha",
            Nakshatra::PurvaBhadrapada => "Purva Bhadrapada",
            Nakshatra::UttaraBhadrapada => "Uttara Bhadrapada",
            Nakshatra::Revati => "Revati",
        }
    }
}

impl fmt::Display for Nakshatra {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// A precise position within the nakshatra scheme: which nakshatra, and which
/// of its four padas (quarters), plus the fractional progress through it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NakshatraPosition {
    /// The nakshatra containing the longitude.
    pub nakshatra: Nakshatra,
    /// Pada number, 1..=4.
    pub pada: u8,
    /// Fraction traversed through the nakshatra, in `[0, 1)`.
    pub fraction: f64,
}

impl NakshatraPosition {
    /// Resolve a sidereal ecliptic longitude (degrees) into a nakshatra, pada,
    /// and fractional progress. The input is normalized to `[0, 360)` first.
    ///
    /// ```
    /// use jyotish_core::NakshatraPosition;
    /// use jyotish_core::Nakshatra;
    /// let p = NakshatraPosition::from_longitude(0.0);
    /// assert_eq!(p.nakshatra, Nakshatra::Ashwini);
    /// assert_eq!(p.pada, 1);
    /// ```
    pub fn from_longitude(sidereal_deg: f64) -> NakshatraPosition {
        let long = normalize_degrees(sidereal_deg);
        let index = ((long / NAKSHATRA_SPAN_DEG) as usize).min(NAKSHATRA_COUNT - 1);
        let within = long - index as f64 * NAKSHATRA_SPAN_DEG;
        let pada = ((within / PADA_SPAN_DEG) as u8 + 1).min(4);
        NakshatraPosition {
            nakshatra: Nakshatra::ALL[index],
            pada,
            fraction: within / NAKSHATRA_SPAN_DEG,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn span_constants_are_correct() {
        // 13°20′ and 3°20′ respectively.
        assert!((NAKSHATRA_SPAN_DEG - 13.333_333_333).abs() < 1e-6);
        assert!((PADA_SPAN_DEG - 3.333_333_333).abs() < 1e-6);
    }

    #[test]
    fn start_of_zodiac_is_ashwini_pada_one() {
        let p = NakshatraPosition::from_longitude(0.0);
        assert_eq!(p.nakshatra, Nakshatra::Ashwini);
        assert_eq!(p.pada, 1);
        assert!(p.fraction.abs() < 1e-9);
    }

    #[test]
    fn pada_boundaries() {
        // Just inside pada 2 of Ashwini (past 3°20′).
        let p = NakshatraPosition::from_longitude(3.4);
        assert_eq!(p.nakshatra, Nakshatra::Ashwini);
        assert_eq!(p.pada, 2);

        // Start of the second nakshatra, Bharani, at 13°20′.
        let p = NakshatraPosition::from_longitude(NAKSHATRA_SPAN_DEG + 0.01);
        assert_eq!(p.nakshatra, Nakshatra::Bharani);
        assert_eq!(p.pada, 1);
    }

    #[test]
    fn end_of_zodiac_is_revati() {
        let p = NakshatraPosition::from_longitude(359.999);
        assert_eq!(p.nakshatra, Nakshatra::Revati);
        assert_eq!(p.pada, 4);
    }

    #[test]
    fn all_are_unique_and_ordered() {
        for (i, n) in Nakshatra::ALL.iter().enumerate() {
            assert_eq!(n.index(), i);
        }
    }
}
