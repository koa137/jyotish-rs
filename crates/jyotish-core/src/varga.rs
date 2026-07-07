//! Vargas — the divisional (harmonic) charts of the Shodasavarga.
//!
//! A varga maps a body's rasi longitude onto a sign in a divisional chart,
//! following traditional Parashari (BPHS) rules. This module ports the logic
//! from the author's `d60_deities` project and has been verified division by
//! division against the worked examples in *Vedic Astrology: An Integrated
//! Approach* (VAIA) §6.2 — see the tests.
//!
//! Input is a sidereal ecliptic longitude in degrees; output is the divisional
//! [`Rashi`] and an "amsa degree" (the body's progress through its division,
//! scaled to a full 30° sign — the value most Vedic software displays).

use crate::angle::normalize_degrees;
use crate::rashi::Rashi;

/// The sixteen divisional charts of the Shodasavarga.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Varga {
    /// Rasi chart — the birth chart itself.
    D1,
    /// Hora — wealth.
    D2,
    /// Drekkana — siblings.
    D3,
    /// Chaturthamsa — fortune, property.
    D4,
    /// Saptamsa — children.
    D7,
    /// Navamsa — spouse, dharma; the most important varga after D1.
    D9,
    /// Dasamsa — career.
    D10,
    /// Dwadasamsa — parents.
    D12,
    /// Shodasamsa — vehicles, luxuries.
    D16,
    /// Vimsamsa — spiritual pursuits.
    D20,
    /// Chaturvimsamsa — education.
    D24,
    /// Saptavimsamsa (Bhamsa) — strengths and weaknesses.
    D27,
    /// Trimsamsa — misfortunes (unequal division).
    D30,
    /// Khavedamsa — auspicious/inauspicious effects.
    D40,
    /// Akshavedamsa — general wellbeing.
    D45,
    /// Shashtiamsa — overall, karma from past lives.
    D60,
}

impl Varga {
    /// All sixteen vargas of the Shodasavarga, in ascending division order.
    pub const SHODASAVARGA: [Varga; 16] = [
        Varga::D1,
        Varga::D2,
        Varga::D3,
        Varga::D4,
        Varga::D7,
        Varga::D9,
        Varga::D10,
        Varga::D12,
        Varga::D16,
        Varga::D20,
        Varga::D24,
        Varga::D27,
        Varga::D30,
        Varga::D40,
        Varga::D45,
        Varga::D60,
    ];

    /// The division number (the *D* in D-9, etc.).
    pub fn divisions(self) -> u16 {
        match self {
            Varga::D1 => 1,
            Varga::D2 => 2,
            Varga::D3 => 3,
            Varga::D4 => 4,
            Varga::D7 => 7,
            Varga::D9 => 9,
            Varga::D10 => 10,
            Varga::D12 => 12,
            Varga::D16 => 16,
            Varga::D20 => 20,
            Varga::D24 => 24,
            Varga::D27 => 27,
            Varga::D30 => 30,
            Varga::D40 => 40,
            Varga::D45 => 45,
            Varga::D60 => 60,
        }
    }

    /// Short code, e.g. `"D9"`.
    pub fn code(self) -> &'static str {
        match self {
            Varga::D1 => "D1",
            Varga::D2 => "D2",
            Varga::D3 => "D3",
            Varga::D4 => "D4",
            Varga::D7 => "D7",
            Varga::D9 => "D9",
            Varga::D10 => "D10",
            Varga::D12 => "D12",
            Varga::D16 => "D16",
            Varga::D20 => "D20",
            Varga::D24 => "D24",
            Varga::D27 => "D27",
            Varga::D30 => "D30",
            Varga::D40 => "D40",
            Varga::D45 => "D45",
            Varga::D60 => "D60",
        }
    }

    /// Traditional name, e.g. `"Navamsa"`.
    pub fn name(self) -> &'static str {
        match self {
            Varga::D1 => "Rasi",
            Varga::D2 => "Hora",
            Varga::D3 => "Drekkana",
            Varga::D4 => "Chaturthamsa",
            Varga::D7 => "Saptamsa",
            Varga::D9 => "Navamsa",
            Varga::D10 => "Dasamsa",
            Varga::D12 => "Dwadasamsa",
            Varga::D16 => "Shodasamsa",
            Varga::D20 => "Vimsamsa",
            Varga::D24 => "Chaturvimsamsa",
            Varga::D27 => "Saptavimsamsa",
            Varga::D30 => "Trimsamsa",
            Varga::D40 => "Khavedamsa",
            Varga::D45 => "Akshavedamsa",
            Varga::D60 => "Shashtiamsa",
        }
    }
}

