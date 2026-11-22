//! Vargas — the divisional (harmonic) charts: the Shodasavarga plus the other
//! divisions Jagannatha Hora offers (D5, D6, D8, D11, D81, D108, D144, D150).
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

/// The divisional charts: the sixteen of the Shodasavarga, then JHora's others.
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
    /// Panchamsa — fame, power.
    D5,
    /// Shashthamsa — health.
    D6,
    /// Ashtamsa — sudden events, longevity.
    D8,
    /// Rudramsa / Ekadasamsa — destruction, gains.
    D11,
    /// Navanavamsa — the navamsa of the navamsa.
    D81,
    /// Ashtottaramsa.
    D108,
    /// Dwadasamsa-Dwadasamsa — the D12 of the D12.
    D144,
    /// Nadyamsa — 150 nadis per sign.
    D150,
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

    /// Every varga: the Shodasavarga (in its order) followed by the others.
    pub const ALL: [Varga; 24] = [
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
        Varga::D5,
        Varga::D6,
        Varga::D8,
        Varga::D11,
        Varga::D81,
        Varga::D108,
        Varga::D144,
        Varga::D150,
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
            Varga::D5 => 5,
            Varga::D6 => 6,
            Varga::D8 => 8,
            Varga::D11 => 11,
            Varga::D81 => 81,
            Varga::D108 => 108,
            Varga::D144 => 144,
            Varga::D150 => 150,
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
            Varga::D5 => "D5",
            Varga::D6 => "D6",
            Varga::D8 => "D8",
            Varga::D11 => "D11",
            Varga::D81 => "D81",
            Varga::D108 => "D108",
            Varga::D144 => "D144",
            Varga::D150 => "D150",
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
            Varga::D5 => "Panchamsa",
            Varga::D6 => "Shashthamsa",
            Varga::D8 => "Ashtamsa",
            Varga::D11 => "Rudramsa",
            Varga::D81 => "Navanavamsa",
            Varga::D108 => "Ashtottaramsa",
            Varga::D144 => "Dwadasa-Dwadasamsa",
            Varga::D150 => "Nadyamsa",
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

/// The amsa degree, reckoned from the *end* of the varga sign when the division
/// was counted in reverse (JHora's "reckon divisional longitude from end of
/// sign" for reverse reckoning — so a reverse method inverts the degree).
fn amsa_deg(total_min: f64, width_min: f64, div: usize, reversed: bool) -> f64 {
    let a = amsa_degree(total_min, width_min, div as f64);
    if reversed {
        30.0 - a
    } else {
        a
    }
}

/// The "parivritti" sign-mapping families shared by every equal-division varga
/// (ported from PVR Rao's PyJHora). `dcf` is the varga factor, `div` the
/// division index (0-based), `z` the rasi.
#[derive(Clone, Copy)]
enum Parivritti {
    /// Divisions counted straight around the zodiac from Aries.
    Cyclic,
    /// Cyclic, but the division order runs backward within even signs.
    EvenReverse,
    /// Odd signs count up from Aries, even signs count down from Pisces.
    Alternate,
}

/// Returns `(varga sign, reversed)`; `reversed` is true when the division was
/// counted backward (even signs of Even-Reverse / Alternate), so the degree is
/// reckoned from the end of the sign.
fn parivritti_sign(z: usize, div: usize, dcf: usize, kind: Parivritti) -> (usize, bool) {
    match kind {
        Parivritti::Cyclic => ((dcf * z + div) % 12, false),
        Parivritti::EvenReverse => {
            if z % 2 == 0 {
                ((dcf * z + div) % 12, false)
            } else {
                ((dcf * z + (dcf - 1 - div)) % 12, true)
            }
        }
        Parivritti::Alternate => {
            if z % 2 == 0 {
                ((dcf * (z / 2) + div) % 12, false)
            } else {
                let s = (11 - (dcf * ((z - 1) / 2) + div) as isize).rem_euclid(12) as usize;
                (s, true)
            }
        }
    }
}

/// Resolve `(varga sign, reversed)` for a `method`, where method 1 is the varga's
/// own traditional mapping (`std`, forward) and 2/3/4 are the shared parivritti
/// families. Vargas with extra methods (e.g. D3's Jagannatha) handle those apart.
fn trio_sign(z: usize, div: usize, dcf: usize, method: u8, std: usize) -> (usize, bool) {
    match method {
        2 => parivritti_sign(z, div, dcf, Parivritti::Cyclic),
        3 => parivritti_sign(z, div, dcf, Parivritti::EvenReverse),
        4 => parivritti_sign(z, div, dcf, Parivritti::Alternate),
        _ => (std, false),
    }
}

/// D7 / D10 traditional Parasara with even-sign direction variants (Chugh/PVR
/// PyJHora). Odd signs count forward from the sign; even signs use the varga's
/// even-start offset (7th=6 for D7, 9th=8 for D10) with method 1 = forward,
/// 2/3 = the two reverse variants (degree reckoned from the sign's end). Method
/// 4 = Parivritti (Ojha). Returns `(sign, reversed)`.
fn parasara_d7_d10(z: usize, div: usize, dcf: usize, method: u8) -> (usize, bool) {
    // Parivritti (Ojha) is the last method for each: D7 method 4, D10 method 5.
    let parivritti_method = if dcf == 10 { 5 } else { 4 };
    if method == parivritti_method {
        return parivritti_sign(z, div, dcf, Parivritti::Cyclic);
    }
    if z % 2 == 0 {
        return ((z + div) % 12, false); // odd sign: from the sign, forward
    }
    let (z, div) = (z as isize, div as isize);
    let (sign, reversed) = match (dcf, method) {
        (7, 2) => (z - div - 6, true),  // even from 7th, reverse
        (7, 3) => (z - div, true),      // even reverse, ending at the 7th
        (7, _) => (z + div + 6, false), // method 1: even from 7th, forward
        (10, 2) => (z - div - 4, true), // even from 9th, reverse
        (10, 3) => (z - div - 7, true), // even, go reverse & end in the 9th
        (10, 4) => (z - div - 8, true), // even, from the reverse 9th & go reverse
        (_, _) => (z + div + 8, false), // method 1: even from 9th, forward
    };
    (sign.rem_euclid(12) as usize, reversed)
}

/// Equal-width varga where each division steps one sign forward from a starting
/// sign — the shared pattern for D9, D16, D20, D24, D27, D40, D45.
/// `method` selects the traditional mapping (1) or a parivritti family.
fn cyclic(total_min: f64, count: usize, start: usize, z: usize, method: u8) -> (usize, f64) {
    let width = 1800.0 / count as f64; // 30° * 60'
    let part = ((total_min / width).floor() as usize).min(count - 1);
    let (sign, reversed) = trio_sign(z, part, count, method, (start + part) % 12);
    (sign, amsa_deg(total_min, width, part, reversed))
}

/// Equal-width varga counted from `start`, with the parts of even signs taken
/// in reverse (JHora's "even sign reversal" option for D16 and D27).
fn even_reversed(total_min: f64, count: usize, start: usize, z: usize) -> (usize, f64) {
    let width = 1800.0 / count as f64;
    let part = ((total_min / width).floor() as usize).min(count - 1);
    let even = z % 2 == 1;
    let k = if even { count - 1 - part } else { part };
    ((start + k) % 12, amsa_deg(total_min, width, part, even))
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
    let band = table
        .iter()
        .find(|b| deg_in_sign < b.1)
        .unwrap_or(&table[4]);
    let frac = (deg_in_sign - band.0) / (band.1 - band.0);
    (band.2, frac * 30.0)
}

/// JHora's Kashinatha-family hora table: for a sign, one of its lord's two
/// signs — row 0 the "lunar-half" sign (Ar, Ta, Ge, Cn, Sg, Cp), row 1 the
/// "solar-half" one (Sc, Li, Vi, Le, Pi, Aq). Without the SJC modification
/// Cancer and Leo keep themselves.
fn kashinatha_hora(sign: usize, solar: bool, sjc: bool) -> usize {
    const ROW0: [usize; 12] = [0, 1, 2, 3, 3, 2, 1, 0, 8, 9, 9, 8];
    const ROW1: [usize; 12] = [7, 6, 5, 4, 4, 5, 6, 7, 11, 10, 10, 11];
    if !sjc && (sign == 3 || sign == 4) {
        return sign;
    }
    if solar {
        ROW1[sign]
    } else {
        ROW0[sign]
    }
}

/// Kalachakra navamsa mapping for apasavya blocks (JHora).
const KALACHAKRA_APASAVYA: [usize; 12] = [7, 6, 5, 3, 4, 2, 1, 0, 11, 10, 9, 8];

/// Progress through a part as a 0–30° amsa degree.
fn part_degree(x: f64) -> f64 {
    (x - x.floor()) * 30.0
}

/// The 151 boundaries (in 1/504°, so 30° = 15120) of the non-uniform
/// Nadyamsa: every internal division point of the Shodasavarga within a sign
/// (JHora's Chandra Kala Nadi table).
fn nadyamsa_boundaries() -> Vec<u32> {
    let mut b = vec![0u32, 15120];
    for d in [2u32, 3, 4, 7, 9, 10, 12, 16, 20, 24, 27, 30, 40, 45, 60] {
        for k in 1..d {
            b.push(15120 * k / d);
        }
    }
    b.sort_unstable();
    b.dedup();
    b
}

/// Compute a body's placement in a divisional chart from its sidereal
/// ecliptic longitude (degrees).
/// The three Drekkana (D3) sign, for the drekkana `d` (0/1/2) of rasi `z`, under
/// the given `method` (JHora's Drekkana options; 1 = Standard Parasara default).
/// See the D3 methods table (from PVR Rao's PyJHora).
fn drekkana_sign(z: usize, d: usize, method: u8) -> (usize, bool) {
    match method {
        // JHora's Drekkana order: 2 Parivritti-traya, 3 Somanatha, 4 Jagannatha,
        // 5 Uma-Shambhu; 1 (default) = Standard Parasara (same / 5th / 9th trines).
        2 => parivritti_sign(z, d, 3, Parivritti::Cyclic),
        3 => parivritti_sign(z, d, 3, Parivritti::Alternate),
        4 => {
            // Jagannatha: element trine from its movable sign.
            const BASE: [[usize; 3]; 4] = [[0, 4, 8], [9, 1, 5], [6, 10, 2], [3, 7, 11]];
            (BASE[z % 4][d], false)
        }
        5 => parivritti_sign(z, d, 3, Parivritti::EvenReverse),
        _ => ((z + 4 * d) % 12, false),
    }
}

/// `method` selects an alternate calculation where one exists (currently only
/// D3); pass `1` for the standard/default method of every varga.
pub fn varga_position(sidereal_longitude: f64, varga: Varga, method: u8) -> VargaPosition {
    varga_position_with(sidereal_longitude, varga, method, VargaOptions::default())
}

/// JHora's divisional-longitude preferences.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VargaOptions {
    /// The standard (unequal) D-30's degree maps each 1° of the rasi onto 30°,
    /// as JHora does by default; otherwise it is the progress through the
    /// trimsamsa band.
    pub d30_one_degree: bool,
}

