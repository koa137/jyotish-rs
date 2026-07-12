//! Arudha padas — the "images" of the houses (A1 = Arudha Lagna … A12 =
//! Upapada). Sign-level (rasi) computation, per Jaimini / PVR Rao.
//!
//! The arudha of a house is the reflection of its lord's position across it:
//! count from the house to the sign holding its lord, then count that many
//! signs again. If the result lands in the house itself (1st) or the 7th, it is
//! moved to the 10th from there (an arudha never sits in its own or 7th house).

use crate::graha::Graha;
use crate::jaimini::stronger_planet;
use crate::rashi::Rashi;

/// The acting lord of a sign. Scorpio and Aquarius take the stronger of their
/// two co-lords (Mars/Ketu, Saturn/Rahu) by Jaimini strength; the rest use the
/// classical single lord.
fn acting_lord(sign: usize, signs: &[usize; 9], degrees: &[f64; 9]) -> Graha {
    match sign {
        7 => stronger_planet(Graha::Mars, Graha::Ketu, signs, degrees), // Scorpio
        10 => stronger_planet(Graha::Saturn, Graha::Rahu, signs, degrees), // Aquarius
        _ => Rashi::ALL[sign].lord(),
    }
}

/// The twelve bhava arudhas from the lagna, at the sign level. Index 0 is A1
/// (Arudha Lagna); index 11 is A12 (Upapada). `signs[i]` / `degrees[i]` are the
/// sign (0–11) and degree-in-sign of graha `i` (`Graha as usize`: 0 = Sun …
/// 8 = Ketu).
pub fn bhava_arudhas(lagna: Rashi, signs: &[usize; 9], degrees: &[f64; 9]) -> [Rashi; 12] {
    let base = lagna.index();
    let mut out = [Rashi::Mesha; 12];
    for (i, slot) in out.iter_mut().enumerate() {
        let house = (base + i) % 12; // sign of the (i+1)-th house from lagna
        let lord_house = signs[acting_lord(house, signs, degrees) as usize];
        // Reflection: as far beyond the lord as the lord is from the house.
        let mut arudha = (2 * lord_house + 12 - house) % 12;
        let from_house = (arudha + 12 - house) % 12; // 0 = 1st, 6 = 7th
        if from_house == 0 || from_house == 6 {
            arudha = (arudha + 9) % 12; // the 10th from the arudha
        }
        *slot = Rashi::ALL[arudha];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Place one graha in a given sign (index by `Graha as usize`), the rest in
    /// Aries, all at 0°.
    fn only(graha: Graha, sign: usize) -> ([usize; 9], [f64; 9]) {
        let mut signs = [0usize; 9];
        signs[graha as usize] = sign;
        (signs, [0.0; 9])
    }

    #[test]
    fn arudha_lagna_reflection_and_exception() {
        // Lagna Aries; its lord Mars in the 2nd (Taurus). A1 reflects to the 3rd
        // (Gemini) — not the 1st/7th, so it stands.
        let (s, d) = only(Graha::Mars, 1);
        assert_eq!(bhava_arudhas(Rashi::Mesha, &s, &d)[0], Rashi::Mithuna);

        // Lord Mars in Aries: reflection lands in the 1st house → moves to the
        // 10th (Capricorn).
        let (s, d) = only(Graha::Mars, 0);
        assert_eq!(bhava_arudhas(Rashi::Mesha, &s, &d)[0], Rashi::Makara);

        // Lord in the 4th (Cancer) reflects to the 7th (Libra) → exception moves
        // it to the 10th from there (Cancer).
        let (s, d) = only(Graha::Mars, 3);
        assert_eq!(bhava_arudhas(Rashi::Mesha, &s, &d)[0], Rashi::Karka);
    }
}
