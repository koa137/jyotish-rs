//! The rest of Jagannatha Hora's Jaimini rasi dashas — the ayur dashas
//! (Shoola, Niryana Shoola, Navamsa, Varnada, Brahma, Sthira, Mandooka) and
//! the phalita ones (Drig, Sudasa, Kendradi, Paryaya, Trikona, Yogardha,
//! Iranganti's Chara) — each read from JHora's own code with its default
//! options. Lagnamsaka and Padanathamsa dashas are [`crate::narayana`] seeded
//! elsewhere, so they need nothing here.
//!
//! As in [`crate::rasi_dasha`], every function takes each graha's sign and
//! degree in sign (Sun..Ketu) and returns mahadashas in years.

use crate::jaimini_strength::{joins_or_aspects, start_or, CoLordRules, Placements};
use crate::rashi::Rashi;
use crate::rasi_dasha::{chara_count, RasiAntar, RasiMaha, DEBILITATION_SIGN, EXALTATION_SIGN};

/// Fixed sign lords (Scorpio Mars, Aquarius Saturn), Sun = 0.
const LORD: [usize; 12] = [2, 5, 3, 1, 0, 3, 5, 2, 4, 6, 6, 4];
/// Kendras, then panaparas, then apoklimas.
const KENDRADI: [usize; 12] = [0, 3, 6, 9, 1, 4, 7, 10, 2, 5, 8, 11];
/// Antardasa orders by the dasha sign's nature: movable consecutive, fixed
/// every 6th, dual by kendras from the trines (Drig and Trikona dashas).
const BY_NATURE: [[usize; 12]; 3] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
    [0, 5, 10, 3, 8, 1, 6, 11, 4, 9, 2, 7],
    [0, 3, 6, 9, 4, 7, 10, 1, 8, 11, 2, 5],
];
/// Trines, then the trines from the 2nd, 3rd and 4th.
const TRINES: [usize; 12] = [0, 4, 8, 1, 5, 9, 2, 6, 10, 3, 7, 11];

fn step(base: usize, k: usize, dir: i32) -> usize {
    (base as i32 + dir * k as i32).rem_euclid(12) as usize
}

/// An odd sign (Aries, Gemini, …) — an even 0-based index.
fn odd(sign: usize) -> bool {
    sign % 2 == 0
}

/// Direction from a sign: `forward` unless JHora's override applies on
/// `override_sign` (Saturn there forces forward, Ketu reverses).
fn directed(p: &Placements, forward: bool, override_sign: usize) -> i32 {
    match p.direction_override(override_sign) {
        Some(true) => 1,
        Some(false) => {
            if forward {
                -1
            } else {
                1
            }
        }
        None => {
            if forward {
                1
            } else {
                -1
            }
        }
    }
}

/// Movable 7, fixed 8, dual 9 years (the Sthira dasa lengths).
fn sthira_years(sign: usize) -> f64 {
    (7 + sign % 3) as f64
}

/// The Narayana-style count from a sign to its lord, ±1 for exaltation.
fn narayana_years(p: &Placements, sign: usize) -> i32 {
    let lord = p.lord(sign, CoLordRules::General);
    let s = p.signs[lord];
    let mut n = chara_count(sign, s);
    if s == EXALTATION_SIGN[lord] && n < 12 {
        n += 1;
    }
    if s == DEBILITATION_SIGN[lord] && n > 0 {
        n -= 1;
    }
    n
}

fn strongest(p: &Placements, signs: &[usize]) -> usize {
    signs[1..]
        .iter()
        .fold(signs[0] % 12, |a, &b| p.stronger(a, b % 12))
}

fn twelve(start: usize, dir: i32) -> Vec<usize> {
    (0..12).map(|j| step(start, j, dir)).collect()
}

fn antars_of(signs: Vec<usize>, years: f64) -> Vec<RasiAntar> {
    signs
        .into_iter()
        .map(|s| RasiAntar {
            sign: Rashi::ALL[s],
            years: years / 12.0,
        })
        .collect()
}

