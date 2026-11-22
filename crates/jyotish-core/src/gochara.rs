//! Gochara — classical transit results reckoned from the natal Moon.
//!
//! Each graha gives auspicious results while transiting certain houses counted
//! from the Moon's natal sign (its *janma rasi*), and inauspicious results
//! elsewhere. A benefic transit can be cancelled by **vedha** (obstruction):
//! another graha occupying the transit's paired vedha house. The Sun and Saturn
//! never obstruct each other, nor do the Moon and Mercury.
//!
//! Tables follow Phaladeepika (ch. 26). Nodes (Rahu/Ketu) use the Saturn-like
//! 3/6/11 rule and neither cause nor receive vedha.

use crate::graha::Graha;
use crate::rashi::Rashi;

/// Houses (from the Moon) where each graha transits auspiciously, in
/// [`Graha::ALL`] order (Sun..Ketu). Favorable counts: 4,6,3,6,5,9,3,3,3.
const FAVORABLE: [&[u8]; 9] = [
    &[3, 6, 10, 11],                // Sun
    &[1, 3, 6, 7, 10, 11],          // Moon
    &[3, 6, 11],                    // Mars
    &[2, 4, 6, 8, 10, 11],          // Mercury
    &[2, 5, 7, 9, 11],              // Jupiter
    &[1, 2, 3, 4, 5, 8, 9, 11, 12], // Venus
    &[3, 6, 11],                    // Saturn
    &[3, 6, 11],                    // Rahu
    &[3, 6, 11],                    // Ketu
];

/// Vedha pairs `(favorable_house, obstruction_house)` per graha: a benefic
/// transit in `favorable_house` is cancelled when a (non-exempt) graha occupies
/// `obstruction_house`, both counted from the Moon. Only the seven classical
/// grahas carry vedha; the nodes' slots are empty.
const VEDHA: [&[(u8, u8)]; 9] = [
    &[(3, 9), (6, 12), (10, 4), (11, 5)],                 // Sun
    &[(1, 5), (3, 9), (6, 12), (7, 2), (10, 4), (11, 8)], // Moon
    &[(3, 12), (6, 9), (11, 5)],                          // Mars
    &[(2, 5), (4, 3), (6, 9), (8, 1), (10, 8), (11, 12)], // Mercury
    &[(2, 12), (5, 4), (7, 3), (9, 10), (11, 8)],         // Jupiter
    &[
        (1, 8),
        (2, 7),
        (3, 1),
        (4, 10),
        (5, 9),
        (8, 5),
        (9, 11),
        (11, 6),
        (12, 3),
    ], // Venus
    &[(3, 12), (6, 9), (11, 5)],                          // Saturn
    &[],                                                  // Rahu
    &[],                                                  // Ketu
];

/// The vedha-exempt partner of a graha, if any: the Sun/Saturn and Moon/Mercury
/// pairs never obstruct each other.
fn vedha_exempt(graha: usize) -> Option<usize> {
    match graha {
        0 => Some(6), // Sun ↔ Saturn
        6 => Some(0),
        1 => Some(3), // Moon ↔ Mercury
        3 => Some(1),
        _ => None,
    }
}

/// One graha's transit result relative to the natal Moon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GocharaResult {
    /// House (1–12) the graha transits, counted from the Moon's natal sign.
    pub house: u8,
    /// Whether that house is auspicious for this graha (favorable-house table).
    pub favorable: bool,
    /// Whether a benefic transit is cancelled by vedha. Always `false` for an
    /// unfavorable house or for the nodes.
    pub obstructed: bool,
}

