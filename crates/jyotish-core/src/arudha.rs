//! Arudha padas — the "images" of the houses (A1 = Arudha Lagna … A12 =
//! Upapada). Sign-level (rasi) computation, per Jaimini / PVR Rao.
//!
//! The arudha of a house is the reflection of its lord's position across it:
//! count from the house to the sign holding its lord, then count that many
//! signs again. If the result lands in the house itself (1st) or the 7th, it is
//! moved to the 10th from there (an arudha never sits in its own or 7th house).

use crate::graha::Graha;
use crate::jaimini_strength::{CoLordRules, Placements, StrengthOverrides};
use crate::rashi::Rashi;

/// JHora's arudha options: the exceptions (an arudha never in its own house
/// or the 7th) and Rahu/Ketu as lords of Aquarius/Scorpio when stronger.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArudhaOptions {
    pub exceptions: bool,
    pub nodes_as_lords: bool,
}

impl Default for ArudhaOptions {
    fn default() -> Self {
        ArudhaOptions { exceptions: true, nodes_as_lords: true }
    }
}

/// The acting lord of a sign. With `nodes_as_lords`, Scorpio and Aquarius take
/// the stronger of their two co-lords (Mars/Ketu, Saturn/Rahu) by JHora's
/// co-lord rules; otherwise every sign has its classical single lord.
fn acting_lord(sign: usize, signs: &[usize; 9], degrees: &[f64; 9], nodes_as_lords: bool) -> Graha {
    if nodes_as_lords && (sign == 7 || sign == 10) {
        // Arudhas never take the rasi dasa dialog's hand-set strengths.
        let p = Placements { signs: *signs, degrees: *degrees, overrides: StrengthOverrides::default() };
        return Graha::ALL[p.lord(sign, CoLordRules::Brahma)];
    }
    Rashi::ALL[sign].lord()
}

/// The twelve bhava arudhas from the lagna, at the sign level. Index 0 is A1
/// (Arudha Lagna); index 11 is A12 (Upapada). `signs[i]` / `degrees[i]` are the
/// sign (0–11) and degree-in-sign of graha `i` (`Graha as usize`: 0 = Sun …
/// 8 = Ketu).
pub fn bhava_arudhas(lagna: Rashi, signs: &[usize; 9], degrees: &[f64; 9]) -> [Rashi; 12] {
    bhava_arudhas_with(lagna, signs, degrees, ArudhaOptions::default())
}

/// [`bhava_arudhas`] under the given options.
pub fn bhava_arudhas_with(
    lagna: Rashi,
    signs: &[usize; 9],
    degrees: &[f64; 9],
    opts: ArudhaOptions,
) -> [Rashi; 12] {
    let base = lagna.index();
    let mut out = [Rashi::Mesha; 12];
    for (i, slot) in out.iter_mut().enumerate() {
        let house = (base + i) % 12; // sign of the (i+1)-th house from lagna
        let lord_house = signs[acting_lord(house, signs, degrees, opts.nodes_as_lords) as usize];
        // Reflection: as far beyond the lord as the lord is from the house.
        let mut arudha = (2 * lord_house + 12 - house) % 12;
        let from_house = (arudha + 12 - house) % 12; // 0 = 1st, 6 = 7th
        if opts.exceptions && (from_house == 0 || from_house == 6) {
            arudha = (arudha + 9) % 12; // the 10th from the arudha
        }
        *slot = Rashi::ALL[arudha];
    }
    out
}

/// PVR Rao's divisional-chart arudhas (never released in JHora): the houses
/// are the varga's signs, counted from the varga lagna, but each house lord is
/// found where it sits in the RASI (D1). Count from the varga house to the
/// lord's D1 sign, as far again, then the usual exceptions. For Scorpio and
/// Aquarius the stronger co-lord (Mars/Ketu, Saturn/Rahu) is chosen by its
/// placement in the VARGA. `varga_*` / `rasi_*` are each graha's sign (0–11)
/// and degree in the varga and in the D1.
pub fn varga_arudhas_from_rasi(
    varga_lagna: Rashi,
    varga_signs: &[usize; 9],
    varga_degrees: &[f64; 9],
    rasi_signs: &[usize; 9],
    opts: ArudhaOptions,
) -> [Rashi; 12] {
    let base = varga_lagna.index();
    let mut out = [Rashi::Mesha; 12];
    for (i, slot) in out.iter_mut().enumerate() {
        let house = (base + i) % 12;
        let lord = acting_lord(house, varga_signs, varga_degrees, opts.nodes_as_lords);
        let lord_sign = rasi_signs[lord as usize];
        let mut arudha = (2 * lord_sign + 12 - house) % 12;
        let from_house = (arudha + 12 - house) % 12;
        if opts.exceptions && (from_house == 0 || from_house == 6) {
            arudha = (arudha + 9) % 12;
        }
        *slot = Rashi::ALL[arudha];
    }
    out
}