/// The common antardasas: from the sign of the lord of the stronger of the
/// dasha sign and its 7th, forward from an odd sign and backward from an even
/// one (with the override on that stronger sign).
fn lord_antars(p: &Placements, md: usize, years: f64) -> Vec<RasiAntar> {
    let strong = p.stronger_of_axis(md);
    let start = p.signs[p.lord(strong, CoLordRules::General)];
    antars_of(twelve(start, directed(p, odd(start), strong)), years)
}

/// Mahadashas from `(sign, years)`; with `residual`, a second cycle runs each
/// sign's remaining `12 − years`. Zero-length periods are dropped.
fn build(
    first: Vec<(usize, f64)>,
    residual: bool,
    antars: impl Fn(usize, f64) -> Vec<RasiAntar>,
) -> Vec<RasiMaha> {
    let second: Vec<(usize, f64)> = if residual {
        first.iter().map(|&(s, y)| (s, 12.0 - y)).collect()
    } else {
        Vec::new()
    };
    first
        .into_iter()
        .chain(second)
        .filter(|&(_, y)| y > 0.0)
        .map(|(s, years)| RasiMaha {
            sign: Rashi::ALL[s],
            years,
            antars: antars(s, years),
        })
        .collect()
}

fn placements(signs: &[usize; 9], degrees: &[f64; 9]) -> Placements {
    Placements::new(*signs, *degrees)
}

/// **Shoola dasa**: from the stronger of the lagna and its 7th, twelve signs
/// forward, nine years each; antardasas forward from the stronger of the dasha
/// sign and its 7th.
pub fn shoola(signs: &[usize; 9], degrees: &[f64; 9], lagna: usize) -> Vec<RasiMaha> {
    let p = placements(signs, degrees);
    let seed = p.stronger_of_axis(lagna);
    let first = (0..12).map(|i| ((seed + i) % 12, 9.0)).collect();
    build(first, false, |s, y| {
        antars_of(twelve(p.stronger_of_axis(s), 1), y)
    })
}

/// **Niryana Shoola dasa**: from the stronger of the 2nd and 8th, forward from
/// an odd sign and backward from an even one; 7/8/9 years by sign nature.
pub fn niryana_shoola(signs: &[usize; 9], degrees: &[f64; 9], lagna: usize) -> Vec<RasiMaha> {
    let p = placements(signs, degrees);
    let seed = start_or(p.stronger_of_axis((lagna + 1) % 12));
    let dir = directed(&p, odd(seed), seed);
    let first = (0..12)
        .map(|i| step(seed, i, dir))
        .map(|s| (s, sthira_years(s)))
        .collect();
    build(first, false, |s, y| lord_antars(&p, s, y))
}

/// JHora's Navamsa dasa start for an even sign: Ta→Li, Cn→Aq, Vi→Ge, Sc→Ar,
/// Cp→Le, Pi→Sg (odd signs start from themselves).
const NAVAMSA_EVEN_START: [usize; 12] = [7, 6, 5, 10, 9, 2, 1, 0, 11, 4, 3, 8];

/// **Navamsa dasa**: nine years a sign, twelve signs forward from the stronger
/// of the lagna and its 7th (an even sign moved per JHora's table); each
/// mahadasha's antardasas start the same way from the dasha sign.
pub fn navamsa(signs: &[usize; 9], degrees: &[f64; 9], lagna: usize) -> Vec<RasiMaha> {
    let p = placements(signs, degrees);
    let start = |s: usize| {
        let x = p.stronger_of_axis(s);
        if odd(x) {
            x
        } else {
            NAVAMSA_EVEN_START[x]
        }
    };
    let seed = start_or(start(lagna));
    let first = (0..12).map(|i| ((seed + i) % 12, 9.0)).collect();
    build(first, false, |s, y| antars_of(twelve(start(s), 1), y))
}

