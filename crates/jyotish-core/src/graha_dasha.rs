//! Jagannatha Hora's graha (planet-ruled) dashas that aren't seeded from a
//! nakshatra: Naisargika, Moola, Tara, Atma Karaka Kendradi Graha, Karaka and
//! Kaala dashas; the tithi, yoga and karana dashas (Tithi Ashtottari, Tithi
//! Yogini, Yoga Vimsottari, Karana Chaturaseeti Sama); and Chakra dasa, a sign
//! dasa reckoned from the time of birth. Every rule, table and default option is read from JHora's code.
//!
//! Bodies are indexed Sun..Ketu (0..8) as in [`crate::Graha::ALL`]; signs 0..12.

use crate::jaimini_strength::Placements;
use crate::rashi::Rashi;
use crate::rasi_dasha::{DEBILITATION_SIGN, EXALTATION_SIGN};

/// Who rules a period: a graha (Sun..Ketu index) or the lagna.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DashaLord {
    Graha(usize),
    Lagna,
    Sign(Rashi),
}

/// A sub-period: its lord and length in years.
#[derive(Debug, Clone, PartialEq)]
pub struct GrahaAntar {
    pub lord: DashaLord,
    pub years: f64,
}

/// A mahadasha: its lord, its length in years, and its sub-periods.
#[derive(Debug, Clone, PartialEq)]
pub struct GrahaMaha {
    pub lord: DashaLord,
    pub years: f64,
    pub antars: Vec<GrahaAntar>,
}

/// Vimsottari years, Sun..Ketu.
const VIMSOTTARI: [f64; 9] = [6.0, 10.0, 7.0, 17.0, 16.0, 20.0, 19.0, 18.0, 7.0];
/// Moolatrikona signs, Sun..Ketu (JHora: Rahu Aquarius, Ketu Scorpio).
const MOOLATRIKONA: [usize; 9] = [4, 1, 0, 5, 8, 6, 10, 10, 7];

/// JHora's insertion order (its strength sorts): each item goes before the
/// first already placed that it beats.
fn insertion_sort(items: &[usize], beats: impl Fn(usize, usize) -> bool) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::with_capacity(items.len());
    for &x in items {
        let at = out.iter().position(|&y| beats(x, y)).unwrap_or(out.len());
        out.insert(at, x);
    }
    out
}

/// The twelve signs from `from` as kendras, panaparas then apoklimas (forward
/// or backward), each group of four ordered strongest first.
fn kendradi_signs(p: &Placements, from: usize, forward: bool) -> Vec<usize> {
    let signs: Vec<usize> = (0..12)
        .map(|i| {
            let k = (i % 4) * 3 + i / 4;
            if forward {
                (from + k) % 12
            } else {
                (from + 144 - k) % 12
            }
        })
        .collect();
    signs
        .chunks(4)
        .flat_map(|g| insertion_sort(g, |x, y| p.stronger_exaltation_first(y, x) == x))
        .collect()
}

/// The planets in a sign, strongest first (Sun..Ketu indices).
fn planets_in(p: &Placements, sign: usize) -> Vec<usize> {
    let here: Vec<usize> = (0..9).filter(|&g| p.signs[g] == sign).collect();
    insertion_sort(&here, |x, y| p.stronger_planet(y, x) == x)
}

/// Every planet, read off the signs in kendradi order from `from`.
fn planets_from(p: &Placements, from: usize, forward: bool) -> Vec<usize> {
    kendradi_signs(p, from, forward)
        .into_iter()
        .flat_map(|s| planets_in(p, s))
        .collect()
}

fn odd(sign: usize) -> bool {
    sign % 2 == 0
}

/// Sub-periods of `years` over `lords` in the given proportions.
fn split(lords: &[DashaLord], weights: &[f64], years: f64) -> Vec<GrahaAntar> {
    let total: f64 = weights.iter().sum();
    lords
        .iter()
        .zip(weights)
        .map(|(&lord, &w)| GrahaAntar {
            lord,
            years: years * w / total,
        })
        .collect()
}

/// Vimsottari-proportioned sub-periods cycling through `order` from index `i`.
fn vimsottari_antars(order: &[usize], i: usize, years: f64) -> Vec<GrahaAntar> {
    let lords: Vec<usize> = (0..order.len())
        .map(|k| order[(i + k) % order.len()])
        .collect();
    let weights: Vec<f64> = lords.iter().map(|&g| VIMSOTTARI[g]).collect();
    split(
        &lords
            .iter()
            .map(|&g| DashaLord::Graha(g))
            .collect::<Vec<_>>(),
        &weights,
        years,
    )
}

/// How Tara dasa's first period is balanced (JHora's dasa sesham).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaraSesham {
    /// The first dasha runs in full from birth.
    None,
    /// What remains of the seed's nakshatra, as in Vimsottari.
    FromMoon,
    /// The same, reversed when the seed's nakshatra is apasavya.
    ReversedApasavya,
}