/// A body's placement in a divisional chart.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VargaPosition {
    /// The divisional sign the body occupies.
    pub rashi: Rashi,
    /// Amsa degree: progress through the division scaled to `[0, 30)`.
    pub degree_in_sign: f64,
}

impl VargaPosition {
    /// A synthetic sidereal longitude (`sign_index * 30 + degree_in_sign`) for
    /// feeding whole-sign chart renderers that place bodies from a longitude.
    pub fn longitude(&self) -> f64 {
        self.rashi.index() as f64 * 30.0 + self.degree_in_sign
    }
}

// Sign-nature helpers (0-based indices: Aries = 0).
fn is_movable(z: usize) -> bool {
    matches!(z, 0 | 3 | 6 | 9)
}
fn is_fixed(z: usize) -> bool {
    matches!(z, 1 | 4 | 7 | 10)
}

/// Starting sign by rasi nature (movable / fixed / dual).
fn element_start(z: usize, movable: usize, fixed: usize, dual: usize) -> usize {
    if is_movable(z) {
        movable
    } else if is_fixed(z) {
        fixed
    } else {
        dual
    }
}

/// Starting sign by odd/even rasi. Even 0-based index = odd sign in 1-based
/// numbering (Aries = 1st), so `z % 2 == 0` selects the odd-sign start.
fn odd_even_start(z: usize, odd: usize, even: usize) -> usize {
    if z % 2 == 0 {
        odd
    } else {
        even
    }
}

/// Map progress within a division onto a 0-30° amsa degree.
fn amsa_degree(total_min: f64, width_min: f64, div_index: f64) -> f64 {
    ((total_min - div_index * width_min) / width_min) * 30.0
}

/// Equal-width varga where each division steps one sign forward from a starting
/// sign — the shared pattern for D7, D9, D10, D12, D16, D20, D24, D27, D40,
/// D45, D60.
fn cyclic(total_min: f64, count: usize, start: usize) -> (usize, f64) {
    let width = 1800.0 / count as f64; // 30° * 60'
    let part = ((total_min / width).floor() as usize).min(count - 1);
    ((start + part) % 12, amsa_degree(total_min, width, part as f64))
}

/// D30 uses unequal bands assigned to five planets' signs, differing between
/// odd and even rasis (both order and widths reverse).
fn trimsamsa(z: usize, deg_in_sign: f64) -> (usize, f64) {
    // (start°, end°, sign index)
    const ODD: [(f64, f64, usize); 5] = [
        (0.0, 5.0, 0),   // Aries
        (5.0, 10.0, 10), // Aquarius
        (10.0, 18.0, 8), // Sagittarius
        (18.0, 25.0, 2), // Gemini
        (25.0, 30.0, 6), // Libra
    ];
    const EVEN: [(f64, f64, usize); 5] = [
        (0.0, 5.0, 1),    // Taurus
        (5.0, 12.0, 5),   // Virgo
        (12.0, 20.0, 11), // Pisces
        (20.0, 25.0, 9),  // Capricorn
        (25.0, 30.0, 7),  // Scorpio
    ];
    let table = if z % 2 == 0 { &ODD } else { &EVEN };
    let band = table.iter().find(|b| deg_in_sign < b.1).unwrap_or(&table[4]);
    let frac = (deg_in_sign - band.0) / (band.1 - band.0);
    (band.2, frac * 30.0)
}