/// Compute each graha's gochara from the natal Moon sign and the nine transit
/// signs (Sun..Ketu order). Sign-level, so location-independent.
pub fn gochara_from_moon(moon: Rashi, transit_signs: [Rashi; 9]) -> [GocharaResult; 9] {
    // House of every graha from the Moon, precomputed for the vedha scan.
    let houses: [u8; 9] = std::array::from_fn(|p| house_from(moon, transit_signs[p]));

    std::array::from_fn(|p| {
        let house = houses[p];
        let favorable = FAVORABLE[p].contains(&house);
        let obstructed = favorable
            && VEDHA[p]
                .iter()
                .find(|(fav, _)| *fav == house)
                .is_some_and(|(_, vedha_house)| {
                    (0..7)
                        .any(|q| q != p && vedha_exempt(p) != Some(q) && houses[q] == *vedha_house)
                });
        GocharaResult {
            house,
            favorable,
            obstructed,
        }
    })
}

/// Whole-sign house (1–12) of `sign` counted from `reference`.
fn house_from(reference: Rashi, sign: Rashi) -> u8 {
    (((sign as i32 - reference as i32).rem_euclid(12)) + 1) as u8
}

/// Graha label used for gochara displays (its usual English name).
pub fn gochara_grahas() -> [Graha; 9] {
    Graha::ALL
}

#[cfg(test)]
mod tests {
    use super::*;
    use Rashi::*;

    #[test]
    fn favorable_house_counts_match_classical_tables() {
        let counts: Vec<usize> = FAVORABLE.iter().map(|h| h.len()).collect();
        assert_eq!(counts, vec![4, 6, 3, 6, 5, 9, 3, 3, 3]);
        // Every vedha entry pairs with an actual favorable house.
        for p in 0..9 {
            for (fav, _) in VEDHA[p] {
                assert!(
                    FAVORABLE[p].contains(fav),
                    "vedha house {fav} not favorable for graha {p}"
                );
            }
        }
    }

    #[test]
    fn house_counting_is_whole_sign_from_moon() {
        // Moon in Aries: a graha in Aries is the 1st, Taurus the 2nd, Pisces the 12th.
        assert_eq!(house_from(Mesha, Mesha), 1);
        assert_eq!(house_from(Mesha, Vrishabha), 2);
        assert_eq!(house_from(Mesha, Meena), 12);
        // Wrap-around: Moon in Pisces, graha in Aries is the 2nd.
        assert_eq!(house_from(Meena, Mesha), 2);
    }

    #[test]
    fn saturn_favorable_in_third_from_moon() {
        // Moon in Aries → 3rd house is Gemini. Saturn there is favorable.
        let mut signs = [Mesha; 9];
        signs[6] = Mithuna; // Saturn in Gemini (3rd from Aries)
        let g = gochara_from_moon(Mesha, signs);
        assert_eq!(g[6].house, 3);
        assert!(g[6].favorable);
        assert!(!g[6].obstructed); // no planet in the vedha house (12th = Pisces)
    }

    #[test]
    fn vedha_cancels_a_benefic_saturn_transit() {
        // Saturn in the 3rd (Gemini) is benefic, but its vedha house is the 12th
        // (Pisces). A planet there — say Jupiter — obstructs the good result.
        let mut signs = [Mesha; 9];
        signs[6] = Mithuna; // Saturn 3rd
        signs[4] = Meena; // Jupiter 12th (vedha of Saturn's 3rd)
        let g = gochara_from_moon(Mesha, signs);
        assert!(g[6].favorable);
        assert!(g[6].obstructed);
    }

    #[test]
    fn sun_and_saturn_do_not_obstruct_each_other() {
        // Sun benefic in 3rd (Gemini); its vedha house is the 9th (Sagittarius).
        // Saturn in the 9th would normally obstruct — but Sun/Saturn are exempt.
        let mut signs = [Mesha; 9];
        signs[0] = Mithuna; // Sun 3rd
        signs[6] = Dhanu; // Saturn 9th (would be Sun's vedha)
        let g = gochara_from_moon(Mesha, signs);
        assert!(g[0].favorable);
        assert!(!g[0].obstructed); // exemption holds
    }
}