/// JHora's options for the graha dashas (its Moola, Naisargika and Tara dasa
/// options dialogs). [`Default`] is JHora's default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GrahaDashaOptions {
    /// Moola dasa: whether the lagna, the Moon and the Sun are candidates
    /// for the starting sign.
    pub moola_candidates: [bool; 3],
    /// Moola dasa: a planet in its moolatrikona is corrected by 12 years
    /// (`false`, the default) or by none (`true`).
    pub moola_zero_correction: bool,
    /// Naisargika dasa: no antardasa for the dasha lord itself (default on),
    /// for planets 3rd/10th from it, and for planets 2nd/6th/11th/12th.
    pub naisargika_no_lord_antar: bool,
    pub naisargika_no_3_10: bool,
    pub naisargika_no_2_6_11_12: bool,
    /// Tara dasa: Parasara's definition instead of Pt Sanjay Rath's.
    pub tara_parasara: bool,
    /// Tara dasa (Rath): direction by the savya/apasavya nakshatra of the
    /// strongest kendra's strongest planet instead of by the lagna's sign.
    pub tara_nakshatra_direction: bool,
    /// Tara dasa (Rath): how the first dasha is balanced.
    pub tara_sesham: TaraSesham,
}

impl Default for GrahaDashaOptions {
    fn default() -> Self {
        GrahaDashaOptions {
            moola_candidates: [true; 3],
            moola_zero_correction: false,
            naisargika_no_lord_antar: true,
            naisargika_no_3_10: false,
            naisargika_no_2_6_11_12: false,
            tara_parasara: false,
            tara_nakshatra_direction: false,
            tara_sesham: TaraSesham::FromMoon,
        }
    }
}

/// The seed of Moola and Tara dashas: of the lagna, the Moon's sign and the
/// Sun's sign, the one with most planets (the lagna counting one extra), ties
/// to the stronger. A candidate switched off scores nothing (JHora keeps it
/// in the running). Returns which: 0 lagna, 1 Moon, 2 Sun, and its sign.
fn moola_seed(p: &Placements, lagna: usize, candidates: [bool; 3]) -> (usize, usize) {
    let count = |s: usize| p.signs.iter().filter(|&&x| x == s).count();
    let score = |i: usize, n: usize| if candidates[i] { n } else { 0 };
    let cands = [
        (0, lagna, score(0, count(lagna) + 1)),
        (1, p.signs[1], score(1, count(p.signs[1]))),
        (2, p.signs[0], score(2, count(p.signs[0]))),
    ];
    let best = cands.iter().map(|c| c.2).max().unwrap_or(0);
    let tied: Vec<(usize, usize)> = cands
        .iter()
        .filter(|c| c.2 == best)
        .map(|c| (c.0, c.1))
        .collect();
    let signs: Vec<usize> = tied.iter().map(|t| t.1).collect();
    let order = insertion_sort(&signs, |x, y| p.stronger_exaltation_first(y, x) == x);
    let seed = order[0];
    (tied.iter().find(|t| t.1 == seed).map_or(0, |t| t.0), seed)
}

/// **Naisargika dasa**: Moon 1, Mars 2, Mercury 9, Venus 20, Jupiter 18, Sun
/// 20, Saturn 50 and the lagna 12 years. A dasha's sub-periods go to the seven
/// planets by their house from its lord (read in kendradi order, strongest
/// first): conjoined ½, trines ⅓, 4th/8th ¼, 7th 1/7, the rest a full share;
/// the lord itself takes none (JHora's defaults).
pub fn naisargika(
    signs: &[usize; 9],
    degrees: &[f64; 9],
    lagna: usize,
    opts: &GrahaDashaOptions,
) -> Vec<GrahaMaha> {
    let p = Placements::new(*signs, *degrees);
    let order: [(DashaLord, f64); 8] = [
        (DashaLord::Graha(1), 1.0),
        (DashaLord::Graha(2), 2.0),
        (DashaLord::Graha(3), 9.0),
        (DashaLord::Graha(5), 20.0),
        (DashaLord::Graha(4), 18.0),
        (DashaLord::Graha(0), 20.0),
        (DashaLord::Graha(6), 50.0),
        (DashaLord::Lagna, 12.0),
    ];
    order
        .iter()
        .map(|&(lord, years)| {
            let (md, from) = match lord {
                DashaLord::Graha(g) => (Some(g), signs[g]),
                _ => (None, lagna),
            };
            let mut lords = Vec::new();
            let mut weights = Vec::new();
            for g in planets_from(&p, from, true).into_iter().filter(|&g| g < 7) {
                let w = match (signs[g] + 12 - from) % 12 {
                    0 if Some(g) == md => {
                        if opts.naisargika_no_lord_antar {
                            continue;
                        }
                        1.0
                    }
                    0 => 0.5,
                    4 | 8 => 1.0 / 3.0,
                    3 | 7 => 0.25,
                    6 => 1.0 / 7.0,
                    2 | 9 if opts.naisargika_no_3_10 => continue,
                    1 | 5 | 10 | 11 if opts.naisargika_no_2_6_11_12 => continue,
                    _ => 1.0,
                };
                lords.push(DashaLord::Graha(g));
                weights.push(w);
            }
            GrahaMaha {
                lord,
                years,
                antars: split(&lords, &weights, years),
            }
        })
        .collect()
}

