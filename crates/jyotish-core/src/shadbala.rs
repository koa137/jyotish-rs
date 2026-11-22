//! Shadbala (six-fold planetary strength) and Bhava bala (house strength), as
//! Jagannatha Hora computes them — each component, constant and table read from
//! JHora's own routine, so the numbers line up with its "Shadbala" view.
//!
//! All values are in virupas (60 to a rupa) unless named otherwise. The seven
//! planets run Sun..Saturn; the nodes have no Shadbala.
//!
//! JHora's choices worth knowing:
//! - Saptavargaja uses the compound relationship with the temporary part taken
//!   from the rasi chart for every varga; moolatrikona counts in the rasi only.
//! - Ayana bala reads declination off the classical table with a fixed 23°
//!   added to the sidereal longitude (not the chart's ayanamsa).
//! - Cheshta bala for Mars..Saturn uses B. V. Raman's epoch-1900 mean-motion
//!   tables; the Sun's and Moon's cheshta are shown but not added to the total.
//! - Yuddha (planetary war) bala is not applied.

use crate::aspect::drishti_virupas;
use crate::friendship::{compound_relationship, Relationship};
use crate::graha::Graha;
use crate::rashi::Rashi;

/// The seven planets that take Shadbala, Sun..Saturn.
pub const PLANETS: [Graha; 7] = [
    Graha::Sun,
    Graha::Moon,
    Graha::Mars,
    Graha::Mercury,
    Graha::Jupiter,
    Graha::Venus,
    Graha::Saturn,
];

/// Everything Shadbala needs about one chart.
#[derive(Debug, Clone)]
pub struct ShadbalaInput {
    /// Sidereal longitudes, Sun..Saturn.
    pub longitudes: [f64; 7],
    /// Sidereal longitude of the lagna.
    pub lagna: f64,
    /// Each planet's sign in the saptavarga, in this order: D1, D2, D3, D7, D9,
    /// D12, D30 (with the chart's chosen varga methods).
    pub saptavarga: [[Rashi; 7]; 7],
    /// The moment, as a Julian Day (UT).
    pub jd_ut: f64,
    /// The sunrise that began the jyotish day, the sunset after it, and the
    /// sunrise after that (Julian Days, UT).
    pub sunrise: f64,
    pub sunset: f64,
    pub next_sunrise: f64,
    /// Geographic longitude (east positive), to find the civil date of sunrise.
    pub geo_longitude: f64,
    /// The civil year of the moment (for the cheshta epoch tables).
    pub year: i32,
}

/// One planet's Shadbala, component by component.
#[derive(Debug, Clone, PartialEq)]
pub struct PlanetShadbala {
    pub graha: Graha,
    pub uchcha: f64,
    pub saptavargaja: f64,
    pub ojayugma: f64,
    pub kendradi: f64,
    pub drekkana: f64,
    /// Sthana bala: the five positional strengths above.
    pub sthana: f64,
    pub dig: f64,
    pub nathonnatha: f64,
    pub paksha: f64,
    pub tribhaga: f64,
    pub abda: f64,
    pub masa: f64,
    pub vara: f64,
    pub hora: f64,
    pub ayana: f64,
    pub yuddha: f64,
    /// Kala bala: the nine temporal strengths above.
    pub kala: f64,
    pub cheshta: f64,
    pub naisargika: f64,
    pub drik: f64,
    /// Total in virupas (the Sun's and Moon's cheshta excluded, as in JHora).
    pub total: f64,
    pub rupas: f64,
    /// Minimum rupas the planet needs (BPHS).
    pub required: f64,
    /// `rupas / required`, as a percentage.
    pub ratio: f64,
    pub ishta: f64,
    pub kashta: f64,
    /// Rashmis (rays), as JHora computes them: Uchcha and Cheshta rashmi
    /// 2·(bala/10 + 1), Subha their sum / 4, Asubha 8 − Subha.
    pub uchcha_rashmi: f64,
    pub cheshta_rashmi: f64,
    pub subha_rashmi: f64,
    pub asubha_rashmi: f64,
    /// Ishta and Kashta phala by Parasara's rashmi formula:
    /// 5·((Uchcha rashmi/2 − 1) + (Cheshta rashmi/2 − 1)), and 60 − that.
    pub ishta_parasara: f64,
    pub kashta_parasara: f64,
    /// Benefic for paksha/drik bala (the Moon and Mercury vary by chart).
    pub benefic: bool,
}

