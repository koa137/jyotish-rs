//! Grahas — the nine planetary bodies of jyotish.

use std::fmt;

/// The nine grahas (planets) used in Vedic astrology.
///
/// Rahu and Ketu are the lunar nodes (north and south respectively); they are
/// mathematically derived points rather than physical bodies, but are treated
/// as full grahas in jyotish.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Graha {
    /// Sun — Surya
    Sun,
    /// Moon — Chandra
    Moon,
    /// Mars — Mangala / Kuja
    Mars,
    /// Mercury — Budha
    Mercury,
    /// Jupiter — Guru / Brihaspati
    Jupiter,
    /// Venus — Shukra
    Venus,
    /// Saturn — Shani
    Saturn,
    /// North lunar node — Rahu
    Rahu,
    /// South lunar node — Ketu
    Ketu,
}

impl Graha {
    /// All nine grahas in the conventional order.
    pub const ALL: [Graha; 9] = [
        Graha::Sun,
        Graha::Moon,
        Graha::Mars,
        Graha::Mercury,
        Graha::Jupiter,
        Graha::Venus,
        Graha::Saturn,
        Graha::Rahu,
        Graha::Ketu,
    ];

    /// This graha's position in [`Graha::ALL`] (Sun = 0 … Ketu = 8).
    pub fn index(self) -> usize {
        Graha::ALL.iter().position(|&g| g == self).unwrap()
    }

    /// English name for this graha — the default for display.
    pub fn english_name(self) -> &'static str {
        match self {
            Graha::Sun => "Sun",
            Graha::Moon => "Moon",
            Graha::Mars => "Mars",
            Graha::Mercury => "Mercury",
            Graha::Jupiter => "Jupiter",
            Graha::Venus => "Venus",
            Graha::Saturn => "Saturn",
            Graha::Rahu => "Rahu",
            Graha::Ketu => "Ketu",
        }
    }

    /// Sanskrit name (romanized) for this graha.
    pub fn sanskrit_name(self) -> &'static str {
        match self {
            Graha::Sun => "Surya",
            Graha::Moon => "Chandra",
            Graha::Mars => "Mangala",
            Graha::Mercury => "Budha",
            Graha::Jupiter => "Guru",
            Graha::Venus => "Shukra",
            Graha::Saturn => "Shani",
            Graha::Rahu => "Rahu",
            Graha::Ketu => "Ketu",
        }
    }
}

impl fmt::Display for Graha {
    /// Defaults to the English name; use [`Graha::sanskrit_name`] for Sanskrit.
    /// (Rahu and Ketu have no English equivalent and keep their names.)
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.english_name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_contains_nine_unique_grahas() {
        assert_eq!(Graha::ALL.len(), 9);
        for (i, a) in Graha::ALL.iter().enumerate() {
            for b in &Graha::ALL[i + 1..] {
                assert_ne!(a, b);
            }
        }
    }

    #[test]
    fn names_are_present() {
        assert_eq!(Graha::Jupiter.sanskrit_name(), "Guru");
        assert_eq!(Graha::Jupiter.english_name(), "Jupiter");
        // Display defaults to English.
        assert_eq!(Graha::Jupiter.to_string(), "Jupiter");
    }
}