/// The first-cycle years of a Moola dasa: Vimsottari years less the signs from
/// the planet to its moolatrikona (12 there; ±1 exalted/debilitated), taken
/// absolute, a zero giving the full years. With `zero_correction` a planet in
/// its moolatrikona keeps its full years.
fn moola_years(signs: &[usize; 9], g: usize, zero_correction: bool) -> f64 {
    let s = signs[g];
    let mut d = ((MOOLATRIKONA[g] + 12 - s) % 12) as i32;
    if s == MOOLATRIKONA[g] {
        if zero_correction {
            return VIMSOTTARI[g];
        }
        d = 12;
    } else if s == EXALTATION_SIGN[g] && d < 12 {
        d += 1;
    } else if s == DEBILITATION_SIGN[g] && d > 0 {
        d -= 1;
    }
    let v = VIMSOTTARI[g] as i32;
    let y = (v - d).abs();
    (if y == 0 { v } else { y }) as f64
}

/// **Moola dasa**: from the strongest of the lagna, the Moon's and the Sun's
/// signs, the planets in kendradi order (forward from an odd sign), each
/// running its Vimsottari years less its distance from moolatrikona, then a
/// second cycle of the remainder. Sub-periods run from the dasha lord through
/// the same order, in Vimsottari proportions.
pub fn moola(
    signs: &[usize; 9],
    degrees: &[f64; 9],
    lagna: usize,
    opts: &GrahaDashaOptions,
) -> Vec<GrahaMaha> {
    let p = Placements::new(*signs, *degrees);
    let (_, seed) = moola_seed(&p, lagna, opts.moola_candidates);
    let order = planets_from(&p, seed, odd(seed));
    let first: Vec<(usize, usize, f64)> = order
        .iter()
        .enumerate()
        .map(|(i, &g)| (i, g, moola_years(signs, g, opts.moola_zero_correction)))
        .collect();
    first
        .iter()
        .copied()
        .chain(first.iter().map(|&(i, g, y)| (i, g, VIMSOTTARI[g] - y)))
        .filter(|&(_, _, y)| y > 0.0)
        .map(|(i, g, years)| GrahaMaha {
            lord: DashaLord::Graha(g),
            years,
            antars: vimsottari_antars(&order, i, years),
        })
        .collect()
}

/// The seed body's nakshatra for Tara dasa: its index (of 27) and the
/// fraction of it already run, for the lagna, Moon and Sun.
#[derive(Debug, Clone, Copy)]
pub struct TaraSeeds {
    pub nakshatra: [usize; 3],
    pub fraction: [f64; 3],
}

/// Vimsottari's cycle (Ketu, Venus, Sun, Moon, Mars, Rahu, Jupiter, Saturn,
/// Mercury) as Sun..Ketu indices.
const VIMSOTTARI_CYCLE: [usize; 9] = [8, 5, 0, 1, 2, 7, 4, 6, 3];