impl Default for VargaOptions {
    fn default() -> Self {
        VargaOptions {
            d30_one_degree: true,
        }
    }
}

/// [`varga_position`] under the given preferences.
pub fn varga_position_with(
    sidereal_longitude: f64,
    varga: Varga,
    method: u8,
    opts: VargaOptions,
) -> VargaPosition {
    let long = normalize_degrees(sidereal_longitude);
    let z = ((long / 30.0) as usize).min(11);
    let rem = long - 30.0 * z as f64; // degrees into the sign, [0, 30)
    let total_min = rem * 60.0;

    let (sign_index, degree_in_sign) = match varga {
        Varga::D1 => (z, rem),
        Varga::D2 => {
            // (1st-hora sign, 2nd-hora sign) per rasi — Raman's Hora (PyJHora).
            const HORA_RAMAN: [(usize, usize); 12] = [
                (7, 9),
                (1, 11),
                (5, 0),
                (3, 6),
                (4, 2),
                (2, 3),
                (6, 4),
                (0, 5),
                (11, 1),
                (9, 7),
                (10, 8),
                (8, 10),
            ];
            let width = 900.0; // 15°
            let div = ((total_min / width).floor() as usize).min(1);
            let (sign, reversed) = match method {
                2 => parivritti_sign(z, div, 2, Parivritti::EvenReverse), // Uma-Shambhu
                3 => parivritti_sign(z, div, 2, Parivritti::Cyclic),      // Parivritti-dwaya
                4 => parivritti_sign(z, div, 2, Parivritti::Alternate),   // Somanatha
                5 => {
                    let (h1, h2) = HORA_RAMAN[z];
                    (if div == 0 { h1 } else { h2 }, false)
                }
                // JHora's further horas. `odd_first`: the sign is odd and this
                // is its first half, or even and its second.
                6 => {
                    // Jagannatha: the day (Sun) or night (Moon) sign of each
                    // 1st/7th pair.
                    const MOON: [usize; 12] = [0, 1, 2, 3, 10, 11, 0, 1, 2, 3, 10, 11];
                    const SUN: [usize; 12] = [6, 7, 8, 9, 4, 5, 6, 7, 8, 9, 4, 5];
                    let sun = if z % 2 == 0 { div == 0 } else { div == 1 };
                    (if sun { SUN[z] } else { MOON[z] }, false)
                }
                7 => ((z + 6 * div) % 12, false), // Samasaptaka: the sign, then its 7th
                8 => ((z + 2 * div) % 12, false), // Mandooka: the sign, then its 3rd
                9 => (kashinatha_hora(z, z % 2 == div, true), false), // Kashinatha
                10 => ((z + 10 * div) % 12, false), // Labha Mandooka: the sign, then its 11th
                11 => {
                    // Raman (SJC modified)
                    let s = if div == 1 { (z + 10) % 12 } else { z };
                    (kashinatha_hora(s, z % 2 == div, true), false)
                }
                12 | 13 => {
                    // Niranjan (13: SJC modified)
                    let s = if z % 2 == 1 { (z + 11) % 12 } else { z };
                    let x = (s + if div == 1 { 7 } else { 2 }) % 12;
                    (kashinatha_hora(x, z % 2 == div, method == 13), false)
                }
                // 1: Traditional Parasara — Sun's hora is Leo, Moon's is Cancer.
                _ => {
                    let is_sun_hora = if z % 2 == 0 { div == 0 } else { div == 1 };
                    (if is_sun_hora { 4 } else { 3 }, false)
                }
            };
            (sign, amsa_deg(total_min, width, div, reversed))
        }
        Varga::D3 => {
            let width = 600.0; // 10°
            let div = ((total_min / width).floor() as usize).min(2);
            let (sign, reversed) = drekkana_sign(z, div, method);
            (sign, amsa_deg(total_min, width, div, reversed))
        }
        Varga::D4 => {
            let width = 450.0; // 7°30'
            let part = ((total_min / width).floor() as usize).min(3);
            // The four parts land in the kendras (1st, 4th, 7th, 10th).
            let std = (z + 3 * part) % 12;
            let (sign, reversed) = trio_sign(z, part, 4, method, std);
            (sign, amsa_deg(total_min, width, part, reversed))
        }
        // D7/D10: odd signs count forward from the sign; even signs have
        // traditional forward/reverse variants (2/3) plus Parivritti (Ojha).
        Varga::D7 => {
            let width = 1800.0 / 7.0;
            let div = ((total_min / width).floor() as usize).min(6);
            let (sign, reversed) = parasara_d7_d10(z, div, 7, method);
            (sign, amsa_deg(total_min, width, div, reversed))
        }
        Varga::D9 => match method {
            // Kalachakra navamsa: apasavya 40° blocks remap the sign.
            3 => {
                let n = long * 0.3;
                let mut sign = n.floor() as usize % 12;
                if (long / 40.0).floor() as usize % 2 == 1 {
                    sign = KALACHAKRA_APASAVYA[sign];
                }
                (sign, part_degree(n))
            }
            // Krishna Mishra (4) and its uniform variant (5): from the sign,
            // its 9th or its 5th by nature; odd signs count forward, even back
            // (the uniform variant first moving the start eight signs on).
            4 | 5 => {
                let n = rem * 0.3;
                let k = n.floor() as isize;
                let mut start = (z + [0, 8, 4][z % 3]) % 12;
                let even = z % 2 == 1;
                if even && method == 5 {
                    start = (start + 8) % 12;
                }
                let sign = (start as isize + if even { -k } else { k }).rem_euclid(12) as usize;
                (sign, part_degree(n))
            }
            _ => cyclic(
                total_min,
                9,
                element_start(z, z, (z + 8) % 12, (z + 4) % 12),
                z,
                method,
            ),
        },
        Varga::D10 => {
            let width = 1800.0 / 10.0;
            let div = ((total_min / width).floor() as usize).min(9);
            let (sign, reversed) = parasara_d7_d10(z, div, 10, method);
            (sign, amsa_deg(total_min, width, div, reversed))
        }
        Varga::D12 => {
            let width = 150.0; // 2°30'
            let div = ((total_min / width).floor() as usize).min(11);
            // 1 traditional (from sign); 2 even-sign reversal; 3 Parivritti (Ojha).
            let (sign, reversed) = match method {
                3 => parivritti_sign(z, div, 12, Parivritti::Cyclic),
                2 if z % 2 == 1 => ((z as isize - div as isize).rem_euclid(12) as usize, true),
                _ => ((z + div) % 12, false),
            };
            (sign, amsa_deg(total_min, width, div, reversed))
        }
        Varga::D16 if method == 3 => even_reversed(total_min, 16, element_start(z, 0, 4, 8), z),
        Varga::D16 => cyclic(total_min, 16, element_start(z, 0, 4, 8), z, method),
        Varga::D20 => cyclic(total_min, 20, element_start(z, 0, 8, 4), z, method),
        Varga::D24 => {
            let width = 75.0; // 1°15'
            let div = ((total_min / width).floor() as usize).min(23);
            // Siddhamsa: odd signs always Leo→ (4+l). Even signs: 1 traditional
            // Cancer→ (3+l), 2 even-reversal Cancer← (3-l), 3 double-reversal
            // Leo→ (4+l, same as odd).
            let (sign, reversed) = if z % 2 == 0 {
                ((4 + div) % 12, false)
            } else {
                match method {
                    2 => ((3 - div as isize).rem_euclid(12) as usize, true),
                    3 => ((4 + div) % 12, false),
                    _ => ((3 + div) % 12, false),
                }
            };
            (sign, amsa_deg(total_min, width, div, reversed))
        }
        Varga::D27 if method == 3 => even_reversed(total_min, 27, [0, 3, 6, 9][z % 4], z),
        Varga::D27 => cyclic(total_min, 27, [0, 3, 6, 9][z % 4], z, method),
        Varga::D30 => match method {
            // Cyclical (Varanasi) Trimshamsha: thirty equal 1° parts, counted
            // zodiacally from Aries for odd rasis and from Libra for even ones.
            2 => {
                let width = 60.0; // 1°
                let div = ((total_min / width).floor() as usize).min(29);
                let start = if z % 2 == 0 { 0 } else { 6 };
                ((start + div) % 12, amsa_deg(total_min, width, div, false))
            }
            // Shashtyamsa-like: thirty 1° parts counted from the sign itself.
            3 => ((z + rem.floor() as usize) % 12, part_degree(rem)),
            _ => {
                let (sign, banded) = trimsamsa(z, rem);
                (
                    sign,
                    if opts.d30_one_degree {
                        part_degree(rem)
                    } else {
                        banded
                    },
                )
            }
        },
        Varga::D40 => cyclic(total_min, 40, odd_even_start(z, 0, 6), z, method),
        Varga::D45 => cyclic(total_min, 45, element_start(z, 0, 4, 8), z, method),
        Varga::D60 => {
            let width = 30.0; // 0°30'
            let div = ((total_min / width).floor() as usize).min(59);
            // 1 traditional (from sign); 2 Parivritti (Ojha, from Aries);
            // 3 even-sign reversal (from sign); 4 even reversal from Aries
            // (Somanatha / parivritti-alternate).
            let (sign, reversed) = match method {
                2 => parivritti_sign(z, div, 60, Parivritti::Cyclic),
                4 => parivritti_sign(z, div, 60, Parivritti::Alternate),
                3 if z % 2 == 1 => ((z as isize - div as isize).rem_euclid(12) as usize, true),
                _ => ((z + div) % 12, false),
            };
            (sign, amsa_deg(total_min, width, div, reversed))
        }
        Varga::D5 => match method {
            // Parivritti: 6° parts counted from Aries through the zodiac.
            2 => ((long / 6.0).floor() as usize % 12, part_degree(long / 6.0)),
            // Standard: five 6° bands ruled like the trimsamsa — odd signs
            // Ar Aq Sg Ge Li, even signs (counted from the end) Sc Cp Pi Vi Ta.
            _ => {
                let even = z % 2 == 1;
                let d = if even { 30.0 - rem } else { rem };
                let band = if d < 6.0 {
                    0
                } else if d <= 12.0 {
                    1
                } else if d <= 18.0 {
                    2
                } else if d <= 24.0 {
                    3
                } else {
                    4
                };
                const ODD: [usize; 5] = [0, 10, 8, 2, 6];
                const EVEN: [usize; 5] = [7, 9, 11, 5, 1];
                let sign = if even { EVEN[band] } else { ODD[band] };
                (sign, part_degree(d / 6.0))
            }
        },
        Varga::D6 => ((long / 5.0).floor() as usize % 12, part_degree(long / 5.0)),
        Varga::D8 => {
            let x = rem * 8.0 / 30.0;
            match method {
                // Raman's (tattva-based): from Aries, Leo or Sagittarius by nature.
                2 => (([0, 4, 8][z % 3] + x.floor() as usize) % 12, part_degree(x)),
                _ => ((long * 8.0 / 30.0).floor() as usize % 12, part_degree(x)),
            }
        }
        Varga::D11 => {
            let x = rem * 11.0 / 30.0;
            let k = x.floor() as usize;
            match method {
                // Raman's Ekadasamsa: anti-zodiacal from the sign's 12th.
                2 => ((z + 11 - k) % 12, part_degree(x)),
                // Rath's Rudramsa.
                _ => ((k + 24 - z) % 12, part_degree(x)),
            }
        }
        Varga::D81 => {
            // The navamsa of the navamsa; Kalachakra (2) remaps apasavya blocks
            // and mirrors the degree within them, at both steps.
            let kalachakra = method == 2;
            let n = (long * 0.3).floor();
            let mut s9 = n as usize % 12;
            let mut x = (long - n * 10.0 / 3.0) * 9.0;
            if kalachakra && (long / 40.0).floor() as usize % 2 == 1 {
                x = 30.0 - x;
                s9 = KALACHAKRA_APASAVYA[s9];
            }
            let lon9 = s9 as f64 * 30.0 + x;
            let m = lon9 * 0.3;
            let mut sign = m.floor() as usize % 12;
            if kalachakra && (lon9 / 40.0).floor() as usize % 2 == 1 {
                sign = KALACHAKRA_APASAVYA[sign];
            }
            (sign, part_degree(m))
        }
        Varga::D108 => {
            let x = rem * 3.6;
            let k = x.floor() as usize;
            match method {
                // 2: counted from the sign itself.
                2 => ((z + k) % 12, part_degree(x)),
                // JHora's default: counted from the navamsa sign.
                _ => (((long * 0.3).floor() as usize + k) % 12, part_degree(x)),
            }
        }
        Varga::D144 => {
            // The D12 of the D12.
            let x = rem * 4.8;
            let d12 = (z + (rem / 2.5).floor() as usize) % 12;
            ((d12 + x.floor() as usize) % 12, part_degree(x))
        }
        Varga::D150 => {
            // Nadyamsa: the nadi index counted from the sign. 1: JHora's
            // non-uniform Chandra Kala Nadi; 2: uniform 12' parts.
            let (index, degree) = if method == 2 {
                let x = rem * 5.0;
                ((x.floor() as usize).min(149), part_degree(x))
            } else {
                let b = nadyamsa_boundaries();
                let u = rem * 504.0;
                let i = b
                    .iter()
                    .filter(|&&p| p as f64 <= u)
                    .count()
                    .saturating_sub(1)
                    .min(149);
                // JHora's divisional longitude is 150 × the rasi longitude,
                // whichever division picks the sign.
                (i, part_degree(rem * 5.0))
            };
            ((z + index) % 12, degree)
        }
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

    #[test]
    fn d30_degree_preference() {
        // Aries 7.25°: the 5°–10° band (Aquarius). JHora maps each rasi degree
        // to 30° (7.5°); the band-scaled degree is 13.5°.
        let one = varga_position(7.25, Varga::D30, 1);
        assert_eq!(one.rashi, Rashi::Kumbha);
        assert!((one.degree_in_sign - 7.5).abs() < 1e-9);
        let banded = varga_position_with(
            7.25,
            Varga::D30,
            1,
            VargaOptions {
                d30_one_degree: false,
            },
        );
        assert!((banded.degree_in_sign - 13.5).abs() < 1e-9);
    }

    #[test]
    fn jhora_extra_horas() {
        // Samasaptaka / Mandooka / Labha Mandooka: second half → 7th / 3rd / 11th.
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 20.0), Varga::D2, 7),
            Rashi::Vrishchika
        );
        assert_eq!(sign_m(at(Rashi::Mesha, 20.0), Varga::D2, 8), Rashi::Mithuna);
        assert_eq!(sign_m(at(Rashi::Mesha, 20.0), Varga::D2, 10), Rashi::Kumbha);
        assert_eq!(sign_m(at(Rashi::Mesha, 5.0), Varga::D2, 10), Rashi::Mesha);
        // Jagannatha: Aries' Sun half → Libra, its Moon half → Aries.
        assert_eq!(sign_m(at(Rashi::Mesha, 5.0), Varga::D2, 6), Rashi::Tula);
        assert_eq!(sign_m(at(Rashi::Mesha, 20.0), Varga::D2, 6), Rashi::Mesha);
        // Raman SJC differs from Raman only where Cancer/Leo were kept.
        for d in [5.0, 20.0] {
            for r in Rashi::ALL {
                let (a, b) = (
                    sign_m(at(r, d), Varga::D2, 5),
                    sign_m(at(r, d), Varga::D2, 11),
                );
                if a != Rashi::Karka && a != Rashi::Simha {
                    assert_eq!(a, b, "{r:?} {d}");
                }
            }
        }
    }

    #[test]
    fn jhora_navamsa_variants() {
        // Kalachakra: Taurus 15° lies in an apasavya 40° block → Taurus remaps to Libra.
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 15.0), Varga::D9, 1),
            Rashi::Vrishabha
        );
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 15.0), Varga::D9, 3),
            Rashi::Tula
        );
        assert_eq!(sign_m(at(Rashi::Mesha, 15.0), Varga::D9, 3), Rashi::Simha);
        // Krishna Mishra: fixed Taurus starts at its 9th (Cp), counts back → Virgo;
        // the uniform variant first moves eight on (Vi) → Taurus.
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 15.0), Varga::D9, 4),
            Rashi::Kanya
        );
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 15.0), Varga::D9, 5),
            Rashi::Vrishabha
        );
        assert_eq!(sign_m(at(Rashi::Mesha, 15.0), Varga::D9, 4), Rashi::Simha);
    }

    #[test]
    fn jhora_reversals_and_d30() {
        // D16 / D27 even-sign reversal: the first part takes the last sign.
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 1.0), Varga::D16, 3),
            Rashi::Vrishchika
        );
        assert_eq!(sign_m(at(Rashi::Mesha, 1.0), Varga::D16, 3), Rashi::Mesha);
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 0.5), Varga::D27, 3),
            Rashi::Kanya
        );
        // D30 Shashtyamsa-like: whole degrees from the sign.
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 7.5), Varga::D30, 3),
            Rashi::Dhanu
        );
        // D30 cyclical = JHora's Parivritti (floor of longitude, mod 12).
        for lon in [3.2, 47.9, 100.1, 222.0, 359.5] {
            assert_eq!(sign_m(lon, Varga::D30, 2).index(), lon as usize % 12);
        }
    }

    #[test]
    fn jhora_extra_vargas() {
        let tau7 = at(Rashi::Vrishabha, 7.0);
        assert_eq!(sign_m(at(Rashi::Mesha, 7.0), Varga::D5, 1), Rashi::Kumbha);
        assert_eq!(sign_m(tau7, Varga::D5, 1), Rashi::Kanya);
        assert_eq!(sign_m(tau7, Varga::D5, 2), Rashi::Tula);
        assert_eq!(sign(tau7, Varga::D6), Rashi::Vrishchika);
        assert_eq!(sign_m(tau7, Varga::D8, 1), Rashi::Makara);
        assert_eq!(sign_m(tau7, Varga::D8, 2), Rashi::Kanya);
        assert_eq!(sign_m(tau7, Varga::D11, 1), Rashi::Vrishabha);
        assert_eq!(sign_m(tau7, Varga::D11, 2), Rashi::Kumbha);
        // D81 = navamsa of the navamsa: Aries 1° → D9 Aries 9° → Gemini.
        assert_eq!(sign(at(Rashi::Mesha, 1.0), Varga::D81), Rashi::Mithuna);
        // D108 from the navamsa (default) vs from the sign.
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 1.0), Varga::D108, 1),
            Rashi::Mesha
        );
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 1.0), Varga::D108, 2),
            Rashi::Simha
        );
        // D144 = D12 of the D12: Aries 3° → D12 Taurus, 14th part → Cancer.
        assert_eq!(sign(at(Rashi::Mesha, 3.0), Varga::D144), Rashi::Karka);
        // D150: uniform 12′ parts vs JHora's Chandra Kala Nadi (first nadi 0–0.5°).
        assert_eq!(sign_m(0.3, Varga::D150, 2), Rashi::Vrishabha);
        assert_eq!(sign_m(0.3, Varga::D150, 1), Rashi::Mesha);
        assert_eq!(sign_m(0.6, Varga::D150, 1), Rashi::Vrishabha);
        assert_eq!(nadyamsa_boundaries().len(), 151);
        // Every varga keeps its amsa degree within the sign.
        for v in Varga::ALL {
            for m in 1..=13 {
                for lon in [0.0, 13.37, 179.99, 359.999] {
                    let d = varga_position(lon, v, m).degree_in_sign;
                    assert!((0.0..=30.0).contains(&d), "{v:?} m{m} {lon}: {d}");
                }
            }
        }
    }

    // Drekkana methods in JHora order: 1 Standard Parasara, 2 Parivritti-traya
    // (cyclic), 3 Somanatha (alternate), 4 Jagannatha, 5 Uma-Shambhu (even-rev).
    #[test]
    fn drekkana_methods() {
        // 1 Standard Parasara: same / 5th / 9th (trine).
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 3.0), Varga::D3, 1),
            Rashi::Vrishabha
        );
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 15.0), Varga::D3, 1),
            Rashi::Kanya
        );
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 25.0), Varga::D3, 1),
            Rashi::Makara
        );
        // 2 Parivritti-traya (cyclic): (3r+d) → Cn, Le, Vi.
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 3.0), Varga::D3, 2),
            Rashi::Karka
        );
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 25.0), Varga::D3, 2),
            Rashi::Kanya
        );
        // 3 Somanatha (alternate): even sign counts down from Pisces → Pi, Aq, Cp;
        // odd sign Aries counts up → Ar, Ta, Ge.
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 3.0), Varga::D3, 3),
            Rashi::Meena
        );
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 25.0), Varga::D3, 3),
            Rashi::Makara
        );
        assert_eq!(sign_m(at(Rashi::Mesha, 3.0), Varga::D3, 3), Rashi::Mesha);
        assert_eq!(sign_m(at(Rashi::Mesha, 25.0), Varga::D3, 3), Rashi::Mithuna);
        // 4 Jagannatha: earth sign Taurus → Cp, Ta, Vi (from movable Capricorn).
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 3.0), Varga::D3, 4),
            Rashi::Makara
        );
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 15.0), Varga::D3, 4),
            Rashi::Vrishabha
        );
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 25.0), Varga::D3, 4),
            Rashi::Kanya
        );
        // 5 Uma-Shambhu (even-reverse): even sign reverses div order → Vi, Le, Cn.
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 3.0), Varga::D3, 5),
            Rashi::Kanya
        );
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 25.0), Varga::D3, 5),
            Rashi::Karka
        );
    }

    // D7/D10/D12/D60 traditional even-reversal variants: method 1 must be
    // identical to the plain default, and even signs must move under method 2.
    #[test]
    fn traditional_even_reversal_variants() {
        // Method 1 is identical to the plain default for these vargas.
        for v in [Varga::D7, Varga::D10, Varga::D12, Varga::D60] {
            for (r, d) in [
                (Rashi::Mesha, 3.0),
                (Rashi::Vrishabha, 7.0),
                (Rashi::Mithuna, 20.0),
                (Rashi::Vrishabha, 25.0),
            ] {
                assert_eq!(sign_m(at(r, d), v, 1), sign(at(r, d), v), "{v:?} method 1");
            }
        }
        // Odd signs are unaffected by the even-reversal variants.
        assert_eq!(
            sign_m(at(Rashi::Mesha, 7.0), Varga::D10, 2),
            sign_m(at(Rashi::Mesha, 7.0), Varga::D10, 1)
        );
        // D10 Taurus at 7° (div 2): m1 = 1+2+8 = 11 (Pi); m2 = 1-2-4 = 7 (Sc).
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 7.0), Varga::D10, 1),
            Rashi::Meena
        );
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 7.0), Varga::D10, 2),
            Rashi::Vrishchika
        );
    }

    // Reverse methods reckon the divisional degree from the end of the sign, so
    // the reversed degree = 30 − the forward degree (JHora's default behavior).
    #[test]
    fn reverse_methods_invert_degree() {
        // D10 even sign (Taurus) at 7° → div 2, forward degree 10°; method 2
        // (reverse) gives 20°, so the two sum to 30.
        let lon = at(Rashi::Vrishabha, 7.0);
        let fwd = varga_position(lon, Varga::D10, 1).degree_in_sign;
        let rev = varga_position(lon, Varga::D10, 2).degree_in_sign;
        assert!(
            (fwd + rev - 30.0).abs() < 1e-6,
            "fwd {fwd} + rev {rev} ≈ 30"
        );
        // Odd sign (Aries) is forward under both → degree unchanged.
        let a = at(Rashi::Mesha, 7.0);
        assert_eq!(
            varga_position(a, Varga::D10, 1).degree_in_sign,
            varga_position(a, Varga::D10, 2).degree_in_sign
        );
    }

    #[test]
    fn dasamsa_go_reverse_end_in_ninth() {
        // JHora's D10 variant "even: go reverse & end in the 9th" (method 3).
        // Taurus 4° (even) → traditional Aquarius 10°; method 3 Virgo 20° (sign
        // z-div-7, degree inverted). Odd signs are unchanged by the reshuffle.
        let lon = at(Rashi::Vrishabha, 4.0);
        assert_eq!(sign_m(lon, Varga::D10, 1), Rashi::Kumbha);
        assert_eq!(sign_m(lon, Varga::D10, 3), Rashi::Kanya);
        assert!((varga_position(lon, Varga::D10, 3).degree_in_sign - 20.0).abs() < 1e-6);
        let odd = at(Rashi::Mesha, 4.0);
        assert_eq!(sign_m(odd, Varga::D10, 3), sign_m(odd, Varga::D10, 1));
        // Method 5 is now Parivritti (Ojha).
        assert_eq!(
            sign_m(lon, Varga::D10, 5),
            varga_position(lon, Varga::D10, 5).rashi
        );
    }

    // D2 Hora methods (PyJHora).
    #[test]
    fn hora_d2_variants() {
        // Method 1 = traditional Cn-Le (unchanged default).
        for (r, d) in [
            (Rashi::Mesha, 3.0),
            (Rashi::Mesha, 20.0),
            (Rashi::Vrishabha, 20.0),
        ] {
            assert_eq!(sign_m(at(r, d), Varga::D2, 1), sign(at(r, d), Varga::D2));
        }
        // Traditional: Aries (odd) 1st hora → Leo (Sun), 2nd → Cancer (Moon).
        assert_eq!(sign_m(at(Rashi::Mesha, 3.0), Varga::D2, 1), Rashi::Simha);
        assert_eq!(sign_m(at(Rashi::Mesha, 20.0), Varga::D2, 1), Rashi::Karka);
        // Parivritti-dwaya (cyclic): Aries → Ar, Ta.
        assert_eq!(sign_m(at(Rashi::Mesha, 3.0), Varga::D2, 3), Rashi::Mesha);
        assert_eq!(
            sign_m(at(Rashi::Mesha, 20.0), Varga::D2, 3),
            Rashi::Vrishabha
        );
        // Raman: Aries → (Scorpio, Capricorn).
        assert_eq!(
            sign_m(at(Rashi::Mesha, 3.0), Varga::D2, 5),
            Rashi::Vrishchika
        );
        assert_eq!(sign_m(at(Rashi::Mesha, 20.0), Varga::D2, 5), Rashi::Makara);
    }

    // D24 Siddhamsa variants (JHora: Odd Le→, Even Cn→ / Cn← / Le→).
    #[test]
    fn siddhamsa_d24_variants() {
        // Method 1 = our traditional default (unchanged).
        for (r, d) in [
            (Rashi::Mesha, 3.0),
            (Rashi::Vrishabha, 3.0),
            (Rashi::Mithuna, 20.0),
        ] {
            assert_eq!(sign_m(at(r, d), Varga::D24, 1), sign(at(r, d), Varga::D24));
        }
        // Odd sign (Aries) is Leo-based and identical across the three methods.
        assert_eq!(
            sign_m(at(Rashi::Mesha, 3.0), Varga::D24, 2),
            sign_m(at(Rashi::Mesha, 3.0), Varga::D24, 1)
        );
        // Even sign Taurus at 3° (div 2): m1 Cn+2=Vi, m2 Cn-2=Ta, m3 Le+2=Li.
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 3.0), Varga::D24, 1),
            Rashi::Kanya
        );
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 3.0), Varga::D24, 2),
            Rashi::Vrishabha
        );
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 3.0), Varga::D24, 3),
            Rashi::Tula
        );
    }

    // D20 even-sign reversal (method 3). The sign mapping matches PyJHora's
    // parivritti_even_reverse; even signs are counted backward, so (like D10/
    // D24/D60) the degree is reckoned from the sign's end.
    #[test]
    fn vimsamsa_d20_even_reversal() {
        // Method 1 is unchanged from the plain default.
        for (r, d) in [
            (Rashi::Mesha, 3.0),
            (Rashi::Vrishabha, 7.0),
            (Rashi::Mithuna, 20.0),
        ] {
            assert_eq!(sign_m(at(r, d), Varga::D20, 1), sign(at(r, d), Varga::D20));
        }
        // Odd sign (Aries, div 0) counts forward: (20*0 + 0) % 12 = Aries.
        assert_eq!(sign_m(at(Rashi::Mesha, 1.0), Varga::D20, 3), Rashi::Mesha);
        // Even sign (Taurus, div 0) reverses: (20*1 + 19) % 12 = 3 = Cancer.
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 1.0), Varga::D20, 3),
            Rashi::Karka
        );
        // Differs from Parivritti cyclic (method 2): (20*1 + 0) % 12 = 8 = Sagittarius.
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 1.0), Varga::D20, 2),
            Rashi::Dhanu
        );
        // Even sign counts backward, so its degree is reckoned from the end:
        // the cyclic (forward) and reversal degrees sum to 30.
        let lon = at(Rashi::Vrishabha, 1.0);
        let fwd = varga_position(lon, Varga::D20, 2).degree_in_sign;
        let rev = varga_position(lon, Varga::D20, 3).degree_in_sign;
        assert!(
            (fwd + rev - 30.0).abs() < 1e-6,
            "fwd {fwd} + rev {rev} ≈ 30"
        );
    }

    // D60 even reversal from Aries (Somanatha, method 4), matching PyJHora's
    // parivritti_alternate: odd signs count up from Aries, even signs count down
    // from Pisces. Taurus 5°15' (div 10) separates all four D60 methods.
    #[test]
    fn shashtiamsa_d60_somanatha() {
        // Method 1 is unchanged from the plain default.
        for (r, d) in [
            (Rashi::Mesha, 3.0),
            (Rashi::Vrishabha, 5.25),
            (Rashi::Mithuna, 20.0),
        ] {
            assert_eq!(sign_m(at(r, d), Varga::D60, 1), sign(at(r, d), Varga::D60));
        }
        let ta = at(Rashi::Vrishabha, 5.25); // even sign, div 10
        assert_eq!(sign_m(ta, Varga::D60, 1), Rashi::Meena); // traditional (from sign)
        assert_eq!(sign_m(ta, Varga::D60, 2), Rashi::Kumbha); // Ojha cyclic (from Aries)
        assert_eq!(sign_m(ta, Varga::D60, 3), Rashi::Karka); // even reversal (from sign)
        assert_eq!(sign_m(ta, Varga::D60, 4), Rashi::Vrishabha); // even reversal (from Aries)
                                                                 // Even signs count backward, so the degree is reckoned from the sign's
                                                                 // end: the cyclic (forward) and Somanatha degrees sum to 30.
        let fwd = varga_position(ta, Varga::D60, 2).degree_in_sign;
        let rev = varga_position(ta, Varga::D60, 4).degree_in_sign;
        assert!(
            (fwd + rev - 30.0).abs() < 1e-6,
            "fwd {fwd} + rev {rev} ≈ 30"
        );
    }

    // A parivritti method for a cyclic varga (D9, dcf=9): cyclic = (9r+d)%12.
    #[test]
    fn cyclic_varga_parivritti() {
        // Taurus (r=1) navamsa div 0 → cyclic (9*1+0)%12 = 9 = Capricorn.
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 1.0), Varga::D9, 2),
            Rashi::Makara
        );
        // Method 1 (traditional) is unchanged from the plain default.
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 1.0), Varga::D9, 1),
            sign(at(Rashi::Vrishabha, 1.0), Varga::D9)
        );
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
        assert_eq!(
            sign(at(Rashi::Vrishchika, 19.0), Varga::D12),
            Rashi::Mithuna
        );
    }

    // VAIA Example 20 (D16): Gemini 11°→Taurus, Scorpio 19°→Gemini.
    #[test]
    fn d16_vaia_example_20() {
        assert_eq!(sign(at(Rashi::Mithuna, 11.0), Varga::D16), Rashi::Vrishabha);
        assert_eq!(
            sign(at(Rashi::Vrishchika, 19.0), Varga::D16),
            Rashi::Mithuna
        );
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
        assert_eq!(
            sign(at(Rashi::Vrishchika, 19.0), Varga::D27),
            Rashi::Mithuna
        );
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
        assert_eq!(
            sign(at(Rashi::Vrishabha, 3.0), Varga::D30),
            Rashi::Vrishabha
        );
        assert_eq!(sign(at(Rashi::Vrishabha, 8.0), Varga::D30), Rashi::Kanya);
        assert_eq!(sign(at(Rashi::Vrishabha, 15.0), Varga::D30), Rashi::Meena);
        assert_eq!(sign(at(Rashi::Vrishabha, 22.0), Varga::D30), Rashi::Makara);
        assert_eq!(
            sign(at(Rashi::Vrishabha, 27.0), Varga::D30),
            Rashi::Vrishchika
        );
    }

    // Cyclical (Varanasi) Trimshamsha (D30 method 2): 1° parts, odd rasis
    // count from Aries, even from Libra (Ranjan's part table).
    #[test]
    fn d30_cyclical_varanasi() {
        // Odd rasi (Aries): part 1 → Ari, part 7 → Lib, part 13 → Ari again
        // (wrapped), part 30 → Vir.
        assert_eq!(sign_m(at(Rashi::Mesha, 0.5), Varga::D30, 2), Rashi::Mesha);
        assert_eq!(sign_m(at(Rashi::Mesha, 6.5), Varga::D30, 2), Rashi::Tula);
        assert_eq!(sign_m(at(Rashi::Mesha, 12.5), Varga::D30, 2), Rashi::Mesha);
        assert_eq!(sign_m(at(Rashi::Mesha, 29.5), Varga::D30, 2), Rashi::Kanya);
        // Any odd rasi maps the same: Leo part 30 → Vir.
        assert_eq!(sign_m(at(Rashi::Simha, 29.5), Varga::D30, 2), Rashi::Kanya);
        // Even rasi (Taurus): part 1 → Lib, part 7 → Ari, part 24 → Vir,
        // part 30 → Pis.
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 0.5), Varga::D30, 2),
            Rashi::Tula
        );
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 6.5), Varga::D30, 2),
            Rashi::Mesha
        );
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 23.5), Varga::D30, 2),
            Rashi::Kanya
        );
        assert_eq!(
            sign_m(at(Rashi::Vrishabha, 29.5), Varga::D30, 2),
            Rashi::Meena
        );
        // Degree within the amsa scales the 1° part to a full sign: 0°30' into
        // a part lands at 15° of the varga sign.
        let vp = varga_position(at(Rashi::Mesha, 6.5), Varga::D30, 2);
        assert!((vp.degree_in_sign - 15.0).abs() < 1e-9);
        // Method 1 (default) still uses the unequal Parasara bands.
        assert_eq!(sign_m(at(Rashi::Mesha, 6.5), Varga::D30, 1), Rashi::Kumbha);
    }

    // VAIA Example 24 (D40): Gemini 11°→Gemini, Scorpio 19°→Scorpio.
    #[test]
    fn d40_vaia_example_24() {
        assert_eq!(sign(at(Rashi::Mithuna, 11.0), Varga::D40), Rashi::Mithuna);
        assert_eq!(
            sign(at(Rashi::Vrishchika, 19.0), Varga::D40),
            Rashi::Vrishchika
        );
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
        assert_eq!(
            sign(at(Rashi::Vrishchika, 12.0 + 58.0 / 60.0), Varga::D60),
            Rashi::Dhanu
        );
        assert_eq!(
            sign(at(Rashi::Mithuna, 20.0 + 40.0 / 60.0), Varga::D60),
            Rashi::Vrishchika
        );
    }

    #[test]
    fn synthetic_longitude_round_trips_to_same_sign() {
        let p = varga_position(at(Rashi::Vrishchika, 19.0), Varga::D9, 1);
        assert_eq!(Rashi::from_longitude(p.longitude()), p.rashi);
    }
}
