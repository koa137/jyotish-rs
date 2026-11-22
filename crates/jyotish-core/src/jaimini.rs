//! Jaimini strength: the stronger of two planets (used to pick the acting lord
//! of Scorpio / Aquarius from their co-lords, and — later — for chara karakas
//! and rasi dashas). Ported from PVR Rao's PyJHora, quirks and all, so results
//! match JHora.

use crate::graha::Graha;
use crate::rashi::Rashi;

/// Jaimini rasi drishti: the three signs each sign aspects.
const RASI_DRISHTI: [[usize; 3]; 12] = [
    [4, 7, 10],
    [3, 6, 9],
    [5, 8, 11],
    [1, 7, 10],
    [0, 6, 9],
    [2, 8, 11],
    [1, 4, 10],
    [0, 3, 9],
    [2, 5, 11],
    [1, 4, 7],
    [0, 3, 6],
    [2, 5, 8],
];

/// Classical sign-lord as a graha id (0 = Sun … 6 = Saturn).
const SIGN_LORD: [usize; 12] = [2, 5, 3, 1, 0, 3, 5, 2, 4, 6, 6, 4];

/// `house_strengths_of_planets[graha][sign]`; 4 = exalted (PyJHora `const`).
const STRENGTH: [[u8; 12]; 9] = [
    [4, 1, 2, 2, 5, 2, 0, 3, 3, 1, 1, 3], // Sun
    [2, 4, 3, 5, 3, 3, 2, 0, 2, 2, 2, 2], // Moon
    [5, 2, 1, 0, 3, 1, 2, 5, 3, 4, 2, 3], // Mars
    [2, 3, 5, 1, 3, 5, 3, 2, 2, 2, 2, 0], // Mercury
    [3, 1, 1, 4, 3, 3, 1, 3, 5, 0, 2, 5], // Jupiter
    [2, 5, 3, 1, 1, 0, 5, 2, 3, 3, 3, 4], // Venus
    [0, 3, 3, 1, 1, 3, 4, 1, 2, 5, 5, 2], // Saturn
    [1, 4, 4, 1, 1, 3, 3, 0, 0, 3, 1, 3], // Rahu
    [1, 0, 0, 1, 1, 3, 3, 4, 4, 3, 1, 3], // Ketu
];

const EXALTED: u8 = 4;
const MERCURY: usize = 3;
const JUPITER: usize = 4;
const RAHU: usize = 7;
const KETU: usize = 8;

/// Natural strength of a sign's modality: dual (3) > fixed (2) > movable (1).
fn modality(sign: usize) -> u8 {
    match sign % 3 {
        0 => 1, // movable: 0,3,6,9
        1 => 2, // fixed:   1,4,7,10
        _ => 3, // dual:    2,5,8,11
    }
}

/// The node's own sign (Rahu → Aquarius, Ketu → Scorpio).
fn node_sign(node: usize) -> usize {
    if node == RAHU {
        10
    } else {
        7
    }
}

/// Whether a planet occupies a sign that aspects `target` (rasi drishti).
fn aspects(planet: usize, target: usize, signs: &[usize; 9]) -> bool {
    RASI_DRISHTI[signs[planet]].contains(&target)
}

/// Rule-2 tally for a house `h`: how many of {Mercury, Jupiter, dispositor} are
/// conjoined in `h` or aspect it. (Faithfully mirrors PyJHora, including its
/// mixing of the dispositor's planet-id into the conjoin test.)
fn jup_merc_disp(h: usize, signs: &[usize; 9]) -> i32 {
    let disp = SIGN_LORD[h];
    let mut c = 0;
    for v in [signs[MERCURY], signs[JUPITER], disp] {
        if v == h {
            c += 1;
        }
    }
    for p in [MERCURY, JUPITER, disp] {
        if aspects(p, h, signs) {
            c += 1;
        }
    }
    c
}