/// **Varnada dasa**: from the stronger of the lagna and the Hora Lagna, forward
/// from an odd sign, backward from an even; each runs the signs from the
/// Varnada Lagna to it, then a second cycle of the remainder. Antardasas from
/// the dasha sign, forward for odd signs and backward for even.
pub fn varnada(
    signs: &[usize; 9],
    degrees: &[f64; 9],
    lagna: usize,
    hora_lagna: usize,
    varnada_lagna: usize,
) -> Vec<RasiMaha> {
    let p = placements(signs, degrees);
    let seed = p.stronger(lagna, hora_lagna);
    let dir = if odd(seed) { 1 } else { -1 };
    let first = (0..12)
        .map(|i| step(seed, i, dir))
        .map(|s| (s, ((s + 12 - varnada_lagna) % 12) as f64))
        .collect();
    build(first, true, |s, y| {
        antars_of(twelve(s, if odd(s) { 1 } else { -1 }), y)
    })
}

/// **Brahma**, the graha JHora's ayur dashas start from: among the lords of
/// the 6th, 8th and 12th from the stronger of the lagna and its 7th, those in
/// odd signs in the 7th–12th from it (then from the weaker one; then any in odd
/// signs; then all three), the strongest. JHora then never lets Saturn or the
/// nodes be Brahma: Saturn becomes Mars, Rahu Mercury, Ketu Jupiter.
pub fn brahma_graha(signs: &[usize; 9], degrees: &[f64; 9], lagna: usize) -> usize {
    let p = placements(signs, degrees);
    let seventh = (lagna + 6) % 12;
    let strong = p.stronger(lagna, seventh);
    let weak = if strong == lagna { seventh } else { lagna };
    let lords = |base: usize| [5, 7, 11].map(|h| p.lord((base + h) % 12, CoLordRules::Brahma));
    let in_odd = |g: usize| odd(p.signs[g]);
    let unseen = |g: usize, base: usize| (p.signs[g] + 12 - base) % 12 > 5;
    let pick = |base: usize, need_unseen: bool| -> Vec<usize> {
        lords(base)
            .into_iter()
            .filter(|&g| in_odd(g) && (!need_unseen || unseen(g, base)))
            .collect()
    };
    let mut candidates = pick(strong, true);
    for (base, need_unseen) in [(weak, true), (strong, false), (weak, false)] {
        if candidates.is_empty() {
            candidates = pick(base, need_unseen);
        }
    }
    if candidates.is_empty() {
        candidates = lords(strong).to_vec();
    }
    let b = candidates[1..]
        .iter()
        .fold(candidates[0], |a, &g| p.stronger_planet(a, g));
    match b {
        6 => 2,
        7 => 3,
        8 => 4,
        g => g,
    }
}

/// **Brahma dasa**: from Brahma's sign (its 7th if that is even), twelve signs
/// forward. A sign's years count to the lord of its 6th (odd sign, forward) or
/// 8th (even sign, backward), ±1 for exaltation, with no 0→12 rule; a second
/// cycle runs the remainders. Antardasas forward from the dasha lord's sign.
pub fn brahma(signs: &[usize; 9], degrees: &[f64; 9], lagna: usize) -> Vec<RasiMaha> {
    let p = placements(signs, degrees);
    let mut seed = signs[brahma_graha(signs, degrees, lagna)];
    if !odd(seed) {
        seed = (seed + 6) % 12;
    }
    seed = start_or(seed);
    let years = |s: usize| {
        let g = p.lord((s + if odd(s) { 5 } else { 7 }) % 12, CoLordRules::Brahma);
        let gs = signs[g];
        let mut n = if odd(s) {
            (gs + 12 - s) % 12
        } else {
            (s + 12 - gs) % 12
        } as i32;
        if gs == EXALTATION_SIGN[g] && n < 12 {
            n += 1;
        }
        if gs == DEBILITATION_SIGN[g] && n > 0 {
            n -= 1;
        }
        n as f64
    };
    let first = (0..12)
        .map(|i| (seed + i) % 12)
        .map(|s| (s, years(s)))
        .collect();
    build(first, true, |s, y| {
        antars_of(twelve(signs[p.lord(s, CoLordRules::General)], 1), y)
    })
}

