//! Arudha padas — the "images" of the houses (A1 = Arudha Lagna … A12 =
//! Upapada). Sign-level (rasi) computation, per Jaimini / PVR Rao.
//!
//! The arudha of a house is the reflection of its lord's position across it:
//! count from the house to the sign holding its lord, then count that many
//! signs again. If the result lands in the house itself (1st) or the 7th, it is
//! moved to the 10th from there (an arudha never sits in its own or 7th house).

use crate::graha::Graha;
use crate::rashi::Rashi;

/// The bhava arudha (pada) of each of the twelve houses from the lagna, at the
/// sign level. Index 0 is A1 (Arudha Lagna); index 11 is A12 (Upapada).
/// `sign_of` returns the rasi a graha occupies in the chart.
///
/// Uses the classical single sign-lords; Scorpio's and Aquarius's co-lordships
/// (Ketu, Rahu) are not yet weighed for strength.
pub fn bhava_arudhas(lagna: Rashi, sign_of: impl Fn(Graha) -> Rashi) -> [Rashi; 12] {
    let base = lagna.index();
    let mut out = [Rashi::Mesha; 12];
    for (i, slot) in out.iter_mut().enumerate() {
        let house = (base + i) % 12; // sign of the (i+1)-th house from lagna
        let lord_house = sign_of(Rashi::ALL[house].lord()).index();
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

    #[test]
    fn arudha_lagna_reflection_and_exception() {
        // Lagna Aries; its lord Mars in the 2nd (Taurus). Arudha Lagna reflects
        // to the 3rd (Gemini) — not the 1st/7th, so it stands.
        let mars_in_taurus = |g: Graha| match g {
            Graha::Mars => Rashi::Vrishabha,
            _ => Rashi::Mesha,
        };
        let a = bhava_arudhas(Rashi::Mesha, mars_in_taurus);
        assert_eq!(a[0], Rashi::Mithuna); // A1 = Gemini

        // Lord Mars *in* Aries: reflection lands in the 1st house, so the arudha
        // moves to the 10th from there (Capricorn).
        let mars_in_aries = |_g: Graha| Rashi::Mesha;
        let a = bhava_arudhas(Rashi::Mesha, mars_in_aries);
        assert_eq!(a[0], Rashi::Makara); // A1 = Capricorn

        // Lord in the 4th (Cancer) reflects to the 7th (Libra) → exception moves
        // it to the 10th from there (Cancer).
        let mars_in_cancer = |g: Graha| match g {
            Graha::Mars => Rashi::Karka,
            _ => Rashi::Mesha,
        };
        assert_eq!(bhava_arudhas(Rashi::Mesha, mars_in_cancer)[0], Rashi::Karka);
    }
}
