//! Jaimini rasi (sign-based) dashas.
//!
//! Unlike the nakshatra dashas (each period ruled by a graha), a rasi dasha's
//! periods are ruled by **rashis**. This module implements **Narayana Dasha**
//! (Padakrama), ported from PVR Rao's PyJHora so results match JHora.
//!
//! The output is ephemeris-free (period lengths in years); the caller maps years
//! onto a calendar using a year length and the birth instant.

use crate::graha::Graha;
use crate::jaimini::{acting_lord, exaltation_adjustment, stronger_rasi};
use crate::rashi::Rashi;

/// Signs that "rise back-first" — the Narayana duration counts *to* these signs
/// rather than *from* them.
const EVEN_FOOTED: [usize; 6] = [3, 4, 5, 9, 10, 11];

/// An antardasha within a maha: the ruling rashi and its length in years.
#[derive(Debug, Clone, PartialEq)]
pub struct RasiAntar {
    pub sign: Rashi,
    pub years: f64,
}

/// A mahadasha: the ruling rashi, its length in years, and its 12 antardashas.
#[derive(Debug, Clone, PartialEq)]
pub struct RasiMaha {
    pub sign: Rashi,
    pub years: f64,
    pub antars: Vec<RasiAntar>,
}

/// Number of rashis counting zodiacally from `a` to `b`, inclusive (1–12).
fn count_rasis(a: usize, b: usize) -> usize {
    (b + 12 - a) % 12 + 1
}

/// Narayana length (years) of the dasha of `sign`: the count between the sign
/// and its lord's sign (direction set by the sign's "footedness"), minus one
/// (0 → 12), then ±1 if the lord is exalted / debilitated.
fn duration(sign: usize, signs: &[usize; 9], degrees: &[f64; 9]) -> f64 {
    let lord = acting_lord(sign, signs, degrees);
    let house_of_lord = signs[lord as usize];
    let count = if EVEN_FOOTED.contains(&sign) {
        count_rasis(house_of_lord, sign)
    } else {
        count_rasis(sign, house_of_lord)
    };
    let mut period = count as i32 - 1;
    if period <= 0 {
        // Lord sits in the dasha rasi itself → fixed 12 years, no exaltation
        // adjustment (JHora keeps this at 12 even for an exalted lord).
        period = 12;
    } else {
        period += exaltation_adjustment(lord, house_of_lord);
    }
    period as f64
}

/// The 12 antardasha rashis for the maha of `dhasa_rasi`, in order. Seeded by
/// the stronger of the maha lord's sign and its 7th's lord's sign; direction is
/// forward from an odd seed (backward from even), forced forward if Saturn is in
/// the seed, flipped if Ketu is in the maha sign. (PyJHora `_narayana_antardhasa`.)
fn antar_order(dhasa_rasi: usize, signs: &[usize; 9], degrees: &[f64; 9]) -> [usize; 12] {
    let lord_sign = signs[acting_lord(dhasa_rasi, signs, degrees) as usize];
    let seventh = (dhasa_rasi + 6) % 12;
    let lord7_sign = signs[acting_lord(seventh, signs, degrees) as usize];
    let seed = stronger_rasi(lord_sign, lord7_sign, signs, degrees);

    let mut direction: i32 = if seed % 2 == 0 { 1 } else { -1 }; // even index = odd sign
    if signs[Graha::Saturn as usize] == seed {
        direction = 1;
    }
    if signs[Graha::Ketu as usize] == dhasa_rasi {
        direction = -direction;
    }
    std::array::from_fn(|i| (seed as i32 + direction * i as i32).rem_euclid(12) as usize)
}

fn build_maha(sign: usize, years: f64, signs: &[usize; 9], degrees: &[f64; 9]) -> RasiMaha {
    let antars = antar_order(sign, signs, degrees)
        .iter()
        .map(|&s| RasiAntar {
            sign: Rashi::ALL[s],
            years: years / 12.0,
        })
        .collect();
    RasiMaha {
        sign: Rashi::ALL[sign],
        years,
        antars,
    }
}

/// The full Narayana dasha: 24 mahadashas (two cycles of the 12-sign
/// progression). `signs[i]`/`degrees[i]` are graha `i`'s sign (0–11) and
/// degree-in-sign; `lagna_sign` is the ascendant's sign.
pub fn narayana(signs: &[usize; 9], degrees: &[f64; 9], lagna_sign: usize) -> Vec<RasiMaha> {
    // Rasi (D1) seed: the stronger of the lagna and its 7th.
    let seed = stronger_rasi(lagna_sign, (lagna_sign + 6) % 12, signs, degrees);
    narayana_from_seed(signs, degrees, seed)
}