/// **Sthira dasa**: from Brahma's sign, forward from an odd sign and backward
/// from an even; 7/8/9 years by sign nature.
pub fn sthira(signs: &[usize; 9], degrees: &[f64; 9], lagna: usize) -> Vec<RasiMaha> {
    let p = placements(signs, degrees);
    let seed = signs[brahma_graha(signs, degrees, lagna)];
    let dir = directed(&p, odd(seed), seed);
    let first = (0..12)
        .map(|i| step(seed, i, dir))
        .map(|s| (s, sthira_years(s)))
        .collect();
    build(first, false, |s, y| lord_antars(&p, s, y))
}

/// **Mandooka dasa of the Rudramsa (D-11)**, on the D-11 placements: from the
/// 11th from the D-11 lagna, frog-jumping every other sign (the six odd steps,
/// then the six even ones), forward from an odd sign and backward from an
/// even; 7/8/9 years by sign nature.
pub fn mandooka_d11(d11_signs: &[usize; 9], degrees: &[f64; 9], d11_lagna: usize) -> Vec<RasiMaha> {
    let p = placements(d11_signs, degrees);
    let seed = (d11_lagna + 10) % 12;
    let dir = directed(&p, odd(seed), seed);
    let first = (0..12)
        .map(|i| step(seed, if i < 6 { 2 * i } else { 2 * (i - 6) + 1 }, dir))
        .map(|s| (s, sthira_years(s)))
        .collect();
    build(first, false, |s, y| lord_antars(&p, s, y))
}

/// **Mandooka dasa of K. N. Rao**: from the lagna (its 7th if even), the
/// kendras, panaparas and apoklimas, forward for an odd start and backward for
/// an even. Years count from the sign to its lord (1 → 12, 7 → 10);
/// antardasas run the same order from the dasha sign.
pub fn mandooka_kn_rao(signs: &[usize; 9], lagna: usize) -> Vec<RasiMaha> {
    let seed = if odd(lagna) { lagna } else { (lagna + 6) % 12 };
    let dir = if odd(seed) { 1 } else { -1 };
    let years = |s: usize| {
        let ls = signs[LORD[s]];
        let c = if odd(s) {
            (ls + 12 - s) % 12
        } else {
            (s + 12 - ls) % 12
        } + 1;
        match c {
            1 => 12.0,
            7 => 10.0,
            c => c as f64,
        }
    };
    let first = KENDRADI
        .iter()
        .map(|&k| step(seed, k, dir))
        .map(|s| (s, years(s)))
        .collect();
    build(first, false, |s, y| {
        antars_of(KENDRADI.iter().map(|&k| step(s, k, dir)).collect(), y)
    })
}

/// **Drigdasa** (JHora's defaults): the 9th, 10th and 11th from the lagna, each
/// followed by the signs it aspects (counted backward from a movable sign,
/// forward from a fixed one, by oddity from a dual one); 7/8/9 years by sign
/// nature. Antardasas from the stronger of the dasha sign and its 7th, by the
/// dasha sign's nature and oddity.
pub fn drig(signs: &[usize; 9], degrees: &[f64; 9], lagna: usize) -> Vec<RasiMaha> {
    let p = placements(signs, degrees);
    let group = |x: usize| -> Vec<usize> {
        let dir = match x % 3 {
            0 => -1,
            1 => 1,
            _ => {
                if odd(x) {
                    1
                } else {
                    -1
                }
            }
        };
        std::iter::once(x)
            .chain(
                (1..12)
                    .map(|k| step(x, k, dir))
                    .filter(|&y| joins_or_aspects(y, x)),
            )
            .collect()
    };
    let first = [8, 9, 10]
        .iter()
        .flat_map(|h| group((lagna + h) % 12))
        .map(|s| (s, sthira_years(s)))
        .collect();
    build(first, false, |s, y| nature_antars(&p, s, y))
}