/// **Tara dasa**. By Pt Sanjay Rath's teaching (JHora's default): the planets
/// in kendradi order from the lagna — forward from an odd sign (Saturn/Ketu
/// overriding), or by the savya/apasavya nakshatra of the strongest kendra's
/// strongest planet — each its full Vimsottari years; the first is balanced by
/// what remains of the seed's nakshatra (the seed as in Moola dasa), per
/// [`TaraSesham`]. By Parasara's definition: from the strongest planet in the
/// strongest kendra (else the Moon's nakshatra lord), the Vimsottari cycle,
/// balanced by the Moon's nakshatra. Sub-periods cycle through the same order.
/// `nakshatras` holds each planet's nakshatra (of 27). Returns the elapsed
/// fraction of the first dasha with the dashas.
pub fn tara(
    signs: &[usize; 9],
    degrees: &[f64; 9],
    lagna: usize,
    seeds: TaraSeeds,
    nakshatras: &[usize; 9],
    opts: &GrahaDashaOptions,
) -> (f64, Vec<GrahaMaha>) {
    let p = Placements::new(*signs, *degrees);
    let dashas = |order: Vec<usize>| -> Vec<GrahaMaha> {
        order
            .iter()
            .enumerate()
            .map(|(i, &g)| GrahaMaha {
                lord: DashaLord::Graha(g),
                years: VIMSOTTARI[g],
                antars: vimsottari_antars(&order, i, VIMSOTTARI[g]),
            })
            .collect()
    };
    // The strongest planet of the strongest kendra from the lagna, if any.
    let kendras: Vec<usize> = (0..4).map(|k| (lagna + 3 * k) % 12).collect();
    let strongest_kendra_planet = || {
        insertion_sort(&kendras, |x, y| p.stronger_exaltation_first(y, x) == x)
            .into_iter()
            .find_map(|s| planets_in(&p, s).first().copied())
    };
    if opts.tara_parasara {
        let start = strongest_kendra_planet().unwrap_or(VIMSOTTARI_CYCLE[seeds.nakshatra[1] % 9]);
        let at = VIMSOTTARI_CYCLE
            .iter()
            .position(|&g| g == start)
            .unwrap_or(0);
        let order = (0..9).map(|k| VIMSOTTARI_CYCLE[(at + k) % 9]).collect();
        return (seeds.fraction[1], dashas(order));
    }
    let (which, _) = moola_seed(&p, lagna, [true; 3]);
    let forward = if opts.tara_nakshatra_direction {
        let g = strongest_kendra_planet().unwrap_or(1);
        (nakshatras[g] / 3) % 2 == 0
    } else {
        match p.direction_override(lagna) {
            Some(true) => true,
            Some(false) => !odd(lagna),
            None => odd(lagna),
        }
    };
    let elapsed = match opts.tara_sesham {
        TaraSesham::None => 0.0,
        TaraSesham::FromMoon => seeds.fraction[which],
        TaraSesham::ReversedApasavya if (seeds.nakshatra[which] / 3) % 2 == 1 => {
            1.0 - seeds.fraction[which]
        }
        TaraSesham::ReversedApasavya => seeds.fraction[which],
    };
    (elapsed, dashas(planets_from(&p, lagna, forward)))
}

/// The years of an Atma Karaka Kendradi graha dasa: the count from the planet's
/// sign to the further of its own signs (by the sign's footedness, 0 as 12),
/// ±1 for exaltation/debilitation.
fn kendradi_graha_years(signs: &[usize; 9], g: usize) -> f64 {
    const OWN: [[usize; 2]; 9] = [
        [4, 4],
        [3, 3],
        [0, 7],
        [2, 5],
        [8, 11],
        [1, 6],
        [9, 10],
        [10, 10],
        [7, 7],
    ];
    let s = signs[g];
    let count = |own: usize| {
        let raw = if (s / 3) % 2 == 0 {
            (own + 12 - s) % 12
        } else {
            (s + 12 - own) % 12
        };
        let mut n = if raw == 0 { 12 } else { raw as i32 };
        if s == EXALTATION_SIGN[g] && n < 12 {
            n += 1;
        }
        if s == DEBILITATION_SIGN[g] && n > 0 {
            n -= 1;
        }
        n
    };
    count(OWN[g][0]).max(count(OWN[g][1])) as f64
}

/// **Atma Karaka Kendradi graha dasa**: from the AK's sign (forward from an odd
/// sign, Saturn/Ketu overriding), the planets but Ketu in kendradi order; each
/// dasha's sub-periods run through the same eight from the start, in
/// proportion to their years.
pub fn ak_kendradi_graha(
    signs: &[usize; 9],
    degrees: &[f64; 9],
    atmakaraka: usize,
) -> Vec<GrahaMaha> {
    let p = Placements::new(*signs, *degrees);
    let s = signs[atmakaraka];
    let forward = match p.direction_override(s) {
        Some(true) => true,
        Some(false) => !odd(s),
        None => odd(s),
    };
    let order: Vec<usize> = planets_from(&p, s, forward)
        .into_iter()
        .filter(|&g| g != 8)
        .collect();
    let lords: Vec<DashaLord> = order.iter().map(|&g| DashaLord::Graha(g)).collect();
    let weights: Vec<f64> = order
        .iter()
        .map(|&g| kendradi_graha_years(signs, g))
        .collect();
    order
        .iter()
        .zip(&weights)
        .map(|(&g, &years)| GrahaMaha {
            lord: DashaLord::Graha(g),
            years,
            antars: split(&lords, &weights, years),
        })
        .collect()
}