/// Narayana dasha from an already-chosen seed sign (the varga positions do the
/// rest). Used directly for divisional charts, whose seed follows a different
/// rule — see [`narayana_divisional_seed`].
pub fn narayana_from_seed(signs: &[usize; 9], degrees: &[f64; 9], seed: usize) -> Vec<RasiMaha> {
    // Progression order, with the Ketu/Saturn-in-seed exceptions.
    let progression = if signs[Graha::Ketu as usize] == seed {
        NARAYANA_KETU[seed]
    } else if signs[Graha::Saturn as usize] == seed {
        NARAYANA_SATURN[seed]
    } else {
        NARAYANA_NORMAL[seed]
    };

    let cycle1: Vec<f64> = progression
        .iter()
        .map(|&s| duration(s, signs, degrees))
        .collect();

    let mut mahas = Vec::with_capacity(24);
    for (i, &s) in progression.iter().enumerate() {
        mahas.push(build_maha(s, cycle1[i], signs, degrees));
    }
    // Cycle 2: each sign's complementary length (12 − cycle-1), never negative.
    for (i, &s) in progression.iter().enumerate() {
        mahas.push(build_maha(s, (12.0 - cycle1[i]).max(0.0), signs, degrees));
    }
    mahas
}

/// The Narayana seed sign for a **divisional** chart D-`n` (n > 1). Per PyJHora:
/// take the n-th house from the D1 (rasi) lagna, find its lord, locate that lord
/// in the divisional chart, and return the stronger of that sign and its 7th.
/// `d1_*` are the rasi-chart positions; `varga_*` the divisional-chart positions.
pub fn narayana_divisional_seed(
    d1_signs: &[usize; 9],
    d1_degrees: &[f64; 9],
    d1_lagna_sign: usize,
    varga_signs: &[usize; 9],
    varga_degrees: &[f64; 9],
    n: usize,
) -> usize {
    let seed_house = (d1_lagna_sign + n - 1) % 12;
    let lord = acting_lord(seed_house, d1_signs, d1_degrees);
    let lord_sign = varga_signs[lord as usize];
    stronger_rasi(lord_sign, (lord_sign + 6) % 12, varga_signs, varga_degrees)
}

/// **Chara Dasha** (KN Rao method — PyJHora's default). Seed is the lagna; the
/// 12 mahadashas run consecutively from it, forward unless the 9th-from-seed is
/// an even-footed sign (then reverse). Durations use the same lord-placement
/// rule as Narayana. Antardashas follow the maha progression order (PyJHora
/// KN Rao `_antardhasa` method 2 — the same order under every maha).
pub fn chara(signs: &[usize; 9], degrees: &[f64; 9], lagna_sign: usize) -> Vec<RasiMaha> {
    let ninth = (lagna_sign + 8) % 12;
    let forward = !EVEN_FOOTED.contains(&ninth);
    let progression: [usize; 12] = std::array::from_fn(|h| {
        if forward {
            (lagna_sign + h) % 12
        } else {
            (lagna_sign + 12 - h) % 12
        }
    });
    progression
        .iter()
        .map(|&s| {
            let years = duration(s, signs, degrees);
            let antars = progression
                .iter()
                .map(|&a| RasiAntar {
                    sign: Rashi::ALL[a],
                    years: years / 12.0,
                })
                .collect();
            RasiMaha {
                sign: Rashi::ALL[s],
                years,
                antars,
            }
        })
        .collect()
}

// Narayana progression tables (seed sign → 12-sign order), from PyJHora const.py.
#[rustfmt::skip]
const NARAYANA_NORMAL: [[usize; 12]; 12] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
    [1, 8, 3, 10, 5, 0, 7, 2, 9, 4, 11, 6],
    [2, 10, 6, 5, 1, 9, 8, 4, 0, 11, 7, 3],
    [3, 2, 1, 0, 11, 10, 9, 8, 7, 6, 5, 4],
    [4, 9, 2, 7, 0, 5, 10, 3, 8, 1, 6, 11],
    [5, 9, 1, 2, 6, 10, 11, 3, 7, 8, 0, 4],
    [6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5],
    [7, 2, 9, 4, 11, 6, 1, 8, 3, 10, 5, 0],
    [8, 4, 0, 11, 7, 3, 2, 10, 6, 5, 1, 9],
    [9, 8, 7, 6, 5, 4, 3, 2, 1, 0, 11, 10],
    [10, 3, 8, 1, 6, 11, 4, 9, 2, 7, 0, 5],
    [11, 3, 7, 8, 0, 4, 5, 9, 1, 2, 6, 10],
];