/// One house's Bhava bala.
#[derive(Debug, Clone, PartialEq)]
pub struct HouseBala {
    /// 1–12.
    pub house: u8,
    pub adhipati: f64,
    pub dig: f64,
    pub drishti: f64,
    pub total: f64,
    pub rupas: f64,
}

/// Fold an angle to its distance from 0°, `[0, 180]`.
fn fold(a: f64) -> f64 {
    let a = a.rem_euclid(360.0);
    if a > 180.0 {
        360.0 - a
    } else {
        a
    }
}

const DEBILITATION: [f64; 7] = [190.0, 213.0, 118.0, 345.0, 275.0, 177.0, 20.0];
/// Moolatrikona ranges in the rasi (sidereal longitude), JHora's table.
const MOOLATRIKONA: [(f64, f64); 7] = [
    (120.0, 140.0),
    (34.0, 50.0),
    (0.0, 12.0),
    (166.0, 170.0),
    (240.0, 250.0),
    (180.0, 195.0),
    (300.0, 320.0),
];
/// Where each planet's dig bala is zero, as an offset from the lagna.
const DIG_ZERO: [f64; 7] = [90.0, 270.0, 90.0, 180.0, 180.0, 270.0, 0.0];
const NAISARGIKA: [f64; 7] = [60.0, 51.43, 17.14, 25.7, 34.28, 42.85, 8.57];
const REQUIRED: [f64; 7] = [5.0, 6.0, 5.0, 7.0, 6.5, 5.5, 5.0];
/// Chaldean order, slowest first: Saturn, Jupiter, Mars, Sun, Venus, Mercury, Moon
/// (as indices into [`PLANETS`]).
const CHALDEAN: [usize; 7] = [6, 4, 2, 0, 5, 3, 1];

/// The benefic/malefic nature JHora uses for paksha and drik bala: Jupiter and
/// Venus benefic; Sun, Mars and Saturn malefic; the Moon benefic once 90° or
/// more from the Sun; Mercury by the planets it joins, opposes or is specially
/// aspected by (within 15°).
pub fn benefics(longitudes: &[f64; 7]) -> [bool; 7] {
    let moon = fold(longitudes[1] - longitudes[0]) >= 90.0;
    let flag = |p: usize| -> f64 {
        match p {
            0 | 2 | 6 => -1.0,
            1 => {
                if moon {
                    1.0
                } else {
                    -1.0
                }
            }
            _ => 1.0,
        }
    };
    let mercury = longitudes[3];
    let mut sum = 0.0;
    let mut associated = false;
    for p in [0, 1, 2, 4, 5, 6] {
        let d = (mercury - longitudes[p]).rem_euclid(360.0);
        if d <= 15.0 || d >= 345.0 {
            associated = true;
            sum += flag(p);
        }
        if (165.0..=195.0).contains(&d) {
            associated = true;
            sum += flag(p);
        }
        let special: &[f64] = match p {
            2 => &[90.0, 210.0],
            4 => &[120.0, 240.0],
            6 => &[60.0, 270.0],
            _ => &[],
        };
        for &c in special {
            if (d - c).abs() <= 15.0 {
                associated = true;
                sum += 0.75 * flag(p);
            }
        }
    }
    let mercury_benefic = sum >= 0.0 && (sum != 0.0 || !associated);
    [false, moon, false, mercury_benefic, true, true, false]
}

/// Saptavargaja bala: dignity in the seven vargas.
fn saptavargaja(p: usize, input: &ShadbalaInput) -> f64 {
    let mut d1_signs = [0usize; 9];
    for (q, s) in input.saptavarga.iter().enumerate() {
        d1_signs[q] = s[0].index();
    }
    let graha = PLANETS[p];
    let (mt_lo, mt_hi) = MOOLATRIKONA[p];
    let lon = input.longitudes[p];
    input.saptavarga[p]
        .iter()
        .enumerate()
        .map(|(v, sign)| {
            if v == 0 && (mt_lo..=mt_hi).contains(&lon) {
                return 45.0;
            }
            let lord = sign.lord();
            if lord == graha {
                return 30.0;
            }
            match compound_relationship(graha, lord, &d1_signs) {
                Relationship::BestFriend => 22.5,
                Relationship::Friend => 15.0,
                Relationship::Neutral => 7.5,
                Relationship::Enemy => 3.75,
                Relationship::WorstEnemy => 1.875,
            }
        })
        .sum()
}

