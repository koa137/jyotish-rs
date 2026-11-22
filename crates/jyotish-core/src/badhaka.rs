//! Badhaka — the obstructing house (badhaka sthana) and its lord (badhakesh),
//! per Prasna Marga / standard usage (PVR Rao, JHora).
//!
//! The badhaka sthana is fixed by the lagna's modality: the 11th house for a
//! movable (chara) lagna, the 9th for a fixed (sthira) lagna, and the 7th for
//! a dual (dvisvabhava) lagna. Whole-sign houses; the sthana's classical lord
//! is the badhakesh.

use crate::graha::Graha;
use crate::rashi::Rashi;

/// The badhaka sthana and its lord for a given lagna.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Badhaka {
    /// House number of the badhaka sthana counted from the lagna: 11 (movable),
    /// 9 (fixed) or 7 (dual).
    pub house: u8,
    /// The sign occupying that house (whole-sign).
    pub sthana: Rashi,
    /// The sthana's classical lord.
    pub badhakesh: Graha,
}

/// Badhaka for the given lagna sign. Works for any chart whose houses are
/// whole-sign from a lagna — rasi, varga, or transit.
pub fn badhaka(lagna: Rashi) -> Badhaka {
    let house: u8 = match lagna.index() % 3 {
        0 => 11, // movable: Aries, Cancer, Libra, Capricorn
        1 => 9,  // fixed: Taurus, Leo, Scorpio, Aquarius
        _ => 7,  // dual: Gemini, Virgo, Sagittarius, Pisces
    };
    let sthana = Rashi::ALL[(lagna.index() + house as usize - 1) % 12];
    Badhaka {
        house,
        sthana,
        badhakesh: sthana.lord(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn house_follows_lagna_modality() {
        for (i, &lagna) in Rashi::ALL.iter().enumerate() {
            let want = match i % 3 {
                0 => 11,
                1 => 9,
                _ => 7,
            };
            assert_eq!(badhaka(lagna).house, want, "lagna {lagna}");
        }
    }

    #[test]
    fn sthana_and_lord_for_each_modality() {
        // Movable: Aries lagna → 11th = Aquarius, badhakesh Saturn.
        let b = badhaka(Rashi::Mesha);
        assert_eq!((b.sthana, b.badhakesh), (Rashi::Kumbha, Graha::Saturn));
        // Fixed: Leo lagna → 9th = Aries, badhakesh Mars.
        let b = badhaka(Rashi::Simha);
        assert_eq!((b.sthana, b.badhakesh), (Rashi::Mesha, Graha::Mars));
        // Dual: Pisces lagna → 7th = Virgo, badhakesh Mercury.
        let b = badhaka(Rashi::Meena);
        assert_eq!((b.sthana, b.badhakesh), (Rashi::Kanya, Graha::Mercury));
    }

    #[test]
    fn known_reference_cases() {
        // JHora reference table: Cancer lagna (movable) → 11th = Taurus, Venus;
        // Scorpio lagna (fixed) → 9th = Cancer, Moon;
        // Gemini lagna (dual) → 7th = Sagittarius, Jupiter.
        let b = badhaka(Rashi::Karka);
        assert_eq!(
            (b.house, b.sthana, b.badhakesh),
            (11, Rashi::Vrishabha, Graha::Venus)
        );
        let b = badhaka(Rashi::Vrishchika);
        assert_eq!(
            (b.house, b.sthana, b.badhakesh),
            (9, Rashi::Karka, Graha::Moon)
        );
        let b = badhaka(Rashi::Mithuna);
        assert_eq!(
            (b.house, b.sthana, b.badhakesh),
            (7, Rashi::Dhanu, Graha::Jupiter)
        );
    }
}