/// Compute a body's placement in a divisional chart from its sidereal
/// ecliptic longitude (degrees).
/// The three Drekkana (D3) sign, for the drekkana `d` (0/1/2) of rasi `z`, under
/// the given `method` (JHora's Drekkana options; 1 = Standard Parasara default).
/// See the D3 methods table (from PVR Rao's PyJHora).
fn drekkana_sign(z: usize, d: usize, method: u8) -> usize {
    match method {
        // Parivritti-traya (tri-cyclical): 36 drekkanas counted straight from Aries.
        2 => (3 * z + d) % 12,
        // Somanatha (hybrid-cyclical): odd signs count up from Aries, even signs
        // count down from Pisces.
        3 => {
            if z % 2 == 0 {
                (3 * (z / 2) + d) % 12
            } else {
                (11 + 24 - 3 * ((z - 1) / 2) - d) % 12
            }
        }
        // Jagannatha: the element's three signs, reckoned from that element's
        // movable sign (fire→Ar, earth→Cp, air→Li, water→Cn).
        4 => {
            const BASE: [[usize; 3]; 4] = [[0, 4, 8], [9, 1, 5], [6, 10, 2], [3, 7, 11]];
            BASE[z % 4][d]
        }
        // Uma-Shambhu (re-interpreted Parasara): cyclical, drekkana order reversed
        // within even signs.
        5 => {
            if z % 2 == 0 {
                (3 * z + d) % 12
            } else {
                (3 * z + 2 - d) % 12
            }
        }
        // Standard Parasara (default): same / 5th / 9th (trines).
        _ => (z + 4 * d) % 12,
    }
}