/// Ayana bala from the declination of the sayana longitude (sidereal + 23°).
fn ayana(p: usize, lon: f64) -> f64 {
    const CUM: [f64; 6] = [0.0, 362.0, 703.0, 1002.0, 1238.0, 1388.0];
    const DIFF: [f64; 6] = [362.0, 341.0, 299.0, 236.0, 150.0, 52.0];
    const SIGN: [f64; 7] = [1.0, -1.0, 1.0, 1.0, 1.0, 1.0, -1.0];
    let x = (lon + 23.0).rem_euclid(360.0);
    let mut b = if x > 180.0 { 360.0 - x } else { x };
    if b > 90.0 {
        b = 180.0 - b;
    }
    let i = ((b / 15.0) as usize).min(5);
    let mut decl = (CUM[i] + (b - 15.0 * i as f64) * DIFF[i] / 15.0) / 60.0;
    if x >= 180.0 {
        decl = -decl;
    }
    decl *= SIGN[p];
    if p == 3 && decl < 0.0 {
        decl = -decl;
    }
    (decl + 24.0) * 1.25
}

/// Cheshta bala for Mars..Saturn from Raman's epoch-1900 mean-motion tables.
fn cheshta_planet(p: usize, true_lon: f64, days: f64, years: f64) -> f64 {
    let mean_sun = 257.4568 + 0.98560265 * days;
    let (sighra, mean) = match p {
        2 => (mean_sun, 270.22 + 0.524019 * days),
        3 => (164.0 + 4.092318 * days + 6.67 - 0.00133 * years, mean_sun),
        4 => (mean_sun, 220.04 + 0.083096 * days - 3.33 - 0.0067 * years),
        5 => (328.51 + 1.602146 * days - 5.0 - 0.001 * years, mean_sun),
        6 => (mean_sun, 236.74 + 0.033439 * days + 5.0 + 0.001 * years),
        _ => return 0.0,
    };
    fold(sighra.rem_euclid(360.0) - (mean.rem_euclid(360.0) + true_lon) * 0.5) / 3.0
}

/// The weekday lord (index into [`PLANETS`]) of day `n` of JHora's day count.
fn weekday_lord(n: i64) -> usize {
    ((n.rem_euclid(7) + 2) % 7) as usize
}