/// Antardasas from the stronger of the dasha sign and its 7th, in the dasha
/// sign's [`BY_NATURE`] order, forward for an odd dasha sign.
fn nature_antars(p: &Placements, md: usize, years: f64) -> Vec<RasiAntar> {
    let start = p.stronger_of_axis(md);
    let dir = if odd(md) { 1 } else { -1 };
    antars_of(
        BY_NATURE[md % 3]
            .iter()
            .map(|&k| step(start, k, dir))
            .collect(),
        years,
    )
}

/// **Sudasa**: from the strongest kendra from Sree Lagna, its kendras, then
/// the kendras of the strongest sign after each group, in Sree Lagna's
/// direction. Years are Narayana's; the first runs only the part of Sree
/// Lagna's sign still ahead of it. Antardasas forward (or backward) from the
/// stronger of the dasha sign and its 7th.
pub fn sudasa(signs: &[usize; 9], degrees: &[f64; 9], sree_lagna: f64) -> Vec<RasiMaha> {
    let p = placements(signs, degrees);
    let lon = sree_lagna.rem_euclid(360.0);
    let sl = (lon / 30.0) as usize % 12;
    let dir = directed(&p, odd(sl), sl);
    let kendras = |s: usize| [s, s + 3, s + 6, s + 9];
    let seed = strongest(&p, &kendras(sl));
    let g1 = strongest(&p, &kendras(seed + 1));
    let g2 = strongest(&p, &kendras(g1 + 1));
    let remaining = 1.0 - (lon % 30.0) / 30.0;
    let first = (0..12)
        .map(|i| {
            let s = step([seed, g1, g2][i / 4], [0, 3, 6, 9][i % 4], dir);
            let n = narayana_years(&p, s) as f64;
            (s, if i == 0 { n * remaining } else { n })
        })
        .collect();
    build(first, true, |s, y| {
        let start = p.stronger_of_axis(s);
        antars_of(twelve(start, directed(&p, odd(start), start)), y)
    })
}

/// **Lagna Kendradi rasi dasa**: from the stronger of the lagna and its 7th,
/// its kendras, panaparas and apoklimas (forward from an odd sign); Narayana
/// years and a second cycle.
pub fn lagna_kendradi(signs: &[usize; 9], degrees: &[f64; 9], lagna: usize) -> Vec<RasiMaha> {
    let p = placements(signs, degrees);
    let seed = start_or(p.stronger_of_axis(lagna));
    let dir = directed(&p, odd(seed), seed);
    let first = KENDRADI
        .iter()
        .map(|&k| step(seed, k, dir))
        .map(|s| (s, narayana_years(&p, s) as f64))
        .collect();
    build(first, true, |s, y| lord_antars(&p, s, y))
}

/// **Atma Karaka Kendradi rasi dasa**: from the stronger of the AK's sign and
/// its 7th, the kendras, panaparas and apoklimas, each group of four ordered
/// strongest first; Narayana years and a second cycle.
pub fn ak_kendradi(signs: &[usize; 9], degrees: &[f64; 9], atmakaraka: usize) -> Vec<RasiMaha> {
    let p = placements(signs, degrees);
    let seed = start_or(p.stronger_of_axis(signs[atmakaraka]));
    let mut order: Vec<usize> = (0..12).map(|i| (seed + (i % 4) * 3 + i / 4) % 12).collect();
    for group in order.chunks_mut(4) {
        // JHora's insertion: each sign goes before the first it outranks.
        let mut sorted = vec![group[0]];
        for &x in &group[1..] {
            let at = sorted
                .iter()
                .position(|&y| p.stronger_exaltation_first(y, x) == x)
                .unwrap_or(sorted.len());
            sorted.insert(at, x);
        }
        group.copy_from_slice(&sorted);
    }
    let first = order
        .into_iter()
        .map(|s| (s, narayana_years(&p, s) as f64))
        .collect();
    build(first, true, |s, y| lord_antars(&p, s, y))
}

