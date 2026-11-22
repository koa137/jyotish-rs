//! Jaimini rasi (sign-based) dashas.
//!
//! Unlike the nakshatra dashas (each period ruled by a graha), a rasi dasha's
//! periods are ruled by **rashis**. This module implements **Narayana Dasha**
//! (Padakrama), ported from PVR Rao's PyJHora so results match JHora.
//!
//! The output is ephemeris-free (period lengths in years); the caller maps years
//! onto a calendar using a year length and the birth instant.

use crate::jaimini_strength::{start_or, CoLordRules, Placements};
use crate::rashi::Rashi;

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

/// **Narayana dasa** as Jagannatha Hora computes it (rasi chart, default
/// options): seeded from the stronger of the lagna and its 7th. Mahadashas
/// step from the seed by its nature — movable signs consecutively, fixed
/// every 6th, dual by trines (1, 5, 9, 10, 2, 6, …) — forward or backward by
/// the seed's group; Saturn in the seed makes it consecutive and forward,
/// Ketu there reverses it. Each runs the count from the sign to its lord (JHora's
/// general co-lord rules), ±1 for an exalted or debilitated lord, then a
/// second cycle of the remainders. A mahadasha's antardasas run from the sign
/// of the lord of the stronger of the dasha sign and its 7th, forward from an
/// odd sign and backward from an even one (with the same Saturn/Ketu
/// overrides on that stronger sign).
pub fn narayana(signs: &[usize; 9], degrees: &[f64; 9], lagna_sign: usize) -> Vec<RasiMaha> {
    const ORDER: [[usize; 12]; 3] = [
        [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        [0, 5, 10, 3, 8, 1, 6, 11, 4, 9, 2, 7],
        [0, 4, 8, 9, 1, 5, 6, 10, 2, 3, 7, 11],
    ];
    let p = placements(signs, degrees);
    let seed = p.stronger_of_axis(lagna_sign);
    let mut forward = chara_forward(seed);
    let mut order = &ORDER[seed % 3];
    match p.direction_override(seed) {
        Some(true) => {
            forward = true;
            order = &ORDER[0];
        }
        Some(false) => forward = !forward,
        None => {}
    }
    let at = |base: usize, k: usize, fwd: bool| {
        if fwd {
            (base + k) % 12
        } else {
            (base + 12 - k % 12) % 12
        }
    };
    let first: Vec<(usize, i32)> = order
        .iter()
        .map(|&k| {
            let sign = at(seed, k, forward);
            let lord = p.lord(sign, CoLordRules::General);
            let s = signs[lord];
            let mut n = chara_count(sign, s);
            if s == EXALTATION_SIGN[lord] && n < 12 {
                n += 1;
            }
            if s == DEBILITATION_SIGN[lord] && n > 0 {
                n -= 1;
            }
            (sign, n)
        })
        .collect();
    let antars = |sign: usize, years: f64| -> Vec<RasiAntar> {
        let strong = p.stronger_of_axis(sign);
        let start = signs[p.lord(strong, CoLordRules::General)];
        let fwd = match p.direction_override(strong) {
            Some(true) => true,
            Some(false) => start % 2 != 0,
            None => start % 2 == 0,
        };
        (0..12)
            .map(|j| RasiAntar {
                sign: Rashi::ALL[at(start, j, fwd)],
                years: years / 12.0,
            })
            .collect()
    };
    first
        .iter()
        .map(|&(s, n)| (s, n as f64))
        .chain(first.iter().map(|&(s, n)| (s, (12 - n) as f64)))
        .filter(|&(_, y)| y > 0.0)
        .map(|(s, years)| RasiMaha {
            sign: Rashi::ALL[s],
            years,
            antars: antars(s, years),
        })
        .collect()
}

/// Mahadasha direction for Chara dasa (JHora): forward from Aries, Leo, Virgo,
/// Libra, Aquarius and Pisces; backward from the other six.
pub(crate) fn chara_forward(sign: usize) -> bool {
    ((sign + 8) / 3) % 2 == 0
}

/// Years of a Chara dasha: signs from the dasha sign to its lord's sign —
/// forward from odd-footed signs, backward from even-footed — with 0 as 12.
pub(crate) fn chara_count(sign: usize, lord_sign: usize) -> i32 {
    let raw = if (sign / 3) % 2 == 0 {
        (lord_sign + 12 - sign) % 12
    } else {
        (sign + 12 - lord_sign) % 12
    };
    if raw == 0 {
        12
    } else {
        raw as i32
    }
}

fn placements(signs: &[usize; 9], degrees: &[f64; 9]) -> Placements {
    Placements::new(*signs, *degrees)
}

/// **Chara dasa of K. N. Rao**, as JHora computes it: from the lagna, twelve
/// signs in the Chara direction; each runs the count from the sign to its lord
/// (no exaltation adjustment; Scorpio and Aquarius by K. N. Rao's co-lord
/// rules). A mahadasha's antardasas start from the next sign in the dasha
/// sign's own direction and end with the dasha sign, a twelfth each.
pub fn chara(signs: &[usize; 9], degrees: &[f64; 9], lagna_sign: usize) -> Vec<RasiMaha> {
    let lagna_sign = start_or(lagna_sign);
    let p = placements(signs, degrees);
    let step = |s: usize| if chara_forward(s) { 1 } else { 11 };
    let mut sign = lagna_sign;
    (0..12)
        .map(|_| {
            let lord = p.lord(sign, CoLordRules::KnRao);
            let years = chara_count(sign, signs[lord]) as f64;
            let st = step(sign);
            let antars = (1..=12)
                .map(|j| RasiAntar {
                    sign: Rashi::ALL[(sign + st * j) % 12],
                    years: years / 12.0,
                })
                .collect();
            let m = RasiMaha {
                sign: Rashi::ALL[sign],
                years,
                antars,
            };
            sign = (sign + step(lagna_sign)) % 12;
            m
        })
        .collect()
}

/// **Chara dasa** as Parasara taught it — JHora's main "Chara dasa": from the
/// lagna, twelve signs in the Chara direction, then the same twelve again for
/// the rest of each sign's 12 years. Years count from the sign to its lord
/// (Parasara's co-lord rules); with JHora's `exaltation_exception` option
/// (off by default), +1 if the lord is exalted, −1 if debilitated.
/// Antardasas start from the stronger of the dasha sign and its 7th and step
/// by the dasha sign's nature — movable signs consecutively, fixed every 6th,
/// dual every 4th — forward for odd signs, backward for even.
pub fn chara_parasara(
    signs: &[usize; 9],
    degrees: &[f64; 9],
    lagna_sign: usize,
    exaltation_exception: bool,
) -> Vec<RasiMaha> {
    const ORDER: [[usize; 12]; 3] = [
        [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        [0, 5, 10, 3, 8, 1, 6, 11, 4, 9, 2, 7],
        [0, 3, 6, 9, 1, 4, 7, 10, 2, 5, 8, 11],
    ];
    let lagna_sign = start_or(lagna_sign);
    let p = placements(signs, degrees);
    let step = if chara_forward(lagna_sign) { 1 } else { 11 };
    let first: Vec<(usize, i32)> = (0..12)
        .map(|i| {
            let sign = (lagna_sign + step * i) % 12;
            let lord = p.lord(sign, CoLordRules::Parasara);
            let s = signs[lord];
            let mut n = chara_count(sign, s);
            if exaltation_exception && s == EXALTATION_SIGN[lord] && n < 12 {
                n += 1;
            }
            if exaltation_exception && s == DEBILITATION_SIGN[lord] && n > 0 {
                n -= 1;
            }
            (sign, n)
        })
        .collect();
    let antars = |sign: usize, years: f64| -> Vec<RasiAntar> {
        let seed = p.stronger_of_axis(sign);
        let order = &ORDER[sign % 3];
        (0..12)
            .map(|j| {
                let k = order[j];
                let a = if sign % 2 == 0 {
                    (seed + k) % 12
                } else {
                    (seed + 12 - k) % 12
                };
                RasiAntar {
                    sign: Rashi::ALL[a],
                    years: years / 12.0,
                }
            })
            .collect()
    };
    first
        .iter()
        .map(|&(s, n)| (s, n as f64))
        .chain(first.iter().map(|&(s, n)| (s, (12 - n) as f64)))
        .filter(|&(_, y)| y > 0.0)
        .map(|(s, years)| RasiMaha {
            sign: Rashi::ALL[s],
            years,
            antars: antars(s, years),
        })
        .collect()
}

/// Exaltation / debilitation signs of Sun..Ketu (JHora: Rahu exalted in Gemini).
pub(crate) const EXALTATION_SIGN: [usize; 9] = [0, 1, 9, 5, 3, 11, 6, 2, 8];
pub(crate) const DEBILITATION_SIGN: [usize; 9] = [6, 7, 3, 11, 9, 5, 0, 8, 2];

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
    fn narayana_two_cycles_sum_to_twelve_per_sign() {
        let (signs, degrees) = chart();
        let mahas = narayana(&signs, &degrees, 0);
        assert!(mahas.len() > 12 && mahas.len() <= 24);
        // Each sign's two periods (zero-length remainders dropped) total 12 years.
        for s in 0..12 {
            let total: f64 = mahas
                .iter()
                .filter(|m| m.sign.index() == s)
                .map(|m| m.years)
                .sum();
            assert!((total - 12.0).abs() < 1e-9, "sign {s}: {total}");
        }
        for m in &mahas {
            assert_eq!(m.antars.len(), 12);
            let sum: f64 = m.antars.iter().map(|a| a.years).sum();
            assert!((sum - m.years).abs() < 1e-9);
            assert!(m.years > 0.0 && m.years <= 12.0);
        }
    }

    #[test]
    fn narayana_counts_with_exaltation_adjustment() {
        // Mercury (3) exalted in Virgo (5); Gemini (odd-footed) counts Ge→Vi = 3,
        // +1 exalted = 4. Virgo itself: lord at home → 12 (no +1 past 12).
        let mut signs = [0usize; 9];
        signs[3] = 5;
        let degrees = [10.0f64; 9];
        let m = narayana(&signs, &degrees, 0);
        let first = |s: usize| m.iter().find(|x| x.sign.index() == s).unwrap().years;
        assert_eq!(first(2), 4.0);
        assert_eq!(first(5), 12.0);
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

/// Kalachakra dasa as Jagannatha Hora computes it by default ("Raghavacharya",
/// JHora's method 5 with the Rohini-4th-pada-in-Leo option): the seed's pada
/// (one of 108) runs as the first mahadasha, the following padas after it;
/// each pada's sign is its Kalachakra navamsa and runs that sign's years. A
/// mahadasha's antardasas are the nine signs of its pada's cycle, each its
/// share of the sign years. Tables read from JHora.
pub mod kalachakra {
    use crate::rashi::Rashi;

    /// Years of each sign's dasa, Aries..Pisces.
    pub const YEARS: [f64; 12] = [
        7.0, 16.0, 9.0, 21.0, 5.0, 9.0, 16.0, 7.0, 10.0, 4.0, 4.0, 10.0,
    ];

    /// The Kalachakra sign sequence: the first 108 entries are the navamsa sign
    /// of each pada (Ashwini 1 .. Revati 4); the 216 entries hold every pada's
    /// nine-sign cycle (see [`CYCLE_START`]).
    const SEQ: [usize; 216] = [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 7, 6, 5, 3, 4, 2, 1, 0, 11, 10, 9, 8, 0, 1, 2, 3, 4,
        5, 6, 7, 8, 9, 10, 11, 7, 6, 5, 3, 4, 2, 1, 0, 11, 10, 9, 8, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9,
        10, 11, 7, 6, 5, 3, 4, 2, 1, 0, 11, 10, 9, 8, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 7, 6,
        5, 3, 4, 2, 1, 0, 11, 10, 9, 8, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 8, 9, 10, 11, 0, 1,
        2, 4, 3, 5, 6, 7, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0, 8, 9, 10, 11, 0, 1, 2, 4, 3, 5, 6,
        7, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0, 8, 9, 10, 11, 0, 1, 2, 4, 3, 5, 6, 7, 11, 10, 9,
        8, 7, 6, 5, 4, 3, 2, 1, 0, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0, 8, 9, 10, 11, 0, 1, 2, 4,
        3, 5, 6, 7, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0,
    ];

    /// Where each pada's nine-sign cycle starts in [`SEQ`], repeating every 24
    /// padas (six nakshatras).
    const CYCLE_START: [usize; 24] = [
        0, 9, 18, 27, 36, 45, 54, 63, 72, 81, 90, 99, 108, 117, 126, 135, 144, 153, 162, 171, 180,
        189, 198, 207,
    ];

    /// One mahadasha: the pada's sign, its full length in years, and its nine
    /// antardasas (sign, years).
    #[derive(Debug, Clone, PartialEq)]
    pub struct Maha {
        pub sign: Rashi,
        pub years: f64,
        pub antars: Vec<(Rashi, f64)>,
    }

    /// The mahadashas from the pada holding `seed_longitude` (nakshatra frame)
    /// until at least `span_years` have run, and the fraction of the first one
    /// already elapsed at birth.
    pub fn dasha(seed_longitude: f64, span_years: f64) -> (f64, Vec<Maha>) {
        let pada_span = 360.0 / 108.0;
        let lon = seed_longitude.rem_euclid(360.0);
        let pada = ((lon / pada_span) as usize).min(107);
        let elapsed = (lon - pada as f64 * pada_span) / pada_span;
        let mut out = Vec::new();
        let mut run = 0.0;
        let mut k = 0;
        while run < span_years + YEARS[SEQ[(pada + k) % 108]] * elapsed || out.is_empty() {
            let pos = (pada + k) % 108;
            let sign = SEQ[pos];
            let years = YEARS[sign];
            let start = CYCLE_START[pos % 24];
            let cycle: Vec<usize> = (0..9).map(|j| SEQ[start + j]).collect();
            let total: f64 = cycle.iter().map(|&s| YEARS[s]).sum();
            out.push(Maha {
                sign: Rashi::ALL[sign],
                years,
                antars: cycle
                    .iter()
                    .map(|&s| (Rashi::ALL[s], years * YEARS[s] / total))
                    .collect(),
            });
            run += years;
            k += 1;
        }
        (elapsed, out)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn ashwini_first_pada() {
            // The very start of Ashwini: no elapsed time, Aries runs first and
            // its antardasas are the Ashwini-1 cycle Aries..Sagittarius.
            let (elapsed, d) = dasha(0.0, 100.0);
            assert!(elapsed.abs() < 1e-12);
            assert_eq!(d[0].sign, Rashi::Mesha);
            assert_eq!(d[0].years, 7.0);
            assert_eq!(d[0].antars.len(), 9);
            assert_eq!(d[0].antars[0].0, Rashi::Mesha);
            assert_eq!(d[0].antars[8].0, Rashi::Dhanu);
            let sum: f64 = d[0].antars.iter().map(|a| a.1).sum();
            assert!((sum - 7.0).abs() < 1e-9);
            // Then Ashwini 2 (Taurus), 3 (Gemini), 4 (Cancer)…
            assert_eq!(d[1].sign, Rashi::Vrishabha);
            assert_eq!(d[3].sign, Rashi::Karka);
            assert!(d.iter().map(|m| m.years).sum::<f64>() >= 100.0);
        }

        #[test]
        fn mid_pada_balance() {
            // Halfway through Rohini 1 (pada 12, Scorpio in the Kalachakra navamsa).
            let (elapsed, d) = dasha(40.0 + 360.0 / 216.0, 100.0);
            assert!((elapsed - 0.5).abs() < 1e-9);
            assert_eq!(d[0].sign, Rashi::Vrishchika);
        }
    }
}