/// **Karaka dasa**: the chara karakas in order (AK first; `karakas` lists their
/// grahas), each running the houses from the lagna to it (its own sign as 12),
/// then a second cycle of the remainders. Sub-periods start from the next
/// karaka and end with the dasha's own, in proportion to their years in that
/// cycle.
pub fn karaka(signs: &[usize; 9], lagna: usize, karakas: &[usize]) -> Vec<GrahaMaha> {
    let n = karakas.len();
    let years: Vec<f64> = karakas
        .iter()
        .map(|&g| {
            let h = (signs[g] + 12 - lagna) % 12;
            if h == 0 {
                12.0
            } else {
                h as f64
            }
        })
        .collect();
    let rest: Vec<f64> = years.iter().map(|y| 12.0 - y).collect();
    let cycle = |ys: &Vec<f64>| -> Vec<GrahaMaha> {
        (0..n)
            .filter(|&i| ys[i] > 0.0)
            .map(|i| {
                let idx: Vec<usize> = (1..=n).map(|k| (i + k) % n).collect();
                let lords: Vec<DashaLord> =
                    idx.iter().map(|&j| DashaLord::Graha(karakas[j])).collect();
                let weights: Vec<f64> = idx.iter().map(|&j| ys[j]).collect();
                GrahaMaha {
                    lord: DashaLord::Graha(karakas[i]),
                    years: ys[i],
                    antars: split(&lords, &weights, ys[i]),
                }
            })
            .collect()
    };
    let mut out = cycle(&years);
    out.extend(cycle(&rest));
    out
}

/// The birth moment against the day, in ghatis (60 to a day and night).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DayTime {
    /// From the (governing) sunrise to birth.
    pub since_sunrise: f64,
    /// From the following sunset to birth (negative in the daytime).
    pub since_sunset: f64,
    /// Sunrise to sunset.
    pub day: f64,
    /// Sunset to the next sunrise.
    pub night: f64,
}

/// Which part of the day a birth falls in (JHora): the twilights span the
/// last and first sixths around sunrise and sunset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DayPart {
    Day,
    Night,
    Twilight,
}

fn day_part(t: DayTime) -> DayPart {
    let (d, n) = (t.day, t.night);
    if t.since_sunrise < d / 6.0 {
        DayPart::Twilight
    } else if t.since_sunrise < d * 5.0 / 6.0 {
        DayPart::Day
    } else if t.since_sunrise < d + n / 6.0 || t.since_sunset >= n * 5.0 / 6.0 {
        DayPart::Twilight
    } else {
        DayPart::Night
    }
}

/// **Kaala dasa**: Sun..Ketu run 1..9 times the elapsed part of the birth's
/// portion of the day (JHora's ghati formula, up to 8/3), then a second cycle
/// of 1..9 times the rest — 120 years in all. Each dasha's sub-periods run Sun
/// to Ketu in proportion 1..9.
pub fn kaala(t: DayTime) -> Vec<GrahaMaha> {
    let (d, n) = (t.day, t.night);
    let x = match day_part(t) {
        DayPart::Day => (t.since_sunrise - d / 6.0) * d / 225.0,
        DayPart::Night => (t.since_sunset - n / 6.0) * n / 225.0,
        DayPart::Twilight => {
            let elapsed = if t.since_sunrise < d / 6.0 {
                t.since_sunrise + n / 6.0
            } else if t.since_sunrise < d + n / 6.0 {
                t.since_sunrise - d * 5.0 / 6.0
            } else {
                t.since_sunset - n * 5.0 / 6.0
            };
            (d + n) * elapsed / 225.0
        }
    };
    let lords: Vec<DashaLord> = (0..9).map(DashaLord::Graha).collect();
    let weights: Vec<f64> = (1..=9).map(|k| k as f64).collect();
    [x, 8.0 / 3.0 - x]
        .iter()
        .flat_map(|&m| {
            let (lords, weights) = (&lords, &weights);
            (0..9).filter_map(move |g| {
                let years = (g + 1) as f64 * m;
                (years > 0.0).then(|| GrahaMaha {
                    lord: DashaLord::Graha(g),
                    years,
                    antars: split(lords, weights, years),
                })
            })
        })
        .collect()
}

/// **Chakra dasa**: twelve signs of ten years each, from the lagna lord's sign
/// for a daytime birth, the lagna for a night birth and the 2nd for a twilight
/// one; sub-periods run twelve signs from, respectively, the dasha sign's
/// lord's sign, the dasha sign and the next sign.
pub fn chakra(signs: &[usize; 9], lagna: usize, t: DayTime) -> Vec<GrahaMaha> {
    const LORD: [usize; 12] = [2, 5, 3, 1, 0, 3, 5, 2, 4, 6, 6, 4];
    let part = day_part(t);
    let start = match part {
        DayPart::Day => signs[LORD[lagna]],
        DayPart::Night => lagna,
        DayPart::Twilight => (lagna + 1) % 12,
    };
    (0..12)
        .map(|i| {
            let s = (start + i) % 12;
            let from = match part {
                DayPart::Day => signs[LORD[s]],
                DayPart::Night => s,
                DayPart::Twilight => (s + 1) % 12,
            };
            let antars = (0..12)
                .map(|k| GrahaAntar {
                    lord: DashaLord::Sign(Rashi::ALL[(from + k) % 12]),
                    years: 10.0 / 12.0,
                })
                .collect();
            GrahaMaha {
                lord: DashaLord::Sign(Rashi::ALL[s]),
                years: 10.0,
                antars,
            }
        })
        .collect()
}