/// `method` selects an alternate calculation where one exists (currently only
/// D3); pass `1` for the standard/default method of every varga.
pub fn varga_position(sidereal_longitude: f64, varga: Varga, method: u8) -> VargaPosition {
    let long = normalize_degrees(sidereal_longitude);
    let z = ((long / 30.0) as usize).min(11);
    let rem = long - 30.0 * z as f64; // degrees into the sign, [0, 30)
    let total_min = rem * 60.0;

    let (sign_index, degree_in_sign) = match varga {
        Varga::D1 => (z, rem),
        Varga::D2 => {
            let width = 900.0; // 15°
            let div = ((total_min / width).floor() as usize).min(1);
            let is_odd_sign = z % 2 == 0;
            let is_sun_hora = if is_odd_sign { div == 0 } else { div == 1 };
            let sign = if is_sun_hora { 4 } else { 3 }; // Leo (Sun) or Cancer (Moon)
            (sign, amsa_degree(total_min, width, div as f64))
        }
        Varga::D3 => {
            let width = 600.0; // 10°
            let div = ((total_min / width).floor() as usize).min(2);
            (
                drekkana_sign(z, div, method),
                amsa_degree(total_min, width, div as f64),
            )
        }
        Varga::D4 => {
            let width = 450.0; // 7°30'
            let part = ((total_min / width).floor() as usize).min(3);
            // The four parts land in the kendras (1st, 4th, 7th, 10th).
            ((z + 3 * part) % 12, amsa_degree(total_min, width, part as f64))
        }
        Varga::D7 => cyclic(total_min, 7, odd_even_start(z, z, (z + 6) % 12)),
        Varga::D9 => cyclic(total_min, 9, element_start(z, z, (z + 8) % 12, (z + 4) % 12)),
        Varga::D10 => cyclic(total_min, 10, odd_even_start(z, z, (z + 8) % 12)),
        Varga::D12 => cyclic(total_min, 12, z),
        Varga::D16 => cyclic(total_min, 16, element_start(z, 0, 4, 8)),
        Varga::D20 => cyclic(total_min, 20, element_start(z, 0, 8, 4)),
        Varga::D24 => cyclic(total_min, 24, odd_even_start(z, 4, 3)),
        Varga::D27 => cyclic(total_min, 27, [0, 3, 6, 9][z % 4]),
        Varga::D30 => trimsamsa(z, rem),
        Varga::D40 => cyclic(total_min, 40, odd_even_start(z, 0, 6)),
        Varga::D45 => cyclic(total_min, 45, element_start(z, 0, 4, 8)),
        Varga::D60 => cyclic(total_min, 60, z),
    };

    VargaPosition {
        rashi: Rashi::ALL[sign_index],
        degree_in_sign,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sidereal longitude for `degree` within `rashi`.
    fn at(rashi: Rashi, degree: f64) -> f64 {
        rashi.index() as f64 * 30.0 + degree
    }

    fn sign(long: f64, v: Varga) -> Rashi {
        varga_position(long, v, 1).rashi
    }

    fn sign_m(long: f64, v: Varga, method: u8) -> Rashi {
        varga_position(long, v, method).rashi
    }

    // Drekkana methods (PVR Rao's PyJHora). Check the three drekkanas of a couple
    // of signs against each method's rule.
    #[test]
    fn drekkana_methods() {
        // Standard Parasara (1): same / 5th / 9th (trine).
        assert_eq!(sign_m(at(Rashi::Vrishabha, 3.0), Varga::D3, 1), Rashi::Vrishabha);
        assert_eq!(sign_m(at(Rashi::Vrishabha, 15.0), Varga::D3, 1), Rashi::Kanya); // 5th
        assert_eq!(sign_m(at(Rashi::Vrishabha, 25.0), Varga::D3, 1), Rashi::Makara); // 9th
        // Parivritti-traya (2): rasi index r → (3r, 3r+1, 3r+2). Taurus (r=1) → Cn,Le,Vi.
        assert_eq!(sign_m(at(Rashi::Vrishabha, 3.0), Varga::D3, 2), Rashi::Karka);
        assert_eq!(sign_m(at(Rashi::Vrishabha, 15.0), Varga::D3, 2), Rashi::Simha);
        assert_eq!(sign_m(at(Rashi::Vrishabha, 25.0), Varga::D3, 2), Rashi::Kanya);
        // Somanatha (3): even sign Taurus counts down from Pisces → Pi, Aq, Cp.
        assert_eq!(sign_m(at(Rashi::Vrishabha, 3.0), Varga::D3, 3), Rashi::Meena);
        assert_eq!(sign_m(at(Rashi::Vrishabha, 15.0), Varga::D3, 3), Rashi::Kumbha);
        assert_eq!(sign_m(at(Rashi::Vrishabha, 25.0), Varga::D3, 3), Rashi::Makara);
        // odd sign Aries counts up from Aries → Ar, Ta, Ge.
        assert_eq!(sign_m(at(Rashi::Mesha, 3.0), Varga::D3, 3), Rashi::Mesha);
        assert_eq!(sign_m(at(Rashi::Mesha, 25.0), Varga::D3, 3), Rashi::Mithuna);
        // Jagannatha (4): earth sign Taurus → Cp, Ta, Vi (from movable Capricorn).
        assert_eq!(sign_m(at(Rashi::Vrishabha, 3.0), Varga::D3, 4), Rashi::Makara);
        assert_eq!(sign_m(at(Rashi::Vrishabha, 15.0), Varga::D3, 4), Rashi::Vrishabha);
        assert_eq!(sign_m(at(Rashi::Vrishabha, 25.0), Varga::D3, 4), Rashi::Kanya);
        // Uma-Shambhu (5): even sign Taurus reverses → 3r+2, +1, +0 = Vi, Le, Cn.
        assert_eq!(sign_m(at(Rashi::Vrishabha, 3.0), Varga::D3, 5), Rashi::Kanya);
        assert_eq!(sign_m(at(Rashi::Vrishabha, 15.0), Varga::D3, 5), Rashi::Simha);
        assert_eq!(sign_m(at(Rashi::Vrishabha, 25.0), Varga::D3, 5), Rashi::Karka);
    }

    #[test]
    fn d1_is_identity() {
        assert_eq!(sign(at(Rashi::Mithuna, 11.0), Varga::D1), Rashi::Mithuna);
    }

    // VAIA §6.2.2 Hora rule: odd rasi first 15° → Sun's hora (Leo), second →
    // Moon's hora (Cancer); even rasi reversed.
    #[test]
    fn d2_hora() {
        assert_eq!(sign(at(Rashi::Mesha, 5.0), Varga::D2), Rashi::Simha); // odd, 1st → Leo
        assert_eq!(sign(at(Rashi::Mesha, 20.0), Varga::D2), Rashi::Karka); // odd, 2nd → Cancer
        assert_eq!(sign(at(Rashi::Vrishabha, 5.0), Varga::D2), Rashi::Karka); // even, 1st → Cancer
        assert_eq!(sign(at(Rashi::Vrishabha, 20.0), Varga::D2), Rashi::Simha); // even, 2nd → Leo
    }

    // VAIA Example 11 (D3): Gemini 3°→Gemini, 19°→Libra, 21°→Aquarius.
    #[test]
    fn d3_drekkana_vaia_example_11() {
        assert_eq!(sign(at(Rashi::Mithuna, 3.0), Varga::D3), Rashi::Mithuna);
        assert_eq!(sign(at(Rashi::Mithuna, 19.0), Varga::D3), Rashi::Tula);
        assert_eq!(sign(at(Rashi::Mithuna, 21.0), Varga::D3), Rashi::Kumbha);
    }

    // VAIA Example 12 (D4): Taurus 3°→Taurus, 14°→Leo, 23°→Aquarius.
    #[test]
    fn d4_chaturthamsa_vaia_example_12() {
        assert_eq!(sign(at(Rashi::Vrishabha, 3.0), Varga::D4), Rashi::Vrishabha);
        assert_eq!(sign(at(Rashi::Vrishabha, 14.0), Varga::D4), Rashi::Simha);
        assert_eq!(sign(at(Rashi::Vrishabha, 23.0), Varga::D4), Rashi::Kumbha);
    }

    // VAIA Example 14 (D7): Gemini 10°→Leo, Virgo 19°→Cancer.
    #[test]
    fn d7_saptamsa_vaia_example_14() {
        assert_eq!(sign(at(Rashi::Mithuna, 10.0), Varga::D7), Rashi::Simha);
        assert_eq!(sign(at(Rashi::Kanya, 19.0), Varga::D7), Rashi::Karka);
    }

    // VAIA Example 16 (D9): Gemini 11°→Capricorn, Scorpio 19°→Sagittarius.
    #[test]
    fn d9_navamsa_vaia_example_16() {
        assert_eq!(sign(at(Rashi::Mithuna, 11.0), Varga::D9), Rashi::Makara);
        assert_eq!(sign(at(Rashi::Vrishchika, 19.0), Varga::D9), Rashi::Dhanu);
    }

    // VAIA Example 17 (D10): Gemini 10°→Virgo, Scorpio 19°→Capricorn.
    #[test]
    fn d10_dasamsa_vaia_example_17() {
        assert_eq!(sign(at(Rashi::Mithuna, 10.0), Varga::D10), Rashi::Kanya);
        assert_eq!(sign(at(Rashi::Vrishchika, 19.0), Varga::D10), Rashi::Makara);
    }

    // VAIA Example 19 (D12): Gemini 11°→Libra, Scorpio 19°→Gemini.
    #[test]
    fn d12_dwadasamsa_vaia_example_19() {
        assert_eq!(sign(at(Rashi::Mithuna, 11.0), Varga::D12), Rashi::Tula);
        assert_eq!(sign(at(Rashi::Vrishchika, 19.0), Varga::D12), Rashi::Mithuna);
    }

    // VAIA Example 20 (D16): Gemini 11°→Taurus, Scorpio 19°→Gemini.
    #[test]
    fn d16_vaia_example_20() {
        assert_eq!(sign(at(Rashi::Mithuna, 11.0), Varga::D16), Rashi::Vrishabha);
        assert_eq!(sign(at(Rashi::Vrishchika, 19.0), Varga::D16), Rashi::Mithuna);
    }

    // VAIA Example 21 (D20): Gemini 11°→Pisces, Scorpio 19°→Sagittarius.
    #[test]
    fn d20_vaia_example_21() {
        assert_eq!(sign(at(Rashi::Mithuna, 11.0), Varga::D20), Rashi::Meena);
        assert_eq!(sign(at(Rashi::Vrishchika, 19.0), Varga::D20), Rashi::Dhanu);
    }

    // VAIA Example 22 (D24): Gemini 11°→Aries, Scorpio 19°→Libra.
    #[test]
    fn d24_vaia_example_22() {
        assert_eq!(sign(at(Rashi::Mithuna, 11.0), Varga::D24), Rashi::Mesha);
        assert_eq!(sign(at(Rashi::Vrishchika, 19.0), Varga::D24), Rashi::Tula);
    }

    // VAIA Example 23 (D27): Scorpio 19°→Gemini. (The book's Mercury case is an
    // internal counting slip — "10th from Li" is Cancer, not Leo — so only the
    // self-consistent Jupiter case is used here.)
    #[test]
    fn d27_vaia_example_23_jupiter() {
        assert_eq!(sign(at(Rashi::Vrishchika, 19.0), Varga::D27), Rashi::Mithuna);
    }

    // VAIA §6.2.17 D30 bands, both odd (Aries) and even (Taurus) rasis.
    #[test]
    fn d30_trimsamsa_bands() {
        // Odd rasi (Aries): Ar / Aq / Sg / Ge / Li.
        assert_eq!(sign(at(Rashi::Mesha, 3.0), Varga::D30), Rashi::Mesha);
        assert_eq!(sign(at(Rashi::Mesha, 7.0), Varga::D30), Rashi::Kumbha);
        assert_eq!(sign(at(Rashi::Mesha, 12.0), Varga::D30), Rashi::Dhanu);
        assert_eq!(sign(at(Rashi::Mesha, 20.0), Varga::D30), Rashi::Mithuna);
        assert_eq!(sign(at(Rashi::Mesha, 27.0), Varga::D30), Rashi::Tula);
        // Even rasi (Taurus): Ta / Vi / Pi / Cp / Sc.
        assert_eq!(sign(at(Rashi::Vrishabha, 3.0), Varga::D30), Rashi::Vrishabha);
        assert_eq!(sign(at(Rashi::Vrishabha, 8.0), Varga::D30), Rashi::Kanya);
        assert_eq!(sign(at(Rashi::Vrishabha, 15.0), Varga::D30), Rashi::Meena);
        assert_eq!(sign(at(Rashi::Vrishabha, 22.0), Varga::D30), Rashi::Makara);
        assert_eq!(sign(at(Rashi::Vrishabha, 27.0), Varga::D30), Rashi::Vrishchika);
    }

    // VAIA Example 24 (D40): Gemini 11°→Gemini, Scorpio 19°→Scorpio.
    #[test]
    fn d40_vaia_example_24() {
        assert_eq!(sign(at(Rashi::Mithuna, 11.0), Varga::D40), Rashi::Mithuna);
        assert_eq!(sign(at(Rashi::Vrishchika, 19.0), Varga::D40), Rashi::Vrishchika);
    }

    // VAIA Example 25 (D45): Gemini 11°→Aries, Scorpio 19°→Sagittarius.
    #[test]
    fn d45_vaia_example_25() {
        assert_eq!(sign(at(Rashi::Mithuna, 11.0), Varga::D45), Rashi::Mesha);
        assert_eq!(sign(at(Rashi::Vrishchika, 19.0), Varga::D45), Rashi::Dhanu);
    }

    // VAIA Example 26 (D60): Scorpio 12°58'→Sagittarius. Also the classic
    // Sun at Gemini 20°40'→Scorpio check.
    #[test]
    fn d60_shashtiamsa_examples() {
        assert_eq!(sign(at(Rashi::Vrishchika, 12.0 + 58.0 / 60.0), Varga::D60), Rashi::Dhanu);
        assert_eq!(sign(at(Rashi::Mithuna, 20.0 + 40.0 / 60.0), Varga::D60), Rashi::Vrishchika);
    }

    #[test]
    fn synthetic_longitude_round_trips_to_same_sign() {
        let p = varga_position(at(Rashi::Vrishchika, 19.0), Varga::D9, 1);
        assert_eq!(Rashi::from_longitude(p.longitude()), p.rashi);
    }
}