/// Shadbala for the seven planets.
pub fn shadbala(input: &ShadbalaInput) -> [PlanetShadbala; 7] {
    let lon = &input.longitudes;
    let lagna = input.lagna;
    let lagna_sign = Rashi::from_longitude(lagna).index();
    let ben = benefics(lon);
    let day = input.jd_ut < input.sunset;

    // Time lords. JHora's day count: the Julian Day Number of the civil date of
    // the governing sunrise, less 2038.
    let a = (input.sunrise + 0.5 + input.geo_longitude / 360.0).floor() as i64 - 2038;
    let vara = weekday_lord(a);
    let abda = weekday_lord(a / 360 * 360 + 1);
    let masa = weekday_lord(a / 30 * 30 + 1);
    let hours = ((input.jd_ut - input.sunrise) * 24.0).floor().max(0.0) as usize;
    let pos = CHALDEAN.iter().position(|&q| q == vara).unwrap();
    let hora = CHALDEAN[(pos + hours) % 7];
    let tribhaga = if day {
        let part = ((3.0 * (input.jd_ut - input.sunrise) / (input.sunset - input.sunrise))
            as usize)
            .min(2);
        [3, 0, 6][part]
    } else {
        let part = ((3.0 * (input.jd_ut - input.sunset) / (input.next_sunrise - input.sunset))
            as usize)
            .min(2);
        [1, 5, 2][part]
    };

    // Cheshta epoch: days since 1900-01-01 0h in Ujjain time (76° E).
    let days = input.jd_ut - 2_415_020.5 + 76.0 / 360.0;
    let years = (input.year - 1900) as f64;

    let elong = fold(lon[1] - lon[0]) / 3.0;
    let nathonnatha = fold(lagna - lon[0] + 90.0) / 3.0;

    let mut out: Vec<PlanetShadbala> = Vec::with_capacity(7);
    for p in 0..7 {
        let l = lon[p];
        let sv = &input.saptavarga[p];
        let uchcha = fold(l - DEBILITATION[p]) / 3.0;
        let saptavargaja = saptavargaja(p, input);
        let odd_kind = [0, 1, 0, 0, 0, 1, 0][p];
        let ojayugma = [sv[0], sv[4]]
            .iter()
            .filter(|s| s.index() % 2 == odd_kind)
            .count() as f64
            * 15.0;
        let kendradi = [60.0, 30.0, 15.0][(sv[0].index() + 12 - lagna_sign) % 12 % 3];
        let drekkana = if sv[2].index() == (sv[0].index() + [0, 8, 0, 4, 0, 8, 4][p]) % 12 {
            15.0
        } else {
            0.0
        };
        let sthana = uchcha + saptavargaja + ojayugma + kendradi + drekkana;

        let dig = fold(l - (lagna + DIG_ZERO[p])) / 3.0;
        let nathonnatha = match p {
            3 => 60.0,
            0 | 4 | 5 => nathonnatha,
            _ => 60.0 - nathonnatha,
        };
        let mut paksha = if ben[p] { elong } else { 60.0 - elong };
        if p == 1 {
            paksha *= 2.0;
        }
        let tribhaga = if p == 4 || p == tribhaga { 60.0 } else { 0.0 };
        let abda = if p == abda { 15.0 } else { 0.0 };
        let masa = if p == masa { 30.0 } else { 0.0 };
        let vara = if p == vara { 45.0 } else { 0.0 };
        let hora = if p == hora { 60.0 } else { 0.0 };
        let mut ayana = ayana(p, l);
        if p == 0 {
            ayana *= 2.0;
        }
        let yuddha = 0.0;
        let kala = nathonnatha + paksha + tribhaga + abda + masa + vara + hora + ayana + yuddha;

        let cheshta = match p {
            0 => fold(l + 113.0) / 3.0,
            1 => elong,
            _ => cheshta_planet(p, l, days, years),
        };
        let naisargika = NAISARGIKA[p];
        let drik: f64 = (0..7)
            .map(|q| {
                let v = drishti_virupas(l - lon[q], PLANETS[q]) / 4.0;
                if q == p {
                    0.0
                } else if ben[q] {
                    v
                } else {
                    -v
                }
            })
            .sum();

        let total = sthana + dig + kala + if p > 1 { cheshta } else { 0.0 } + naisargika + drik;
        let rupas = total / 60.0;
        out.push(PlanetShadbala {
            graha: PLANETS[p],
            uchcha,
            saptavargaja,
            ojayugma,
            kendradi,
            drekkana,
            sthana,
            dig,
            nathonnatha,
            paksha,
            tribhaga,
            abda,
            masa,
            vara,
            hora,
            ayana,
            yuddha,
            kala,
            cheshta,
            naisargika,
            drik,
            total,
            rupas,
            required: REQUIRED[p],
            ratio: rupas / REQUIRED[p] * 100.0,
            ishta: (uchcha * cheshta).sqrt(),
            kashta: ((60.0 - uchcha) * (60.0 - cheshta)).sqrt(),
            uchcha_rashmi: 2.0 * (uchcha * 0.1 + 1.0),
            cheshta_rashmi: 2.0 * (cheshta * 0.1 + 1.0),
            subha_rashmi: (uchcha * 0.1 + 1.0 + cheshta * 0.1 + 1.0) * 0.5,
            asubha_rashmi: 8.0 - (uchcha * 0.1 + 1.0 + cheshta * 0.1 + 1.0) * 0.5,
            ishta_parasara: ((uchcha * 0.1) + (cheshta * 0.1)) * 5.0,
            kashta_parasara: 60.0 - ((uchcha * 0.1) + (cheshta * 0.1)) * 5.0,
            benefic: ben[p],
        });
    }
    out.try_into().expect("seven planets")
}