/// **Paryaya dasa** of a divisional chart, on that chart's placements: from the
/// house numbered like the chart (the 6th in D-6). A movable start takes the
/// strongest of its kendras and runs kendras/panaparas/apoklimas, a fixed one
/// the stronger of it and its 7th in 1/7 pairs, a dual one the strongest trine
/// by trines; forward from odd-footed signs. Narayana years, second cycle.
pub fn paryaya(
    vsigns: &[usize; 9],
    degrees: &[f64; 9],
    vlagna: usize,
    division: u16,
) -> Vec<RasiMaha> {
    const PAIRS: [usize; 12] = [0, 6, 1, 7, 2, 8, 3, 9, 4, 10, 5, 11];
    let p = placements(vsigns, degrees);
    let s = (vlagna + (division as usize + 11) % 12) % 12;
    let (seed, order) = match s % 3 {
        0 => (strongest(&p, &[s, s + 3, s + 6, s + 9]), &KENDRADI),
        1 => (p.stronger(s, (s + 6) % 12), &PAIRS),
        _ => (strongest(&p, &[s, s + 4, s + 8]), &TRINES),
    };
    let dir = directed(&p, (seed / 3) % 2 == 0, seed);
    let first = order
        .iter()
        .map(|&k| step(seed, k, dir))
        .map(|s| (s, narayana_years(&p, s) as f64))
        .collect();
    build(first, true, |s, y| lord_antars(&p, s, y))
}

/// **Trikona dasa**: from the strongest of the lagna's trines, twelve signs
/// (forward from an odd sign), Narayana years; antardasas as in Drigdasa.
pub fn trikona(signs: &[usize; 9], degrees: &[f64; 9], lagna: usize) -> Vec<RasiMaha> {
    let p = placements(signs, degrees);
    let seed = strongest(&p, &[lagna, lagna + 4, lagna + 8]);
    let dir = if odd(seed) { 1 } else { -1 };
    let first = (0..12)
        .map(|i| step(seed, i, dir))
        .map(|s| (s, narayana_years(&p, s) as f64))
        .collect();
    build(first, false, |s, y| nature_antars(&p, s, y))
}

/// **Yogardha dasa**: from the stronger of the lagna and its 7th, consecutively;
/// each sign runs the mean of its Chara (Narayana) and Sthira years, then a
/// second cycle of the remainder.
pub fn yogardha(signs: &[usize; 9], degrees: &[f64; 9], lagna: usize) -> Vec<RasiMaha> {
    let p = placements(signs, degrees);
    let seed = start_or(p.stronger_of_axis(lagna));
    let dir = directed(&p, odd(seed), seed);
    let first = (0..12)
        .map(|i| step(seed, i, dir))
        .map(|s| (s, (narayana_years(&p, s) as f64 + sthira_years(s)) * 0.5))
        .collect();
    build(first, true, |s, y| lord_antars(&p, s, y))
}