#[rustfmt::skip]
const NARAYANA_SATURN: [[usize; 12]; 12] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
    [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 0],
    [2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1],
    [3, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2],
    [4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3],
    [5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 4],
    [6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5],
    [7, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6],
    [8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7],
    [9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 8],
    [10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    [11, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
];

#[rustfmt::skip]
const NARAYANA_KETU: [[usize; 12]; 12] = [
    [0, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1],
    [1, 6, 11, 4, 9, 2, 7, 0, 5, 10, 3, 8],
    [2, 6, 10, 11, 3, 7, 8, 0, 4, 5, 9, 1],
    [3, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2],
    [4, 11, 6, 1, 8, 3, 10, 5, 0, 7, 2, 9],
    [5, 1, 9, 8, 4, 0, 11, 7, 3, 2, 10, 6],
    [6, 5, 4, 3, 2, 1, 0, 11, 10, 9, 8, 7],
    [7, 0, 5, 10, 3, 8, 1, 6, 11, 4, 9, 2],
    [8, 0, 4, 5, 9, 1, 2, 6, 10, 11, 3, 7],
    [9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 8],
    [10, 5, 0, 7, 2, 9, 4, 11, 6, 1, 8, 3],
    [11, 7, 3, 2, 10, 6, 5, 1, 9, 8, 4, 0],
];

#[cfg(test)]
mod tests {
    use super::*;

    // A simple chart: every graha at 10° of a distinct sign, lagna in Aries.
    fn chart() -> ([usize; 9], [f64; 9]) {
        let signs: [usize; 9] = [0, 1, 2, 3, 4, 5, 6, 7, 8];
        let degrees = [10.0f64; 9];
        (signs, degrees)
    }

    #[test]
    fn narayana_has_24_mahas_over_two_cycles() {
        let (signs, degrees) = chart();
        let mahas = narayana(&signs, &degrees, 0);
        assert_eq!(mahas.len(), 24);
        // The two cycles share the same sign order.
        for i in 0..12 {
            assert_eq!(mahas[i].sign, mahas[i + 12].sign);
        }
        // Each maha has 12 antardashas summing (with rounding) to the maha length.
        for m in &mahas {
            assert_eq!(m.antars.len(), 12);
            let sum: f64 = m.antars.iter().map(|a| a.years).sum();
            assert!((sum - m.years).abs() < 1e-9);
        }
    }

    #[test]
    fn a_sign_and_its_complement_sum_to_twelve() {
        let (signs, degrees) = chart();
        let mahas = narayana(&signs, &degrees, 0);
        // cycle-1 length + cycle-2 length == 12 for each sign (before clamping,
        // durations here stay within [1,12] so no clamping occurs).
        for i in 0..12 {
            assert!((mahas[i].years + mahas[i + 12].years - 12.0).abs() < 1e-9);
        }
    }

    #[test]
    fn durations_are_in_range() {
        let (signs, degrees) = chart();
        for m in narayana(&signs, &degrees, 0) {
            assert!(m.years >= 0.0 && m.years <= 13.0);
        }
    }

    #[test]
    fn exalted_lord_adds_a_year_but_not_when_in_own_dasha_rasi() {
        // Mercury (graha index 3) in Virgo (5), exalted there.
        let mut signs = [0usize; 9];
        signs[3] = 5;
        let degrees = [10.0f64; 9];
        // Gemini (Mercury-ruled, odd-footed): count(Ge→Vi)=4 → 3, +1 exalted = 4.
        assert_eq!(duration(2, &signs, &degrees), 4.0);
        // Virgo (Mercury in its own dasha rasi): reset to 12, no exalted +1.
        assert_eq!(duration(5, &signs, &degrees), 12.0);
    }

    #[test]
    fn chara_has_12_consecutive_mahas_from_lagna() {
        let (signs, degrees) = chart();
        let mahas = chara(&signs, &degrees, 0);
        assert_eq!(mahas.len(), 12); // one cycle
        // Lagna (Aries) is the first maha.
        assert_eq!(mahas[0].sign, Rashi::Mesha);
        // The 12 mahas cover all 12 rashis exactly once.
        let mut seen: Vec<usize> = mahas.iter().map(|m| m.sign.index()).collect();
        seen.sort_unstable();
        assert_eq!(seen, (0..12).collect::<Vec<_>>());
        for m in &mahas {
            assert_eq!(m.antars.len(), 12);
        }
    }
}