/// Bhava bala for the twelve houses (equal houses from the lagna degree):
/// the lord's Shadbala, the house's dig bala by sign type, and the aspects on
/// its cusp (Mercury and Jupiter in full, other benefics +¼, malefics −¼).
pub fn bhava_bala(
    lagna: f64,
    longitudes: &[f64; 7],
    shadbala: &[PlanetShadbala; 7],
) -> [HouseBala; 12] {
    const DIG: [f64; 12] = [
        0.0, 10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 50.0, 40.0, 30.0, 20.0, 10.0,
    ];
    // Sign types: 0 human, 1 watery, 2 quadruped, 3 keeta. Sagittarius and
    // Capricorn change type at 15°, judged by the lagna's degree.
    let late = lagna.rem_euclid(30.0) >= 15.0;
    let types = [
        2,
        2,
        0,
        1,
        2,
        0,
        0,
        3,
        if late { 2 } else { 0 },
        if late { 1 } else { 2 },
        0,
        1,
    ];
    // House (0-based) where each type is strongest: 1st, 4th, 10th, 7th.
    const OFFSET: [usize; 4] = [6, 9, 3, 0];
    let lagna_sign = Rashi::from_longitude(lagna).index();
    let ben = benefics(longitudes);
    let total_of = |g: Graha| {
        shadbala
            .iter()
            .find(|s| s.graha == g)
            .map_or(0.0, |s| s.total)
    };
    let houses: Vec<HouseBala> = (0..12)
        .map(|i| {
            let sign = Rashi::ALL[(lagna_sign + i) % 12];
            let adhipati = total_of(sign.lord());
            let dig = DIG[(i + 12 - OFFSET[types[sign.index()]]) % 12];
            let cusp = lagna + 30.0 * i as f64;
            let drishti: f64 = (0..7)
                .map(|q| {
                    let v = drishti_virupas(cusp - longitudes[q], PLANETS[q]);
                    match q {
                        3 | 4 => v,
                        _ if ben[q] => v / 4.0,
                        _ => -v / 4.0,
                    }
                })
                .sum();
            let total = adhipati + dig + drishti;
            HouseBala {
                house: i as u8 + 1,
                adhipati,
                dig,
                drishti,
                total,
                rupas: total / 60.0,
            }
        })
        .collect();
    houses.try_into().expect("twelve houses")
}

/// The sixteen vargas in the order [`vimsopaka`] expects their signs:
/// D1, D2, D3, D4, D7, D9, D10, D12, D16, D20, D24, D27, D30, D40, D45, D60.
pub const VIMSOPAKA_VARGAS: [u16; 16] = [1, 2, 3, 4, 7, 9, 10, 12, 16, 20, 24, 27, 30, 40, 45, 60];

/// One body's Vimsopaka bala (out of 20) in the four classical schemes.
#[derive(Debug, Clone, PartialEq)]
pub struct Vimsopaka {
    pub graha: Graha,
    /// Shadvarga: D1 6, D2 2, D3 4, D9 5, D12 2, D30 1.
    pub shadvarga: f64,
    /// Saptavarga: D1 5, D2 2, D3 3, D7 2.5, D9 4.5, D12 2, D30 1.
    pub saptavarga: f64,
    /// Dasavarga: D1 3, D60 5, and 1.5 each for D2, D3, D7, D9, D10, D12, D16, D30.
    pub dasavarga: f64,
    /// Shodasavarga: D1 3.5, D9 3, D60 4, D16 2, D2, D3 and D30 1, the rest 0.5.
    pub shodasavarga: f64,
}