/// **Chara dasa of Iranganti Rangacharya**: in the lagna's nature order
/// (movable consecutive, fixed every 6th, dual by trines), forward from an odd
/// lagna, backward from an even one; second cycle of the remainders.
/// Antardasas from the dasha sign in its own nature's order and direction.
///
/// JHora varies it by the native's sex. For a man it starts from the lagna and
/// counts from the lord to the sign (zodiacally when the lord is in an odd
/// sign), a lord at home giving 12. For a woman it starts from the 4th from an
/// odd lagna (the 10th from an even one) and counts from the sign to its lord
/// (zodiacally from an even sign), at home 12 and a count of 6 giving 10.
pub fn chara_iranganti(signs: &[usize; 9], lagna: usize, female: bool) -> Vec<RasiMaha> {
    const ORDERS: [[usize; 12]; 3] = [
        [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        [0, 5, 10, 3, 8, 1, 6, 11, 4, 9, 2, 7],
        TRINES,
    ];
    let dir = |s: usize| if odd(s) { 1 } else { -1 };
    let years = |s: usize| {
        let ls = signs[LORD[s]];
        if ls == s {
            return 12.0;
        }
        if female {
            let n = if odd(s) { s + 12 - ls } else { ls + 12 - s } % 12;
            return if n == 6 { 10.0 } else { n as f64 };
        }
        ((if odd(ls) { s + 12 - ls } else { ls + 12 - s }) % 12 + 1) as f64
    };
    let seed = if female {
        (lagna + if odd(lagna) { 3 } else { 9 }) % 12
    } else {
        lagna
    };
    let first = ORDERS[lagna % 3]
        .iter()
        .map(|&k| step(seed, k, dir(lagna)))
        .map(|s| (s, years(s)))
        .collect();
    build(first, true, |s, y| {
        antars_of(
            ORDERS[s % 3].iter().map(|&k| step(s, k, dir(s))).collect(),
            y,
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every graha at 10° of a distinct sign (Sun Aries … Ketu Sagittarius).
    fn chart() -> ([usize; 9], [f64; 9]) {
        ([0, 1, 2, 3, 4, 5, 6, 7, 8], [10.0; 9])
    }

    fn check(mahas: &[RasiMaha], count: usize) {
        assert_eq!(mahas.len(), count);
        for m in mahas {
            assert!(m.years > 0.0 && m.years <= 12.0, "{:?} {}", m.sign, m.years);
            assert_eq!(m.antars.len(), 12);
            let sum: f64 = m.antars.iter().map(|a| a.years).sum();
            assert!((sum - m.years).abs() < 1e-9);
        }
    }

    /// With a second cycle, each sign's two periods total 12 years.
    fn twelve_per_sign(mahas: &[RasiMaha]) {
        for s in 0..12 {
            let total: f64 = mahas
                .iter()
                .filter(|m| m.sign.index() == s)
                .map(|m| m.years)
                .sum();
            assert!((total - 12.0).abs() < 1e-9, "sign {s}: {total}");
        }
    }

    #[test]
    fn shoola_family() {
        let (s, d) = chart();
        let m = shoola(&s, &d, 0);
        check(&m, 12);
        assert!(m.iter().all(|x| x.years == 9.0));
        // Niryana Shoola's lengths follow sign nature.
        let n = niryana_shoola(&s, &d, 0);
        check(&n, 12);
        assert!(n.iter().all(|x| x.years == sthira_years(x.sign.index())));
        check(&navamsa(&s, &d, 0), 12);
    }

    #[test]
    fn navamsa_even_start_mapping() {
        // Lagna Taurus with Venus there makes Taurus stronger than Scorpio
        // (more planets) — an even sign, so the dasha starts from Libra.
        let mut s = [0usize; 9];
        s[5] = 1;
        let m = navamsa(&s, &[10.0; 9], 1);
        assert_eq!(m[0].sign, Rashi::Tula);
        assert_eq!(m[1].sign, Rashi::Vrishchika);
    }

    #[test]
    fn residual_dashas_fill_twelve_years_a_sign() {
        let (s, d) = chart();
        for m in [
            varnada(&s, &d, 0, 3, 5),
            brahma(&s, &d, 0),
            lagna_kendradi(&s, &d, 0),
            ak_kendradi(&s, &d, 6),
            paryaya(&s, &d, 0, 6),
            yogardha(&s, &d, 0),
            chara_iranganti(&s, 0, false),
            chara_iranganti(&s, 0, true),
            sudasa(&s, &d, 95.0),
        ] {
            twelve_per_sign(&m);
        }
    }

    #[test]
    fn varnada_counts_from_varnada_lagna() {
        let (s, d) = chart();
        let m = varnada(&s, &d, 0, 3, 5);
        for x in m.iter().take(11) {
            let first = (x.sign.index() + 12 - 5) % 12;
            assert!(x.years == first as f64 || x.years == (12 - first) as f64);
        }
        // The Varnada Lagna's own sign has no first-cycle period.
        assert_eq!(m.iter().filter(|x| x.sign == Rashi::Kanya).count(), 1);
    }

    #[test]
    fn brahma_is_never_saturn_or_a_node() {
        for lagna in 0..12 {
            for shift in 0..12 {
                let s: [usize; 9] = std::array::from_fn(|i| (i * 5 + shift) % 12);
                let b = brahma_graha(&s, &[12.0; 9], lagna);
                assert!(b <= 5, "lagna {lagna} shift {shift}: {b}");
            }
        }
        let (s, d) = chart();
        check(&sthira(&s, &d, 0), 12);
    }

    #[test]
    fn niryana_shoola_book_example() {
        // PVR, Example 85 / Chart 39: Saturn Ge, Rahu Cn, lagna with the Sun,
        // Moon, Mercury, Jupiter and Venus in Leo, Mars Vi, Ketu Cp. Virgo (the
        // 2nd, with Mars) beats Pisces and, being even, runs backward.
        let s = [4, 4, 5, 4, 4, 4, 2, 3, 9];
        let m = niryana_shoola(&s, &[10.0; 9], 4);
        let got: Vec<(usize, f64)> = m
            .iter()
            .take(6)
            .map(|x| (x.sign.index(), x.years))
            .collect();
        assert_eq!(
            got,
            vec![(5, 9.0), (4, 8.0), (3, 7.0), (2, 9.0), (1, 8.0), (0, 7.0)]
        );
    }

    #[test]
    fn mandooka_variants() {
        let (s, d) = chart();
        let m = mandooka_d11(&s, &d, 0);
        check(&m, 12);
        // Every sign once: six alternate signs, then the six between.
        let mut seen: Vec<usize> = m.iter().map(|x| x.sign.index()).collect();
        seen.sort_unstable();
        assert_eq!(seen, (0..12).collect::<Vec<_>>());
        assert_eq!((m[1].sign.index() + 12 - m[0].sign.index()) % 12 % 2, 0);
        // K.N. Rao: lagna Aries starts at Aries, then Cancer (kendras).
        let k = mandooka_kn_rao(&s, 0);
        check(&k, 12);
        assert_eq!(k[0].sign, Rashi::Mesha);
        assert_eq!(k[1].sign, Rashi::Karka);
        // Aries' lord Mars is in Gemini: Ar→Ge counts 3.
        assert_eq!(k[0].years, 3.0);
    }

    #[test]
    fn drig_groups_follow_aspects() {
        let (s, d) = chart();
        let m = drig(&s, &d, 0);
        check(&m, 12);
        // Lagna Aries: the 9th Sagittarius first, then the duals it aspects.
        assert_eq!(m[0].sign, Rashi::Dhanu);
        assert!(m[1..4].iter().all(|x| x.sign.index() % 3 == 2));
        assert_eq!(m[4].sign, Rashi::Makara);
    }

    #[test]
    fn sudasa_first_period_is_the_balance() {
        let (s, d) = chart();
        // Sree Lagna 15° Cancer: half of the sign remains.
        let m = sudasa(&s, &d, 105.0);
        let full = narayana_years(&placements(&s, &d), m[0].sign.index()) as f64;
        assert!((m[0].years - full / 2.0).abs() < 1e-9);
    }

    #[test]
    fn trikona_runs_one_cycle() {
        let (s, d) = chart();
        let m = trikona(&s, &d, 0);
        let mut seen: Vec<usize> = m.iter().map(|x| x.sign.index()).collect();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), m.len());
    }
}