/// The twelve bhava arudha *longitudes* (PVR degree method). Each house's lord
/// is reflected across the house's cusp: `A = 2·L − B`, where the cusp `B` runs
/// on equal houses from the ascendant (which sits at the 1st house's middle),
/// with PVR's −90° "padamsa transit" correction when the arudha lands in the
/// same or 7th house. `ascendant` and `longitudes[i]` (`Graha as usize`) are
/// full sidereal longitudes `[0, 360)`.
pub fn bhava_arudha_longitudes(ascendant: f64, longitudes: &[f64; 9]) -> [f64; 12] {
    bhava_arudha_longitudes_with(ascendant, longitudes, ArudhaOptions::default())
}

/// [`bhava_arudha_longitudes`] under the given options.
pub fn bhava_arudha_longitudes_with(ascendant: f64, longitudes: &[f64; 9], opts: ArudhaOptions) -> [f64; 12] {
    let mut signs = [0usize; 9];
    let mut degrees = [0.0f64; 9];
    for i in 0..9 {
        let l = longitudes[i].rem_euclid(360.0);
        signs[i] = (l / 30.0).floor() as usize % 12;
        degrees[i] = l % 30.0;
    }
    let mut out = [0.0f64; 12];
    for (i, slot) in out.iter_mut().enumerate() {
        let cusp = (ascendant + i as f64 * 30.0).rem_euclid(360.0);
        let house_sign = (cusp / 30.0).floor() as usize % 12;
        let lord = acting_lord(house_sign, &signs, &degrees, opts.nodes_as_lords);
        let lord_lon = longitudes[lord as usize].rem_euclid(360.0);
        let mut a = (2.0 * lord_lon - cusp).rem_euclid(360.0);
        // −90° when the arudha falls in the house's own or 7th 30° span.
        let start = (cusp - 15.0).rem_euclid(360.0);
        let delta = (a - start).rem_euclid(360.0);
        if opts.exceptions && ((0.0..30.0).contains(&delta) || (180.0..210.0).contains(&delta)) {
            a = (a - 90.0).rem_euclid(360.0);
        }
        *slot = a;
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

    #[test]
    fn rao_varga_arudha_uses_rasi_lord() {
        // D20 lagna Aries, Mars in Cancer in the D1 (wherever it is in the D20):
        // Aries→Cancer is the 4th, the 4th again is Libra (the 7th), so the
        // exception takes the 10th from Libra — Cancer.
        let (s, _d) = only(Graha::Mars, 3);
        let vs = [0usize; 9]; // everything in Aries in the varga
        let a = varga_arudhas_from_rasi(Rashi::Mesha, &vs, &[0.0; 9], &s, ArudhaOptions::default());
        assert_eq!(a[0], Rashi::Karka);
    }

    #[test]
    fn rao_varga_arudha_co_lord_strength_from_varga() {
        // Varga lagna Aquarius. In the varga, Rahu is conjoined by two grahas and
        // Saturn sits alone, so Rahu is the stronger co-lord there. Its D1 sign
        // (Taurus) decides: Aq→Ta is the 4th, again → Leo (the 7th), so the
        // exception gives Taurus. (Saturn, by its D1 Libra, would give Gemini.)
        let mut vs = [0usize; 9];
        vs[Graha::Saturn as usize] = 5; // Virgo, alone
        vs[Graha::Rahu as usize] = 2; // Gemini, with Sun and Moon
        vs[Graha::Sun as usize] = 2;
        vs[Graha::Moon as usize] = 2;
        vs[Graha::Ketu as usize] = 8;
        let mut rs = [0usize; 9];
        rs[Graha::Rahu as usize] = 1; // Taurus in the D1
        rs[Graha::Saturn as usize] = 6; // Libra in the D1
        let a = varga_arudhas_from_rasi(Rashi::Kumbha, &vs, &[0.0; 9], &rs, ArudhaOptions::default());
        assert_eq!(a[0], Rashi::Vrishabha);
    }

    #[test]
    fn chennai_arudha_longitudes_match_jhora() {
        // PyJHora's Chennai chart (True Pushya): ascendant + full graha
        // longitudes, and JHora's expected A1..A12 longitudes.
        let ascendant = 293.5809;
        let longitudes = [
            232.7004, 188.0946, 146.6749, 251.0716, 266.9632, // Su Mo Ma Me Ju
            204.8523, 337.9424, 162.8372, 342.8372, // Ve Sa Ra Ke
        ];
        let want = [
            22.3039, 352.3039, 90.3455, 269.7689, 356.1236, 58.5623, // A1..A6
            262.6084, 231.8199, 328.5623, 116.1236, 92.0936, 180.3455, // A7..A12
        ];
        let got = bhava_arudha_longitudes(ascendant, &longitudes);
        for i in 0..12 {
            let diff = (got[i] - want[i] + 180.0).rem_euclid(360.0) - 180.0;
            assert!(diff.abs() < 0.01, "A{}: got {} want {}", i + 1, got[i], want[i]);
        }
    }
}