/// Vimsopaka bala, as JHora computes it: in each varga the body scores by its
/// compound relationship with the sign's lord — own 20, great friend 18,
/// friend 15, neutral 10, enemy 7, great enemy 5 — the temporary friendship
/// taken from that varga's own placements; each scheme weights its vargas so
/// the total is out of 20. `signs[v][g]` is graha `g`'s sign index in varga
/// [`VIMSOPAKA_VARGAS`]`[v]` (all nine grahas, for the temporary friendships).
pub fn vimsopaka(signs: &[[usize; 9]; 16]) -> [Vimsopaka; 9] {
    // Weights per scheme, as (varga index into VIMSOPAKA_VARGAS, weight).
    const SHAD: [(usize, f64); 6] = [(0, 6.0), (1, 2.0), (2, 4.0), (5, 5.0), (7, 2.0), (12, 1.0)];
    const SAPTA: [(usize, f64); 7] = [
        (0, 5.0),
        (1, 2.0),
        (2, 3.0),
        (4, 2.5),
        (5, 4.5),
        (7, 2.0),
        (12, 1.0),
    ];
    const DASA: [(usize, f64); 10] = [
        (0, 3.0),
        (1, 1.5),
        (2, 1.5),
        (4, 1.5),
        (5, 1.5),
        (6, 1.5),
        (7, 1.5),
        (8, 1.5),
        (12, 1.5),
        (15, 5.0),
    ];
    const SHODASA: [f64; 16] = [
        3.5, 1.0, 1.0, 0.5, 0.5, 3.0, 0.5, 0.5, 2.0, 0.5, 0.5, 0.5, 1.0, 0.5, 0.5, 4.0,
    ];
    let points = |g: Graha, v: usize| -> f64 {
        let lord = Rashi::ALL[signs[v][g.index()]].lord();
        if lord == g {
            return 20.0;
        }
        match compound_relationship(g, lord, &signs[v]) {
            Relationship::BestFriend => 18.0,
            Relationship::Friend => 15.0,
            Relationship::Neutral => 10.0,
            Relationship::Enemy => 7.0,
            Relationship::WorstEnemy => 5.0,
        }
    };
    Graha::ALL.map(|g| {
        let scheme =
            |w: &[(usize, f64)]| w.iter().map(|&(v, wt)| points(g, v) * wt).sum::<f64>() / 20.0;
        Vimsopaka {
            graha: g,
            shadvarga: scheme(&SHAD),
            saptavarga: scheme(&SAPTA),
            dasavarga: scheme(&DASA),
            shodasavarga: SHODASA
                .iter()
                .enumerate()
                .map(|(v, wt)| points(g, v) * wt)
                .sum::<f64>()
                / 20.0,
        }
    })
}