/// `_stronger_planet_new`: the winner through Rules Basic–4, or `None` on a tie.
fn stronger_new(p1: usize, p2: usize, signs: &[usize; 9]) -> Option<usize> {
    if p1 == p2 {
        return Some(p1);
    }
    let (h1, h2) = (signs[p1], signs[p2]);

    // Basic rule: when a node is involved, whichever of the pair is NOT in the
    // node's own sign (while the other is) is stronger.
    if [RAHU, KETU].contains(&p1) || [RAHU, KETU].contains(&p2) {
        let node = if [RAHU, KETU].contains(&p1) { p1 } else { p2 };
        let lh = node_sign(node);
        if h1 == lh && h2 != lh {
            return Some(p2);
        }
        if h2 == lh && h1 != lh {
            return Some(p1);
        }
    }

    // Rule 1: more co-located planets.
    let c1 = (0..9).filter(|&p| signs[p] == h1).count() as i32 - 1;
    let c2 = (0..9).filter(|&p| signs[p] == h2).count() as i32 - 1;
    if c1 != c2 {
        return Some(if c1 > c2 { p1 } else { p2 });
    }

    // Rule 2: Jupiter / Mercury / dispositor conjunction + aspect.
    let (r1, r2) = (jup_merc_disp(h1, signs), jup_merc_disp(h2, signs));
    if r1 != r2 {
        return Some(if r1 > r2 { p1 } else { p2 });
    }

    // Rule 3: exaltation (PyJHora only lets the first planet win here).
    if STRENGTH[p1][h1] == EXALTED && STRENGTH[p1][h1] > STRENGTH[p2][h2] {
        return Some(p1);
    }

    // Rule 4: natural (modality) strength.
    let (m1, m2) = (modality(h1), modality(h2));
    if m1 != m2 {
        return Some(if m1 > m2 { p1 } else { p2 });
    }

    None
}

/// The stronger of two planets by Jaimini rules (outside a dasha). `signs[i]`
/// and `degrees[i]` are the sign (0–11) and degree-in-sign of graha `i`
/// (`Graha as usize`: 0 = Sun … 8 = Ketu). The final tie-break is the planet
/// more advanced in its sign.
pub fn stronger_planet(p1: Graha, p2: Graha, signs: &[usize; 9], degrees: &[f64; 9]) -> Graha {
    let (i1, i2) = (p1 as usize, p2 as usize);
    match stronger_new(i1, i2, signs) {
        Some(w) => Graha::ALL[w],
        None if degrees[i1] > degrees[i2] => p1,
        None => p2,
    }
}

/// The stronger of two rasis by Jaimini rules (Rules 1–6), used e.g. for the
/// Narayana-dasha seed. `signs[i]`/`degrees[i]` are graha `i`'s sign (0–11) and
/// degree-in-sign (`Graha as usize`: 0 = Sun … 8 = Ketu). Ported from PyJHora
/// `stronger_rasi_from_planet_positions`.
pub fn stronger_rasi(rasi1: usize, rasi2: usize, signs: &[usize; 9], degrees: &[f64; 9]) -> usize {
    if rasi1 == rasi2 {
        return rasi1;
    }
    // Rule 1: the rasi holding more planets is stronger.
    let c1 = (0..9).filter(|&p| signs[p] == rasi1).count();
    let c2 = (0..9).filter(|&p| signs[p] == rasi2).count();
    if c1 != c2 {
        return if c1 > c2 { rasi1 } else { rasi2 };
    }
    // Rule 2: more of {Jupiter, Mercury, dispositor} conjoining/aspecting it.
    let (r1, r2) = (jup_merc_disp(rasi1, signs), jup_merc_disp(rasi2, signs));
    if r1 != r2 {
        return if r1 > r2 { rasi1 } else { rasi2 };
    }
    // Rule 3: contains an exalted planet while the other does not.
    let has_exalted = |r: usize| (0..9).any(|p| signs[p] == r && STRENGTH[p][r] == EXALTED);
    let (e1, e2) = (has_exalted(rasi1), has_exalted(rasi2));
    if e1 && !e2 {
        return rasi1;
    }
    if e2 && !e1 {
        return rasi2;
    }
    // Rule 4: a rasi whose lord sits in a sign of the *opposite* oddity is
    // stronger. (Odd signs are the 0-indexed-even ones: Aries, Gemini, …)
    let is_odd = |s: usize| s % 2 == 0;
    let has_oddity = |r: usize| is_odd(r) != is_odd(signs[SIGN_LORD[r]]);
    let (o1, o2) = (has_oddity(rasi1), has_oddity(rasi2));
    if o1 && !o2 {
        return rasi1;
    }
    if o2 && !o1 {
        return rasi2;
    }
    // Rule 5: natural strength — dual (3) > fixed (2) > movable (1).
    let (m1, m2) = (modality(rasi1), modality(rasi2));
    if m1 != m2 {
        return if m1 > m2 { rasi1 } else { rasi2 };
    }
    // Rule 6: the rasi whose lord is more advanced in its sign (ties → rasi2,
    // matching PyJHora).
    if degrees[SIGN_LORD[rasi1]] > degrees[SIGN_LORD[rasi2]] {
        rasi1
    } else {
        rasi2
    }
}

/// Exaltation sign per graha (`Graha as usize`); debilitation is the 7th from
/// it. A dedicated table because the shared strength table encodes Mercury's
/// exaltation sign (Virgo) as its *own* sign, masking the exaltation.
const EXALTATION_SIGN: [usize; 9] = [
    0,  // Sun — Aries
    1,  // Moon — Taurus
    9,  // Mars — Capricorn
    5,  // Mercury — Virgo
    3,  // Jupiter — Cancer
    11, // Venus — Pisces
    6,  // Saturn — Libra
    1,  // Rahu — Taurus (JHora convention)
    7,  // Ketu — Scorpio
];