/// A dasha cycling through `lords` (Sun..Ketu indices with their years) from
/// `start`, for `periods` periods. The first began before birth: it has run
/// `elapsed` of its length. Sub-periods run through the cycle in proportion to
/// the years — from the dasha's own lord, or from the next one when
/// `antars_from_next` (ending with its own). Returns the first period's
/// elapsed years with the periods.
fn lord_cycle(
    lords: &[(usize, f64)],
    start: usize,
    elapsed: f64,
    periods: usize,
    antars_from_next: bool,
) -> (f64, Vec<GrahaMaha>) {
    let n = lords.len();
    let mahas = (0..periods)
        .map(|k| {
            let i = (start + k) % n;
            let (g, years) = lords[i];
            let first = if antars_from_next { 1 } else { 0 };
            let idx: Vec<usize> = (first..first + n).map(|j| (i + j) % n).collect();
            let names: Vec<DashaLord> = idx.iter().map(|&j| DashaLord::Graha(lords[j].0)).collect();
            let weights: Vec<f64> = idx.iter().map(|&j| lords[j].1).collect();
            GrahaMaha {
                lord: DashaLord::Graha(g),
                years,
                antars: split(&names, &weights, years),
            }
        })
        .collect();
    (elapsed * lords[start].1, mahas)
}

/// The tithi lords (Sun..Rahu repeating; Purnima Saturn, Amavasya Rahu).
const TITHI_LORD: [usize; 30] = [
    0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 7,
];

/// The birth tithi (0..30) and the part of it already gone.
fn tithi_of(sun: f64, moon: f64) -> (usize, f64) {
    let t = (moon - sun).rem_euclid(360.0) / 12.0;
    (t.floor() as usize % 30, t.fract())
}

/// **Tithi Ashtottari dasa**: Ashtottari's lords and years (Sun 6, Moon 15,
/// Mars 8, Mercury 17, Saturn 10, Jupiter 19, Rahu 12, Venus 21) from the birth
/// tithi's lord, the first already part-run by the tithi's elapsed part; a
/// ninth period repeats the first. Sub-periods start from the next lord.
pub fn tithi_ashtottari(sun: f64, moon: f64) -> (f64, Vec<GrahaMaha>) {
    const LORDS: [(usize, f64); 8] = [
        (0, 6.0),
        (1, 15.0),
        (2, 8.0),
        (3, 17.0),
        (6, 10.0),
        (4, 19.0),
        (7, 12.0),
        (5, 21.0),
    ];
    let (t, gone) = tithi_of(sun, moon);
    let start = LORDS.iter().position(|l| l.0 == TITHI_LORD[t]).unwrap_or(0);
    lord_cycle(&LORDS, start, gone, 9, true)
}

/// **Tithi Yogini dasa**: Yogini's lords and years (Moon 1, Sun 2, Jupiter 3,
/// Mars 4, Mercury 5, Saturn 6, Venus 7, Rahu 8) from the birth tithi's lord,
/// three cycles, the first already part-run by the tithi's elapsed part.
pub fn tithi_yogini(sun: f64, moon: f64) -> (f64, Vec<GrahaMaha>) {
    const LORDS: [(usize, f64); 8] = [
        (2, 4.0),
        (3, 5.0),
        (6, 6.0),
        (5, 7.0),
        (7, 8.0),
        (1, 1.0),
        (0, 2.0),
        (4, 3.0),
    ];
    let (t, gone) = tithi_of(sun, moon);
    let start = LORDS.iter().position(|l| l.0 == TITHI_LORD[t]).unwrap_or(0);
    lord_cycle(&LORDS, start, gone, 24, false)
}

/// **Yoga Vimsottari dasa**: Vimsottari from the birth yoga's lord (Vishkambha
/// Saturn, then Mercury, Ketu, Venus, Sun, Moon, Mars, Rahu, Jupiter
/// repeating), the first already part-run by the yoga's elapsed part; a tenth
/// period repeats the first. Takes nakshatra-frame longitudes.
pub fn yoga_vimsottari(sun: f64, moon: f64) -> (f64, Vec<GrahaMaha>) {
    const LORDS: [(usize, f64); 9] = [
        (8, 7.0),
        (5, 20.0),
        (0, 6.0),
        (1, 10.0),
        (2, 7.0),
        (7, 18.0),
        (4, 16.0),
        (6, 19.0),
        (3, 17.0),
    ];
    const YOGA_LORD: [usize; 9] = [6, 3, 8, 5, 0, 1, 2, 7, 4];
    let y = (sun + moon).rem_euclid(360.0) / (360.0 / 27.0);
    let lord = YOGA_LORD[(y.floor() as usize % 27) % 9];
    let start = LORDS.iter().position(|l| l.0 == lord).unwrap_or(0);
    lord_cycle(&LORDS, start, y.fract(), 10, false)
}