/// One body's Vaiseshikamsa: in how many vargas of each classical set it is
/// well placed (own sign, exaltation or moolatrikona — JHora's default), with
/// the name that count earns (e.g. "4-Gopura"; none below two).
#[derive(Debug, Clone, PartialEq)]
pub struct Vaiseshikamsa {
    pub graha: Graha,
    pub shadvarga: (usize, &'static str),
    pub saptavarga: (usize, &'static str),
    pub dasavarga: (usize, &'static str),
    pub shodasavarga: (usize, &'static str),
}

/// Vaiseshikamsa, as JHora counts it, over the Shodasavarga signs
/// `signs[v][g]` (in [`VIMSOPAKA_VARGAS`] order). Rahu owns Aquarius and is
/// exalted in Gemini with moolatrikona Virgo; Ketu owns Scorpio, exalted in
/// Sagittarius, moolatrikona Pisces.
pub fn vaiseshikamsa(signs: &[[usize; 9]; 16]) -> [Vaiseshikamsa; 9] {
    const EXALT: [usize; 9] = [0, 1, 9, 5, 3, 11, 6, 2, 8];
    const MT: [usize; 9] = [4, 1, 0, 5, 8, 6, 10, 5, 11];
    const SHAD: [usize; 6] = [0, 1, 2, 5, 7, 12];
    const SAPTA: [usize; 7] = [0, 1, 2, 4, 5, 7, 12];
    const DASA: [usize; 10] = [0, 1, 2, 4, 5, 6, 7, 8, 12, 15];
    const SHAD_NAMES: [&str; 6] = [
        "Kimshuka", "Vyanjana", "Chaamara", "Chatra", "Kundala", "Mukuta",
    ];
    const DASA_NAMES: [&str; 9] = [
        "Paarijaata",
        "Uttama",
        "Gopura",
        "Simhasana",
        "Paaraavata",
        "Devaloka",
        "Brahmaloka",
        "Airaavata",
        "Sreedhaama",
    ];
    const SHODASA_NAMES: [&str; 15] = [
        "Bhedaka",
        "Kusuma",
        "Nagapurusha",
        "Kanduka",
        "Kerala",
        "Kalpavriksha",
        "ChandanaVana",
        "PurnaChandra",
        "Uchchaisrava",
        "Dhanvantari",
        "Suryakanta",
        "Vidruma",
        "Indraasana",
        "Goloka",
        "Srivallabha",
    ];
    let good = |g: usize, s: usize| {
        let own = Rashi::ALL[s].lord().index() == g || (g == 7 && s == 10) || (g == 8 && s == 7);
        own || s == EXALT[g] || s == MT[g]
    };
    let count = |g: usize, set: &[usize]| set.iter().filter(|&&v| good(g, signs[v][g])).count();
    let named = |n: usize, names: &'static [&'static str]| {
        (
            n,
            if n >= 2 {
                names.get(n - 2).copied().unwrap_or("")
            } else {
                ""
            },
        )
    };
    Graha::ALL.map(|graha| {
        let g = graha.index();
        let all: Vec<usize> = (0..16).collect();
        Vaiseshikamsa {
            graha,
            shadvarga: named(count(g, &SHAD), &SHAD_NAMES),
            saptavarga: named(count(g, &SAPTA), &SHAD_NAMES),
            dasavarga: named(count(g, &DASA), &DASA_NAMES),
            shodasavarga: named(count(g, &all), &SHODASA_NAMES),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vaiseshikamsa_counts_and_names() {
        // The Sun in Leo (own) in every varga; the Moon in Scorpio (debilitated).
        let mut signs = [[7usize; 9]; 16];
        for v in signs.iter_mut() {
            v[0] = 4;
        }
        let r = vaiseshikamsa(&signs);
        assert_eq!(r[0].shadvarga, (6, "Kundala"));
        assert_eq!(r[0].saptavarga, (7, "Mukuta"));
        assert_eq!(r[0].dasavarga, (10, "Sreedhaama"));
        assert_eq!(r[0].shodasavarga, (16, "Srivallabha"));
        assert_eq!(r[1].shodasavarga, (0, ""));
        // Ketu owns Scorpio; Mars too.
        assert_eq!(r[8].dasavarga.0, 10);
        assert_eq!(r[2].dasavarga.0, 10);
    }

    fn fixture() -> ShadbalaInput {
        // An arbitrary but self-consistent chart: lagna 15° Aries, day birth.
        let longitudes = [100.0, 210.0, 15.0, 120.0, 250.0, 330.0, 305.0];
        let sign = |l: f64| Rashi::from_longitude(l);
        let saptavarga = longitudes.map(|l| [sign(l); 7]);
        ShadbalaInput {
            longitudes,
            lagna: 15.0,
            saptavarga,
            jd_ut: 2_451_545.0, // 2000-01-01 12:00 UT
            sunrise: 2_451_544.75,
            sunset: 2_451_545.25,
            next_sunrise: 2_451_545.75,
            geo_longitude: 0.0,
            year: 2000,
        }
    }

    #[test]
    fn components_stay_in_range_and_sum() {
        let s = shadbala(&fixture());
        for p in &s {
            for v in [p.uchcha, p.dig, p.nathonnatha, p.tribhaga, p.hora] {
                assert!((0.0..=60.0).contains(&v), "{:?}", p);
            }
            assert!((0.0..=60.0).contains(&p.cheshta), "{:?}", p);
            let sthana = p.uchcha + p.saptavargaja + p.ojayugma + p.kendradi + p.drekkana;
            assert!((p.sthana - sthana).abs() < 1e-9);
            let total = p.sthana
                + p.dig
                + p.kala
                + if p.graha == Graha::Sun || p.graha == Graha::Moon {
                    0.0
                } else {
                    p.cheshta
                }
                + p.naisargika
                + p.drik;
            assert!((p.total - total).abs() < 1e-9);
            assert!((p.rupas - p.total / 60.0).abs() < 1e-12);
        }
        // Exactly one planet takes each of abda, masa, vara and hora.
        for f in [
            |p: &PlanetShadbala| p.abda,
            |p: &PlanetShadbala| p.masa,
            |p: &PlanetShadbala| p.vara,
            |p: &PlanetShadbala| p.hora,
        ] {
            assert_eq!(s.iter().filter(|p| f(p) > 0.0).count(), 1);
        }
    }

    #[test]
    fn time_lords_follow_the_weekday() {
        // 2000-01-01 was a Saturday: Saturn takes vara bala; the first hora
        // after sunrise is the day lord's.
        let mut i = fixture();
        i.jd_ut = i.sunrise + 0.01;
        let s = shadbala(&i);
        assert_eq!(s[6].vara, 45.0);
        assert_eq!(s[6].hora, 60.0);
        // An hour later: the next in Chaldean order after Saturn, Jupiter.
        i.jd_ut = i.sunrise + 1.01 / 24.0;
        assert_eq!(shadbala(&i)[4].hora, 60.0);
        // Tribhaga: Jupiter always; the first third of the day is Mercury's.
        let s = shadbala(&fixture_at(0.05));
        assert_eq!(s[4].tribhaga, 60.0);
        assert_eq!(s[3].tribhaga, 60.0);
    }

    fn fixture_at(frac_of_day: f64) -> ShadbalaInput {
        let mut i = fixture();
        i.jd_ut = i.sunrise + frac_of_day * (i.sunset - i.sunrise);
        i
    }

    #[test]
    fn uchcha_dig_and_ayana() {
        let s = shadbala(&fixture());
        // Sun 100°: 90° from its debilitation (190°) → 30.
        assert!((s[0].uchcha - 30.0).abs() < 1e-9);
        // Dig: Sun zero point lagna+90 = 105°, Sun at 100° → 5/3.
        assert!((s[0].dig - 5.0 / 3.0).abs() < 1e-9);
        // Ayana at 0° sayana declination is 24 × 1.25 = 30 (Sun doubled).
        assert!((ayana(2, 337.0) - 30.0).abs() < 1e-9);
        // Full northern declination (sayana 90°) for Mars: (24 + 24) × 1.25 = 60.
        assert!((ayana(2, 67.0) - 60.0).abs() < 1e-9);
        // The Moon's sign is reversed: same point gives 0.
        assert!(ayana(1, 67.0).abs() < 1e-9);
    }

    #[test]
    fn benefic_rules() {
        // Moon near the Sun: malefic; opposite: benefic.
        let mut l = [0.0, 30.0, 200.0, 250.0, 100.0, 140.0, 300.0];
        assert!(!benefics(&l)[1]);
        l[1] = 180.0;
        assert!(benefics(&l)[1]);
        // Mercury conjunct Saturn only: malefic. Alone: benefic.
        l[3] = 302.0;
        assert!(!benefics(&l)[3]);
        // At 75° nothing joins, opposes or specially aspects it.
        l[3] = 75.0;
        assert!(benefics(&l)[3]);
    }

    #[test]
    fn bhava_bala_parts() {
        let s = shadbala(&fixture());
        let h = bhava_bala(15.0, &fixture().longitudes, &s);
        // Aries (1st) is quadruped, strongest in the 10th: the 1st gets 30.
        assert_eq!(h[0].dig, 30.0);
        // Cancer (4th) is watery, strongest in the 4th.
        assert_eq!(h[3].dig, 60.0);
        // Lagna at 15° makes Capricorn (10th) watery: 0 there.
        assert_eq!(h[9].dig, 0.0);
        // The 1st house's lord is Mars.
        assert!((h[0].adhipati - s[2].total).abs() < 1e-9);
        for x in &h {
            assert!((x.total - (x.adhipati + x.dig + x.drishti)).abs() < 1e-9);
        }
    }

    #[test]
    fn vimsopaka_full_in_own_signs() {
        // Sun in Leo in every varga: own sign throughout → 20 in every scheme.
        let mut signs = [[0usize; 9]; 16];
        for v in signs.iter_mut() {
            v[0] = 4;
        }
        let r = vimsopaka(&signs);
        for x in [
            r[0].shadvarga,
            r[0].saptavarga,
            r[0].dasavarga,
            r[0].shodasavarga,
        ] {
            assert!((x - 20.0).abs() < 1e-9, "{x}");
        }
        // Weights sum to 20 in every scheme, so any body lands in 5..=20.
        for b in &r {
            for x in [b.shadvarga, b.saptavarga, b.dasavarga, b.shodasavarga] {
                assert!((5.0..=20.0).contains(&x), "{b:?}");
            }
        }
    }
}