/// `+1` if `graha` is exalted in `sign`, `−1` if debilitated (the 7th from its
/// exaltation), else `0` — the Narayana-dasha duration adjustment.
pub fn exaltation_adjustment(graha: Graha, sign: usize) -> i32 {
    let exalted = EXALTATION_SIGN[graha as usize];
    if sign == exalted {
        1
    } else if sign == (exalted + 6) % 12 {
        -1
    } else {
        0
    }
}

/// The acting lord of a sign for dasha purposes: the stronger co-lord for
/// Scorpio (Mars/Ketu) and Aquarius (Saturn/Rahu), else the classical lord.
/// (PyJHora `house_owner_from_planet_positions` with `check_during_dhasa`.)
pub fn acting_lord(sign: usize, signs: &[usize; 9], degrees: &[f64; 9]) -> Graha {
    match sign {
        7 => stronger_planet(Graha::Mars, Graha::Ketu, signs, degrees), // Scorpio
        10 => stronger_planet(Graha::Saturn, Graha::Rahu, signs, degrees), // Aquarius
        _ => Rashi::ALL[sign].lord(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 40 charts with PyJHora's stronger(Mars,Ketu) and stronger(Saturn,Rahu).
    // Each line: sign0..8 | deg0..8 | strongerMarsKetu strongerSaturnRahu.
    const CASES: &str = "\
10,1,0,11,4,3,3,2,11 | 3.07,22.22,16.36,17.71,0.95,2.81,6.98,18.06,16.84 | 8 6
8,6,3,7,9,4,0,2,11 | 12.68,8.34,6.46,22.9,3.07,11.4,10.77,10.32,7.94 | 2 6
8,1,6,1,8,4,10,9,5 | 17.32,21.14,1.37,6.84,8.68,2.39,6.98,3.03,8.34 | 2 7
2,5,5,3,10,4,11,10,10 | 2.14,19.05,16.02,7.34,13.87,8.1,27.76,20.64,6.59 | 8 6
0,3,0,5,6,4,1,3,9 | 26.29,9.44,19.66,11.87,27.44,13.77,7.95,7.4,16.84 | 2 7
6,9,6,5,3,2,8,7,1 | 22.67,25.83,4.59,4.8,20.41,17.89,11.54,17.88,14.04 | 2 6
0,10,11,1,10,8,4,10,5 | 3.35,13.04,13.61,28.61,26.28,7.9,15.02,5.36,27.38 | 8 6
10,8,9,3,2,5,2,8,8 | 27.55,17.97,14.66,3.36,10.89,29.56,24.2,7.18,7.23 | 8 7
1,11,7,1,8,2,2,10,7 | 28.41,4.95,15.83,18.2,28.93,27.87,22.66,20.7,21.39 | 8 6
10,5,7,8,7,1,3,3,1 | 10.14,17.65,6.9,6.61,2.13,18.93,6.87,27.16,25.79 | 8 7
4,10,7,3,8,2,11,9,9 | 14.18,23.54,24.22,5.71,2.91,12.93,12.71,14.01,21.87 | 8 7
10,1,0,6,11,5,1,3,3 | 5.71,13.46,12.66,8.36,7.49,27.7,13.29,25.84,16.51 | 8 6
8,0,1,3,2,6,7,7,3 | 25.94,27.07,4.94,0.06,11.71,27.8,23.55,8.56,20.9 | 8 6
8,10,11,7,2,3,4,3,0 | 17.38,16.27,22.44,1.71,17.53,15.09,25.58,4.72,28.82 | 2 7
1,9,1,10,3,6,1,9,3 | 17.37,1.19,2.46,19.72,16.96,9.49,7.82,20.09,9.43 | 2 6
10,10,4,7,5,1,0,7,9 | 29.95,29.88,2.2,6.39,7.96,28.0,26.43,26.38,11.09 | 8 7
8,11,4,9,10,8,0,10,8 | 8.98,19.9,28.17,4.03,3.46,3.21,16.6,8.17,18.14 | 8 6
10,10,4,8,7,4,0,1,10 | 12.71,8.3,0.11,23.13,19.11,7.86,22.24,16.55,12.83 | 8 6
11,2,8,0,5,9,8,2,6 | 3.82,9.25,26.97,23.88,25.82,26.97,6.3,7.49,3.08 | 2 6
6,9,11,2,3,2,2,6,0 | 5.38,27.73,23.47,12.35,20.1,22.05,7.45,4.78,21.04 | 2 6
7,3,3,7,5,4,3,3,0 | 19.8,11.95,8.36,2.08,23.2,10.53,15.28,20.39,25.31 | 2 7
1,4,2,9,4,0,1,9,6 | 10.37,23.59,13.09,29.53,3.47,26.99,5.7,1.33,13.08 | 8 7
8,10,11,11,11,10,3,5,6 | 2.1,19.93,9.91,9.42,25.44,21.59,9.01,9.28,12.25 | 2 7
8,2,3,6,10,6,10,11,2 | 18.47,9.03,16.44,0.01,8.61,12.9,17.4,19.64,13.95 | 8 7
8,7,11,2,10,1,4,8,10 | 18.99,10.06,24.55,22.53,20.18,6.74,5.97,0.73,7.35 | 8 7
1,7,6,10,9,3,11,11,6 | 14.83,7.32,19.68,0.17,22.53,23.1,3.2,12.75,5.28 | 2 7
0,8,3,1,7,2,7,10,8 | 29.64,17.86,28.5,26.74,18.38,21.58,15.14,24.92,16.44 | 8 6
7,7,4,3,10,4,8,7,10 | 7.18,13.2,21.41,7.03,10.08,26.79,2.42,4.52,11.49 | 8 7
1,6,6,5,8,7,6,0,3 | 24.99,11.68,23.09,28.38,0.59,26.42,17.27,14.31,28.28 | 2 6
6,8,11,11,8,9,3,7,3 | 8.19,14.57,11.67,20.07,23.94,21.73,25.22,27.59,29.42 | 2 6
6,9,9,10,0,1,10,6,2 | 26.01,5.45,7.8,9.82,13.64,10.13,26.39,8.35,28.54 | 2 7
1,7,0,11,8,0,5,3,10 | 2.06,28.72,1.21,0.93,7.42,25.18,18.64,7.16,14.21 | 2 6
3,7,11,4,5,2,9,9,11 | 21.55,23.33,4.91,9.33,17.36,27.87,17.27,27.24,11.26 | 8 7
9,11,10,3,1,11,4,10,9 | 24.17,23.89,16.98,1.23,15.98,19.85,2.07,19.43,0.38 | 8 6
1,6,5,10,7,11,2,6,2 | 22.01,28.96,8.1,24.25,16.15,14.5,13.07,21.93,8.05 | 8 7
1,4,7,3,7,9,9,10,6 | 10.09,14.83,9.75,14.63,10.64,7.75,8.39,17.88,26.4 | 8 6
3,1,3,11,6,7,8,3,11 | 14.28,21.36,13.45,0.52,8.83,12.13,7.3,19.92,11.07 | 2 7
6,11,8,5,5,11,7,4,4 | 7.54,3.62,5.78,3.59,16.08,22.87,5.55,6.49,14.53 | 8 7
8,9,4,1,3,4,3,5,2 | 9.07,21.24,3.8,1.37,1.64,8.76,28.32,19.14,22.58 | 2 6
9,4,7,7,7,5,2,0,4 | 28.23,14.33,24.66,12.02,2.22,18.88,1.61,4.48,16.89 | 8 7";

    #[test]
    fn stronger_rasi_rule1_planet_count() {
        // Sun+Moon in Aries(0), Mars in Virgo(5), the rest spread out.
        let signs = [0, 0, 5, 1, 2, 3, 4, 6, 7];
        let degs = [0.0f64; 9];
        // Aries holds 2 planets vs Virgo's 1 → Aries wins, both call orders,
        // degree-independent (Rule 1 decides before Rule 6).
        assert_eq!(stronger_rasi(0, 5, &signs, &degs), 0);
        assert_eq!(stronger_rasi(5, 0, &signs, &degs), 0);
        // Same rasi is trivially itself.
        assert_eq!(stronger_rasi(3, 3, &signs, &degs), 3);
    }

    #[test]
    fn matches_pyjhora_co_lords() {
        for (n, line) in CASES.lines().enumerate() {
            let parts: Vec<&str> = line.split('|').collect();
            let signs: [usize; 9] = parts[0]
                .trim()
                .split(',')
                .map(|s| s.parse().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            let degs: [f64; 9] = parts[1]
                .trim()
                .split(',')
                .map(|s| s.parse().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            let want: Vec<usize> = parts[2]
                .trim()
                .split(' ')
                .map(|s| s.parse().unwrap())
                .collect();
            let mk = stronger_planet(Graha::Mars, Graha::Ketu, &signs, &degs) as usize;
            let sr = stronger_planet(Graha::Saturn, Graha::Rahu, &signs, &degs) as usize;
            assert_eq!(mk, want[0], "case {n}: stronger(Mars,Ketu)");
            assert_eq!(sr, want[1], "case {n}: stronger(Saturn,Rahu)");
        }
    }
}