/// **Karana Chaturaseeti Sama dasa**: Sun..Saturn, 12 years each, from the
/// birth karana's lord — Bava..Vishti ruled by Sun..Saturn, the fixed karanas
/// (Shakuni, Chatushpada, Naga, Kimstughna) by the lords of the kendras from
/// the lagna — the first already part-run by the karana's elapsed part; an
/// eighth period repeats the first.
pub fn karana_chaturaseeti(sun: f64, moon: f64, lagna: usize) -> (f64, Vec<GrahaMaha>) {
    const LORD: [usize; 12] = [2, 5, 3, 1, 0, 3, 5, 2, 4, 6, 6, 4];
    let lords: Vec<(usize, f64)> = (0..7).map(|g| (g, 12.0)).collect();
    let h = (moon - sun).rem_euclid(360.0) / 6.0;
    let half = h.floor() as usize % 60;
    let kind = match half {
        0 => 10,
        57..=59 => half - 50,
        _ => (half - 1) % 7,
    };
    let lord = if kind < 7 {
        kind
    } else {
        LORD[(lagna + 3 * (kind - 7)) % 12]
    };
    lord_cycle(&lords, lord, h.fract(), 8, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chart() -> ([usize; 9], [f64; 9]) {
        (
            [4, 6, 4, 8, 8, 6, 11, 5, 11],
            [21.0, 7.0, 25.0, 10.0, 26.0, 24.0, 7.0, 10.0, 10.0],
        )
    }

    fn sums_ok(m: &[GrahaMaha]) {
        for x in m {
            let s: f64 = x.antars.iter().map(|a| a.years).sum();
            assert!((s - x.years).abs() < 1e-9, "{:?}", x.lord);
        }
    }

    #[test]
    fn naisargika_fixed_years() {
        let (s, d) = chart();
        let m = naisargika(&s, &d, 9, &GrahaDashaOptions::default());
        assert_eq!(m.iter().map(|x| x.years).sum::<f64>(), 132.0);
        assert_eq!(m[0].lord, DashaLord::Graha(1));
        sums_ok(&m);
        // The Moon's dasha has no sub-period of its own.
        assert!(m[0].antars.iter().all(|a| a.lord != DashaLord::Graha(1)));
    }

    #[test]
    fn moola_cycles_total_vimsottari() {
        let (s, d) = chart();
        let m = moola(&s, &d, 9, &GrahaDashaOptions::default());
        sums_ok(&m);
        assert!((m.iter().map(|x| x.years).sum::<f64>() - 120.0).abs() < 1e-9);
        // A planet in its moolatrikona: Vimsottari years less 12, absolute.
        assert_eq!(moola_years(&s, 0, false), 6.0); // Sun in Leo: |6 − 12|
                                                    // JHora's "zero years" correction leaves its full Vimsottari years.
        assert_eq!(moola_years(&s, 0, true), 6.0);
        assert_eq!(moola_years(&s, 1, true), moola_years(&s, 1, false)); // Moon not in Taurus here
    }

    #[test]
    fn graha_dasha_options_take_effect() {
        let (s, d) = chart();
        let def = GrahaDashaOptions::default();
        let seeds = TaraSeeds {
            nakshatra: [3, 4, 5],
            fraction: [0.25, 0.5, 0.75],
        };
        let naks = [0, 3, 6, 9, 12, 15, 18, 21, 24];
        // Naisargika: giving the lord its own sub-period adds one; dropping the
        // 3rd/10th and 2nd/6th/11th/12th planets removes some.
        let base = naisargika(&s, &d, 9, &def);
        let with_lord = naisargika(
            &s,
            &d,
            9,
            &GrahaDashaOptions {
                naisargika_no_lord_antar: false,
                ..def
            },
        );
        let fewer = naisargika(
            &s,
            &d,
            9,
            &GrahaDashaOptions {
                naisargika_no_3_10: true,
                naisargika_no_2_6_11_12: true,
                ..def
            },
        );
        let count = |m: &[GrahaMaha]| m.iter().map(|x| x.antars.len()).sum::<usize>();
        assert!(count(&with_lord) > count(&base));
        assert!(count(&fewer) < count(&base));
        sums_ok(&fewer);
        // Tara: no sesham starts the first dasha at birth; Parasara's runs the
        // Vimsottari cycle, balanced by the Moon.
        let (none, _) = tara(
            &s,
            &d,
            9,
            seeds,
            &naks,
            &GrahaDashaOptions {
                tara_sesham: TaraSesham::None,
                ..def
            },
        );
        assert_eq!(none, 0.0);
        let (f, t) = tara(
            &s,
            &d,
            9,
            seeds,
            &naks,
            &GrahaDashaOptions {
                tara_parasara: true,
                ..def
            },
        );
        assert_eq!(f, 0.5);
        let lords: Vec<usize> = t
            .iter()
            .map(|m| match m.lord {
                DashaLord::Graha(g) => g,
                _ => 99,
            })
            .collect();
        let at = VIMSOTTARI_CYCLE
            .iter()
            .position(|&g| g == lords[0])
            .unwrap();
        assert_eq!(
            lords,
            (0..9)
                .map(|k| VIMSOTTARI_CYCLE[(at + k) % 9])
                .collect::<Vec<_>>()
        );
        sums_ok(&t);
        // Moola: dropping every candidate but the Sun seeds from the Sun's sign
        // when it has planets.
        let only_sun = moola(
            &s,
            &d,
            9,
            &GrahaDashaOptions {
                moola_candidates: [false, false, true],
                ..def
            },
        );
        sums_ok(&only_sun);
    }

    #[test]
    fn tara_and_graha_dashas() {
        let (s, d) = chart();
        let seeds = TaraSeeds {
            nakshatra: [3, 4, 5],
            fraction: [0.25, 0.5, 0.75],
        };
        let (f, t) = tara(
            &s,
            &d,
            9,
            seeds,
            &[0, 3, 6, 9, 12, 15, 18, 21, 24],
            &GrahaDashaOptions::default(),
        );
        assert_eq!(t.len(), 9);
        assert!((0.0..1.0).contains(&f));
        sums_ok(&t);
        let a = ak_kendradi_graha(&s, &d, 4);
        assert_eq!(a.len(), 8);
        assert!(a.iter().all(|x| x.lord != DashaLord::Graha(8)));
        sums_ok(&a);
        let k = karaka(&s, 9, &[4, 2, 0, 5, 6, 3, 1, 7]);
        sums_ok(&k);
        // Each karaka's two periods make 12 years.
        assert!((k.iter().map(|x| x.years).sum::<f64>() - 96.0).abs() < 1e-9);
    }

    #[test]
    fn panchanga_seeded_dashas() {
        // Moon 30° ahead of the Sun: the 3rd tithi (Mars), halfway gone.
        let (gone, m) = tithi_ashtottari(10.0, 40.0);
        assert_eq!(m[0].lord, DashaLord::Graha(2));
        assert!((gone - 0.5 * 8.0).abs() < 1e-9);
        assert_eq!(m.len(), 9);
        assert_eq!(m[8].lord, m[0].lord);
        // Sub-periods start from the next lord (Mercury) and end with Mars.
        assert_eq!(m[0].antars[0].lord, DashaLord::Graha(3));
        assert_eq!(m[0].antars[7].lord, DashaLord::Graha(2));
        sums_ok(&m);
        let (_, y) = tithi_yogini(10.0, 40.0);
        assert_eq!(y.len(), 24);
        assert_eq!(y[0].lord, DashaLord::Graha(2));
        assert!((y.iter().take(8).map(|x| x.years).sum::<f64>() - 36.0).abs() < 1e-9);
        // Vishkambha (the first yoga) is Saturn's.
        let (_, v) = yoga_vimsottari(0.0, 5.0);
        assert_eq!(v[0].lord, DashaLord::Graha(6));
        assert_eq!(v.len(), 10);
        // Bava (half-tithi 1) is the Sun's; Kimstughna takes the lagna lord's.
        let (_, k) = karana_chaturaseeti(0.0, 7.0, 0);
        assert_eq!(k[0].lord, DashaLord::Graha(0));
        let (_, k) = karana_chaturaseeti(0.0, 1.0, 0);
        assert_eq!(k[0].lord, DashaLord::Graha(6)); // Aries lagna, 10th Capricorn → Saturn
        sums_ok(&k);
    }

    #[test]
    fn kaala_and_chakra_by_time_of_day() {
        // Noon on an equinox: day, 15 ghatis in, a third of the way through
        // the day proper.
        let noon = DayTime {
            since_sunrise: 15.0,
            since_sunset: -15.0,
            day: 30.0,
            night: 30.0,
        };
        let k = kaala(noon);
        assert!((k.iter().map(|x| x.years).sum::<f64>() - 120.0).abs() < 1e-9);
        assert!((k[0].years - 10.0 * 30.0 / 225.0).abs() < 1e-9);
        sums_ok(&k);
        let s = [0, 1, 2, 3, 4, 5, 6, 7, 8];
        // Daytime: from the lagna lord's sign (Aries lagna → Mars in Gemini).
        assert_eq!(chakra(&s, 0, noon)[0].lord, DashaLord::Sign(Rashi::Mithuna));
        let night = DayTime {
            since_sunrise: 45.0,
            since_sunset: 15.0,
            day: 30.0,
            night: 30.0,
        };
        assert_eq!(chakra(&s, 0, night)[0].lord, DashaLord::Sign(Rashi::Mesha));
        let dawn = DayTime {
            since_sunrise: 2.0,
            since_sunset: -28.0,
            day: 30.0,
            night: 30.0,
        };
        assert_eq!(
            chakra(&s, 0, dawn)[0].lord,
            DashaLord::Sign(Rashi::Vrishabha)
        );
    }
}
