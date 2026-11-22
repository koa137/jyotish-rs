//! Panchanga — the five limbs of the Vedic day (tithi, vara, nakshatra, yoga,
//! karana). Pure functions of the sidereal Sun and Moon longitudes; no I/O.

use crate::graha::Graha;
use std::fmt;

/// Fortnight (waxing/waning).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paksha {
    Shukla,
    Krishna,
}

/// The 15 tithi names within a paksha (index 14 = the full/new-moon tithi).
const TITHI_NAMES: [&str; 15] = [
    "Pratipada",
    "Dwitiya",
    "Tritiya",
    "Chaturthi",
    "Panchami",
    "Shashthi",
    "Saptami",
    "Ashtami",
    "Navami",
    "Dashami",
    "Ekadashi",
    "Dwadashi",
    "Trayodashi",
    "Chaturdashi",
    "Purnima",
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
        let paksha = if idx < 15 {
            Paksha::Shukla
        } else {
            Paksha::Krishna
        };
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

/// The 27 nitya-yogas, from `(Sun + Moon)` sidereal longitude / 13°20′.
const YOGA_NAMES: [&str; 27] = [
    "Vishkambha",
    "Priti",
    "Ayushman",
    "Saubhagya",
    "Shobhana",
    "Atiganda",
    "Sukarma",
    "Dhriti",
    "Shula",
    "Ganda",
    "Vriddhi",
    "Dhruva",
    "Vyaghata",
    "Harshana",
    "Vajra",
    "Siddhi",
    "Vyatipata",
    "Variyana",
    "Parigha",
    "Shiva",
    "Siddha",
    "Sadhya",
    "Shubha",
    "Shukla",
    "Brahma",
    "Indra",
    "Vaidhriti",
];

/// A nitya-yoga: 0..27.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Yoga {
    pub index: u8,
}

impl Yoga {
    pub fn name(self) -> &'static str {
        YOGA_NAMES[self.index as usize]
    }
}

impl fmt::Display for Yoga {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The nitya-yoga from sidereal Sun and Moon longitudes.
pub fn yoga(sun_longitude: f64, moon_longitude: f64) -> Yoga {
    let sum = (sun_longitude + moon_longitude).rem_euclid(360.0);
    // 27 divisions of 13°20′ each.
    let index = ((sum / (360.0 / 27.0)).floor() as usize).min(26) as u8;
    Yoga { index }
}

/// The 7 movable (chara) karanas, cycling through the month.
const MOVABLE_KARANAS: [&str; 7] = [
    "Bava", "Balava", "Kaulava", "Taitila", "Gara", "Vanija", "Vishti",
];

/// A karana (half-tithi). The four fixed karanas bookend the month; the seven
/// movable karanas repeat eight times between them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Karana {
    pub name: &'static str,
}

impl fmt::Display for Karana {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name)
    }
}

/// The karana from sidereal Sun and Moon longitudes. There are 60 half-tithis
/// (6° of elongation each) in a synodic month; the fixed karanas fall at
/// half-tithi 0 (Kimstughna) and 57–59 (Shakuni, Chatushpada, Naga).
pub fn karana(sun_longitude: f64, moon_longitude: f64) -> Karana {
    let half = ((elongation(sun_longitude, moon_longitude) / 6.0).floor() as i64).rem_euclid(60);
    let name = match half {
        0 => "Kimstughna",
        57 => "Shakuni",
        58 => "Chatushpada",
        59 => "Naga",
        n => MOVABLE_KARANAS[((n - 1).rem_euclid(7)) as usize],
    };
    Karana { name }
}

/// The seven weekday-lords. Constructed from a weekday index (0 = Sunday) so
/// this crate stays free of a date library; callers with `chrono` pass
/// `weekday.num_days_from_sunday() as u8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vara {
    Sunday,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

impl Vara {
    pub const ALL: [Vara; 7] = [
        Vara::Sunday,
        Vara::Monday,
        Vara::Tuesday,
        Vara::Wednesday,
        Vara::Thursday,
        Vara::Friday,
        Vara::Saturday,
    ];

    /// From a weekday index, 0 = Sunday … 6 = Saturday (wraps modulo 7).
    pub fn from_index(index: u8) -> Vara {
        Vara::ALL[(index % 7) as usize]
    }

    pub fn name(self) -> &'static str {
        match self {
            Vara::Sunday => "Sunday",
            Vara::Monday => "Monday",
            Vara::Tuesday => "Tuesday",
            Vara::Wednesday => "Wednesday",
            Vara::Thursday => "Thursday",
            Vara::Friday => "Friday",
            Vara::Saturday => "Saturday",
        }
    }

    /// The graha ruling this weekday.
    pub fn lord(self) -> Graha {
        match self {
            Vara::Sunday => Graha::Sun,
            Vara::Monday => Graha::Moon,
            Vara::Tuesday => Graha::Mars,
            Vara::Wednesday => Graha::Mercury,
            Vara::Thursday => Graha::Jupiter,
            Vara::Friday => Graha::Venus,
            Vara::Saturday => Graha::Saturn,
        }
    }
}

impl fmt::Display for Vara {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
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

    #[test]
    fn yoga_from_sum() {
        assert_eq!(yoga(0.0, 0.0).to_string(), "Vishkambha");
        assert_eq!(yoga(10.0, 10.0).to_string(), "Priti"); // sum 20° -> index 1
                                                           // Sum just under 360° stays in the last yoga.
        assert_eq!(yoga(359.0, 0.9).to_string(), "Vaidhriti");
    }

    #[test]
    fn karana_fixed_and_movable() {
        assert_eq!(karana(0.0, 0.0).to_string(), "Kimstughna"); // half 0
        assert_eq!(karana(0.0, 6.0).to_string(), "Bava"); // half 1
        assert_eq!(karana(0.0, 12.0).to_string(), "Balava"); // half 2
        assert_eq!(karana(0.0, 342.0).to_string(), "Shakuni"); // half 57
        assert_eq!(karana(0.0, 348.0).to_string(), "Chatushpada"); // half 58
        assert_eq!(karana(0.0, 354.0).to_string(), "Naga"); // half 59
    }

    #[test]
    fn vara_index_and_lord() {
        assert_eq!(Vara::from_index(0), Vara::Sunday);
        assert_eq!(Vara::from_index(0).lord(), Graha::Sun);
        assert_eq!(Vara::from_index(4), Vara::Thursday);
        assert_eq!(Vara::from_index(4).lord(), Graha::Jupiter);
        assert_eq!(Vara::from_index(6).lord(), Graha::Saturn);
        assert_eq!(Vara::from_index(7), Vara::Sunday); // wraps
    }
}
