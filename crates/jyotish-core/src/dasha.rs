//! Vimshottari dasha — the 120-year nakshatra-based planetary period system.
//!
//! The dasha sequence and starting lord are fixed by the Moon's nakshatra at
//! birth; the balance of the first period is set by how far the Moon has moved
//! through that nakshatra, then the 120-year cycle is laid onto the real
//! calendar as Julian Days.
//!
//! ## Year length
//!
//! A "dasha year" can be reckoned two ways, and the choice shifts far-future
//! period boundaries by months:
//! - **Solar year (~365.25 days)** — the common convention and the **default
//!   in Jagannatha Hora**; used here as the default so results match JHora.
//! - **Savana year (360 days)** — used by *Vedic Astrology: An Integrated
//!   Approach* (VAIA §16), whose author personally prefers it while noting most
//!   scholars use solar years. Available via [`vimshottari_with`].
//!
//! Times are Julian Days (UT); the caller supplies the birth JD and receives
//! period boundaries as JDs.

use crate::graha::Graha;
use crate::nakshatra::{Nakshatra, NakshatraPosition};

/// Solar-year length in days — the default, matching Jagannatha Hora.
pub const SOLAR_YEAR_DAYS: f64 = 365.25;

/// Savana-year length in days — the VAIA (book) convention.
pub const SAVANA_YEAR_DAYS: f64 = 360.0;

/// Default Vimshottari year length (solar), so dates align with Jagannatha Hora.
pub const DEFAULT_YEAR_DAYS: f64 = SOLAR_YEAR_DAYS;

/// Total Vimshottari cycle length, in years.
pub const CYCLE_YEARS: f64 = 120.0;

/// The nine dasha lords in Vimshottari order. The nakshatra lord is
/// `ORDER[nakshatra_index % 9]`, and both mahadashas and antardashas advance
/// cyclically through this list.
const ORDER: [Graha; 9] = [
    Graha::Ketu,
    Graha::Venus,
    Graha::Sun,
    Graha::Moon,
    Graha::Mars,
    Graha::Rahu,
    Graha::Jupiter,
    Graha::Saturn,
    Graha::Mercury,
];

/// A dasha lord's full period length in years.
fn dasha_years(lord: Graha) -> f64 {
    match lord {
        Graha::Ketu => 7.0,
        Graha::Venus => 20.0,
        Graha::Sun => 6.0,
        Graha::Moon => 10.0,
        Graha::Mars => 7.0,
        Graha::Rahu => 18.0,
        Graha::Jupiter => 16.0,
        Graha::Saturn => 19.0,
        Graha::Mercury => 17.0,
    }
}

/// A sub-period (antardasha): a lord and its Julian-Day span.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DashaPeriod {
    pub lord: Graha,
    pub start_jd: f64,
    pub end_jd: f64,
}

/// A major period (mahadasha) with its nine antardashas.
#[derive(Debug, Clone, PartialEq)]
pub struct MahaDasha {
    pub lord: Graha,
    pub start_jd: f64,
    pub end_jd: f64,
    pub antardashas: Vec<DashaPeriod>,
}

// ---------------------------------------------------------------------------
// Nakshatra dasha schemes (Vimshottari and Parashara's conditional dashas)
// ---------------------------------------------------------------------------

/// A nakshatra-based dasha system: a cyclic order of `(lord, period-years)`.
///
/// Two forms are supported. **Cyclic** schemes (`arcs: None`) assign one
/// nakshatra per step: the lord running at birth is found by counting
/// nakshatras from the seed to the Moon's nakshatra, mod the cycle length —
/// Vimshottari and most Parashari conditional dashas. **Grouped** schemes
/// (`arcs: Some(..)`) give each lord a contiguous ecliptic *arc* (Ashtottari,
/// Shashtihayani); the lord and balance come from which arc holds the Moon and
/// how far through it the Moon is.
#[derive(Debug, Clone, Copy)]
pub struct DashaScheme {
    /// Display name, e.g. `"Vimshottari"`.
    pub name: &'static str,
    /// The chart condition under which this dasha is traditionally applicable.
    pub condition: &'static str,
    /// `(lord, full period in years)` in cycle order.
    pub periods: &'static [(Graha, f64)],
    /// Nakshatra the count starts from (cyclic schemes; nominal for grouped).
    pub seed: Nakshatra,
    /// If true, count from the Moon's nakshatra back to the seed (used by
    /// Dwadasottari, whose rule counts "from janma to Revati").
    pub backward: bool,
    /// Grouped schemes only: `(arc-start longitude, arc span)` in degrees,
    /// parallel to `periods`. The arcs tile 360° (they may wrap). `None` for
    /// cyclic schemes.
    pub arcs: Option<&'static [(f64, f64)]>,
    /// Nakshatra→period cycle. `false` (the Sama-dasha default): the cycle
    /// restarts at the seed every 27-nakshatra round (`((nak-seed) mod 27) mod
    /// len`). `true` (Yogini): the cycle is continuous (`(nak-seed) mod len`),
    /// which differs once the Moon sits before the seed because 27 isn't a
    /// multiple of 7 or 8.
    pub absolute_cycle: bool,
}

impl DashaScheme {
    /// Total length of one full cycle, in years.
    pub fn total_years(&self) -> f64 {
        self.periods.iter().map(|(_, y)| y).sum()
    }

    fn len(&self) -> usize {
        self.periods.len()
    }

    fn index_of(&self, lord: Graha) -> usize {
        self.periods
            .iter()
            .position(|(g, _)| *g == lord)
            .expect("lord belongs to this dasha scheme")
    }

    /// `(index of the starting lord in `periods`, fraction of that period
    /// already elapsed at birth)`, from the seed-point's sidereal longitude,
    /// counting from a given seed nakshatra in the given direction. `seed` and
    /// `backward` override the scheme's defaults (for JHora-style experiments:
    /// shifted nakshatra ownership / antizodiacal reckoning).
    fn start_from(&self, moon_longitude: f64, seed: Nakshatra, backward: bool) -> (usize, f64) {
        // Grouped schemes: the arc holding the Moon is the one whose start is
        // the nearest below it (smallest forward distance); the balance is the
        // fraction through that arc. Choosing the minimum distance puts an exact
        // boundary in the arc that starts there. Seed/direction don't apply.
        if let Some(arcs) = self.arcs {
            let l = moon_longitude.rem_euclid(360.0);
            let mut best = 0usize;
            let mut best_d = f64::INFINITY;
            for (i, &(start, _)) in arcs.iter().enumerate() {
                let d = (l - start).rem_euclid(360.0);
                if d < best_d {
                    best_d = d;
                    best = i;
                }
            }
            return (best, best_d / arcs[best].1);
        }
        let np = NakshatraPosition::from_longitude(moon_longitude);
        let nak = np.nakshatra.index() as i32;
        let seed = seed.index() as i32;
        let len = self.len() as i32;
        let raw = if backward { seed - nak } else { nak - seed };
        // The Sama dashas restart the cycle at the seed each 27-nakshatra round
        // (mod 27 first, then mod len — matching JHora/PyJHora). Yogini instead
        // uses a continuous cycle. The two agree only when the Moon is at or
        // after the seed (or when len divides 27, e.g. Vimshottari's 9).
        let index = if self.absolute_cycle {
            raw.rem_euclid(len)
        } else {
            raw.rem_euclid(27) % len
        };
        (index as usize, np.fraction)
    }
}

/// Vimshottari (120 years) — the primary nakshatra dasha.
pub const VIMSHOTTARI: DashaScheme = DashaScheme {
    name: "Vimshottari",
    condition: "The primary nakshatra dasha — always applicable.",
    // Listed from the Sun (Krittika) to match JHora's seed display; the 9-lord
    // cycle is the same as the zodiacal Ketu-first order, just rotated.
    periods: &[
        (Graha::Sun, 6.0),
        (Graha::Moon, 10.0),
        (Graha::Mars, 7.0),
        (Graha::Rahu, 18.0),
        (Graha::Jupiter, 16.0),
        (Graha::Saturn, 19.0),
        (Graha::Mercury, 17.0),
        (Graha::Ketu, 7.0),
        (Graha::Venus, 20.0),
    ],
    seed: Nakshatra::Krittika,
    backward: false,
    arcs: None,
    absolute_cycle: false,
};

/// Dwisaptati Sama (72) — lagna lord in 7th, or 7th lord in lagna.
pub const DWISAPTATI_SAMA: DashaScheme = DashaScheme {
    name: "Dwisaptati Sama",
    condition: "Lagna lord in the 7th, or the 7th lord in lagna.",
    periods: &[
        (Graha::Sun, 9.0),
        (Graha::Moon, 9.0),
        (Graha::Mars, 9.0),
        (Graha::Mercury, 9.0),
        (Graha::Jupiter, 9.0),
        (Graha::Venus, 9.0),
        (Graha::Saturn, 9.0),
        (Graha::Rahu, 9.0),
    ],
    seed: Nakshatra::Mula,
    backward: false,
    arcs: None,
    absolute_cycle: false,
};

/// Shattrimsa Sama (36) — day birth + Sun's hora, or night birth + Moon's hora.
pub const SHATTRIMSA_SAMA: DashaScheme = DashaScheme {
    name: "Shattrimsa Sama",
    condition: "Lagna in Sun's hora in daytime, or Moon's hora at night.",
    // Periods increase 1..8 (Moon..Rahu), summing to 36 — not equal, despite
    // "sama" (Chugh, Conditional Dasas of Sage Parasara, Table 4.1). Ketu is
    // omitted; the lords follow weekday order (as in Yogini dasa).
    periods: &[
        (Graha::Moon, 1.0),
        (Graha::Sun, 2.0),
        (Graha::Jupiter, 3.0),
        (Graha::Mars, 4.0),
        (Graha::Mercury, 5.0),
        (Graha::Saturn, 6.0),
        (Graha::Venus, 7.0),
        (Graha::Rahu, 8.0),
    ],
    seed: Nakshatra::Shravana,
    backward: false,
    arcs: None,
    absolute_cycle: false,
};

/// Dwadasottari (112) — lagna in Taurus/Libra navamsa. Counts janma→Revati.
pub const DWADASOTTARI: DashaScheme = DashaScheme {
    name: "Dwadasottari",
    condition: "Lagna in a navamsa of Venus (Taurus or Libra navamsa).",
    periods: &[
        (Graha::Sun, 7.0),
        (Graha::Jupiter, 9.0),
        (Graha::Ketu, 11.0),
        (Graha::Mercury, 13.0),
        (Graha::Rahu, 15.0),
        (Graha::Mars, 17.0),
        (Graha::Saturn, 19.0),
        (Graha::Moon, 21.0),
    ],
    seed: Nakshatra::Revati,
    backward: true,
    arcs: None,
    absolute_cycle: false,
};

/// Chaturashiti Sama (84) — 10th lord in the 10th house.
pub const CHATURASHITI_SAMA: DashaScheme = DashaScheme {
    name: "Chaturashiti Sama",
    condition: "The 10th lord placed in the 10th house.",
    periods: &[
        (Graha::Sun, 12.0),
        (Graha::Moon, 12.0),
        (Graha::Mars, 12.0),
        (Graha::Mercury, 12.0),
        (Graha::Jupiter, 12.0),
        (Graha::Venus, 12.0),
        (Graha::Saturn, 12.0),
    ],
    seed: Nakshatra::Swati,
    backward: false,
    arcs: None,
    absolute_cycle: false,
};

/// Shatabdika (100) — vargottama lagna (same sign in rasi and navamsa).
pub const SHATABDIKA: DashaScheme = DashaScheme {
    name: "Shatabdika",
    condition: "Vargottama lagna — same sign in rasi and navamsa.",
    periods: &[
        (Graha::Sun, 5.0),
        (Graha::Moon, 5.0),
        (Graha::Venus, 10.0),
        (Graha::Mercury, 10.0),
        (Graha::Jupiter, 20.0),
        (Graha::Mars, 20.0),
        (Graha::Saturn, 30.0),
    ],
    seed: Nakshatra::Revati,
    backward: false,
    arcs: None,
    absolute_cycle: false,
};

/// Shodasottari (116) — Krishna paksha + Moon's hora, or Shukla + Sun's hora.
pub const SHODASOTTARI: DashaScheme = DashaScheme {
    name: "Shodasottari",
    condition: "Lagna in Sun's hora in Sukla paksha, or Moon's hora in Krishna paksha.",
    periods: &[
        (Graha::Sun, 11.0),
        (Graha::Mars, 12.0),
        (Graha::Jupiter, 13.0),
        (Graha::Saturn, 14.0),
        (Graha::Ketu, 15.0),
        (Graha::Moon, 16.0),
        (Graha::Mercury, 17.0),
        (Graha::Venus, 18.0),
    ],
    seed: Nakshatra::Pushya,
    backward: false,
    arcs: None,
    absolute_cycle: false,
};

/// Panchottari (105) — Cancer lagna with Cancer dwadasamsa lagna.
pub const PANCHOTTARI: DashaScheme = DashaScheme {
    name: "Panchottari",
    condition: "Lagna in Cancer dwadasamsa (lagna between Cancer 0° and 2°30′).",
    periods: &[
        (Graha::Sun, 12.0),
        (Graha::Mercury, 13.0),
        (Graha::Saturn, 14.0),
        (Graha::Mars, 15.0),
        (Graha::Venus, 16.0),
        (Graha::Moon, 17.0),
        (Graha::Jupiter, 18.0),
    ],
    seed: Nakshatra::Anuradha,
    backward: false,
    arcs: None,
    absolute_cycle: false,
};

// One nakshatra span, 13°20′, as an exact fraction to keep the arc boundaries
// on nakshatra lines without rounding drift.
const NAK: f64 = 40.0 / 3.0;

/// Ashtottari (108) — grouped dasha (Ardra-adi). Each lord owns a contiguous
/// arc; balance is measured over the whole arc (Chugh, Table 10.2). Ketu gets
/// no period.
pub const ASHTOTTARI: DashaScheme = DashaScheme {
    name: "Ashtottari",
    condition: "Rahu in a quadrant/trine from lagna lord, but not in lagna.",
    periods: &[
        (Graha::Sun, 6.0),
        (Graha::Moon, 15.0),
        (Graha::Mars, 8.0),
        (Graha::Mercury, 17.0),
        (Graha::Saturn, 10.0),
        (Graha::Jupiter, 19.0),
        (Graha::Rahu, 12.0),
        (Graha::Venus, 21.0),
    ],
    seed: Nakshatra::Ardra,
    backward: false,
    // (arc-start, span); parallel to `periods`. Sun starts at Ardra (nak 6).
    arcs: Some(&[
        (5.0 * NAK, 4.0 * NAK),  // Sun:     Ardra..Aslesha   (66°40′, 53°20′)
        (9.0 * NAK, 3.0 * NAK),  // Moon:    Magha..U.Phalguni (120°, 40°)
        (12.0 * NAK, 4.0 * NAK), // Mars:    Hasta..Vishakha  (160°, 53°20′)
        (16.0 * NAK, 3.0 * NAK), // Mercury: Anuradha..Moola  (213°20′, 40°)
        (19.0 * NAK, 3.0 * NAK), // Saturn:  P.Ashadha..Shravana (253°20′, 40°)
        (22.0 * NAK, 3.0 * NAK), // Jupiter: Dhanishta..P.Bhadra (293°20′, 40°)
        (25.0 * NAK, 4.0 * NAK), // Rahu:    U.Bhadra..Bharani (333°20′, 53°20′)
        (2.0 * NAK, 3.0 * NAK),  // Venus:   Krittika..Mrigashira (26°40′, 40°)
    ]),
    absolute_cycle: false,
};

/// Shashtihayani / Shashtisama (60) — grouped dasha with Sun in the lagna. Uses
/// 28 nakshatras: Abhijit (276°40′–280°53′20″) starts Saturn's arc, so the arcs
/// are not all nakshatra-aligned (Chugh, Table 11.2). Ketu gets no period.
pub const SHASHTIHAYANI: DashaScheme = DashaScheme {
    name: "Shashtihayani",
    condition: "The Sun in the ascendant (lagna).",
    periods: &[
        (Graha::Jupiter, 10.0),
        (Graha::Sun, 10.0),
        (Graha::Mars, 10.0),
        (Graha::Moon, 6.0),
        (Graha::Mercury, 6.0),
        (Graha::Venus, 6.0),
        (Graha::Saturn, 6.0),
        (Graha::Rahu, 6.0),
    ],
    seed: Nakshatra::Ashwini,
    backward: false,
    // (arc-start, span); parallel to `periods`. Venus's arc is cut short at
    // Abhijit (276°40′), which opens Saturn's 30° arc.
    arcs: Some(&[
        (0.0, 3.0 * NAK),         // Jupiter: Ashwini..Krittika (0°, 40°)
        (3.0 * NAK, 4.0 * NAK),   // Sun:     Rohini..Punarvasu (40°, 53°20′)
        (7.0 * NAK, 3.0 * NAK),   // Mars:    Pushya..Magha     (93°20′, 40°)
        (10.0 * NAK, 4.0 * NAK),  // Moon:    P.Phalguni..Chitra (133°20′, 53°20′)
        (14.0 * NAK, 3.0 * NAK),  // Mercury: Swati..Anuradha   (186°40′, 40°)
        (17.0 * NAK, 50.0),       // Venus:   Jyeshtha..(pre-Abhijit) (226°40′, 50°)
        (830.0 / 3.0, 30.0),      // Saturn:  Abhijit..Dhanishta (276°40′, 30°)
        (920.0 / 3.0, 4.0 * NAK), // Rahu:    Shatabhisha..Revati (306°40′, 53°20′)
    ]),
    absolute_cycle: false,
};

/// Yogini (36) — the eight yoginis, each a graha, running 1..8 years. A widely
/// used nakshatra dasha; the starting yogini is `(nakshatra + 3) mod 8`, so
/// Mangala (Moon) begins at Ardra.
pub const YOGINI: DashaScheme = DashaScheme {
    name: "Yogini",
    condition: "A widely-used 36-year dasha of the eight yoginis.",
    periods: &[
        (Graha::Moon, 1.0),    // Mangala
        (Graha::Sun, 2.0),     // Pingala
        (Graha::Jupiter, 3.0), // Dhanya
        (Graha::Mars, 4.0),    // Bhramari
        (Graha::Mercury, 5.0), // Bhadrika
        (Graha::Saturn, 6.0),  // Ulka
        (Graha::Venus, 7.0),   // Siddha
        (Graha::Rahu, 8.0),    // Sankata
    ],
    seed: Nakshatra::Ardra,
    backward: false,
    arcs: None,
    absolute_cycle: true,
};

/// All nakshatra-dasha schemes, Vimshottari first.
pub const SCHEMES: &[&DashaScheme] = &[
    &VIMSHOTTARI,
    &DWISAPTATI_SAMA,
    &SHATTRIMSA_SAMA,
    &DWADASOTTARI,
    &CHATURASHITI_SAMA,
    &SHATABDIKA,
    &SHODASOTTARI,
    &PANCHOTTARI,
    &ASHTOTTARI,
    &SHASHTIHAYANI,
    &YOGINI,
];

/// Look up a scheme by its `name`.
pub fn scheme_by_name(name: &str) -> Option<&'static DashaScheme> {
    SCHEMES.iter().copied().find(|s| s.name == name)
}

/// Divide a mahadasha of `maha_lord` (starting at `start_jd`) into its nine
/// antardashas, beginning with the mahadasha lord.
fn antardashas(
    maha_order_index: usize,
    maha_lord: Graha,
    start_jd: f64,
    year_days: f64,
) -> Vec<DashaPeriod> {
    let maha_years = dasha_years(maha_lord);
    let mut periods = Vec::with_capacity(9);
    let mut cursor = start_jd;
    for j in 0..9 {
        let sub = ORDER[(maha_order_index + j) % 9];
        // AD length = (maha_years * sub_years / 120) years, in days.
        let days = maha_years * dasha_years(sub) / CYCLE_YEARS * year_days;
        let end = cursor + days;
        periods.push(DashaPeriod {
            lord: sub,
            start_jd: cursor,
            end_jd: end,
        });
        cursor = end;
    }
    periods
}

/// Compute the Vimshottari mahadasha sequence for a birth using the default
/// (solar) year length, so dates align with Jagannatha Hora.
///
/// `moon_longitude` is the Moon's sidereal ecliptic longitude in degrees;
/// `birth_jd` is the birth moment as a Julian Day (UT).
pub fn vimshottari(moon_longitude: f64, birth_jd: f64) -> Vec<MahaDasha> {
    vimshottari_with(moon_longitude, birth_jd, DEFAULT_YEAR_DAYS)
}

/// Like [`vimshottari`], but with an explicit dasha-year length in days (e.g.
/// [`SOLAR_YEAR_DAYS`] or [`SAVANA_YEAR_DAYS`]) — one full 120-year cycle of
/// nine mahadashas, each with its antardashas.
///
/// The first mahadasha (the nakshatra lord's) begins *before* birth by its
/// already-elapsed portion.
pub fn vimshottari_with(moon_longitude: f64, birth_jd: f64, year_days: f64) -> Vec<MahaDasha> {
    let np = NakshatraPosition::from_longitude(moon_longitude);
    let order_start = np.nakshatra.index() % 9;
    let first_lord = ORDER[order_start];

    // The first mahadasha started when the Moon entered its nakshatra; only the
    // unelapsed fraction remains after birth.
    let elapsed_days = dasha_years(first_lord) * np.fraction * year_days;
    let mut cursor = birth_jd - elapsed_days;

    let mut mahadashas = Vec::with_capacity(9);
    for k in 0..9 {
        let order_index = (order_start + k) % 9;
        let lord = ORDER[order_index];
        let start = cursor;
        let end = start + dasha_years(lord) * year_days;
        mahadashas.push(MahaDasha {
            lord,
            start_jd: start,
            end_jd: end,
            antardashas: antardashas(order_index, lord, start, year_days),
        });
        cursor = end;
    }
    mahadashas
}

/// Smallest signed angular difference `a - b` in degrees, within `(-180, 180]`.
fn ang_diff(a: f64, b: f64) -> f64 {
    let mut d = (a - b) % 360.0;
    if d > 180.0 {
        d -= 360.0;
    } else if d <= -180.0 {
        d += 360.0;
    }
    d
}

/// Julian Day at which the Sun's sidereal longitude reaches `target_mod`
/// (degrees, `[0, 360)`), searching from `guess`. Newton iteration on the
/// mean solar rate; `guess` is within ~3 days of the root, so the Sun moves
/// under 3° and the residual is unambiguous.
fn solar_time<F: Fn(f64) -> f64>(target_mod: f64, guess: f64, sun_at: &F) -> f64 {
    const MEAN_DEG_PER_DAY: f64 = 360.0 / 365.2564; // sidereal
    let mut jd = guess;
    for _ in 0..8 {
        let res = ang_diff(target_mod, sun_at(jd));
        if res.abs() < 1e-7 {
            break;
        }
        jd += res / MEAN_DEG_PER_DAY;
    }
    jd
}

/// A dasha period at any level of the hierarchy (mahadasha, antardasha,
/// pratyantardasha, …). It is located by its cumulative-dasha-year span
/// `[span_start, span_end]` from the dasha epoch — which also lets it be
/// subdivided further — and carries its resolved Julian-Day bounds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DashaSpan {
    pub lord: Graha,
    /// Cumulative dasha-years from the epoch at the start of this period.
    pub span_start: f64,
    /// Cumulative dasha-years from the epoch at the end of this period.
    pub span_end: f64,
    pub start_jd: f64,
    pub end_jd: f64,
}

/// A nakshatra dasha for one birth using the Sun's **actual (non-uniform)
/// How a nakshatra dasha is reckoned beyond its seed (JHora's nakshatra dasa
/// options): the antardasa order, and Vimshottari's antizodiacal variant.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Reckoning {
    /// Antardasa order within a period of lord F (cycle … A..H …):
    /// 0 F,G,H,A… (from the lord, forward); 1 F,E,D… (from the lord,
    /// backward); 2 G,H,A… (next lord, forward); 3 G,F,E… (next lord,
    /// backward); 4 E,F,G… (previous lord, forward); 5 E,D,C… (previous lord,
    /// backward).
    pub antar_order: u8,
    /// Reckon everything antizodiacally: the same first lord, its balance taken
    /// as the Moon's progress through the nakshatra, and the mahadashas and
    /// antardashas running backward through the cycle.
    pub antizodiacal: bool,
}

impl Reckoning {
    /// The cycle index of the `k`th sub-period of a period whose lord sits at
    /// `index` in a cycle of `n` (JHora's antardasa sequencing).
    pub fn sub_index(self, index: usize, k: usize, n: usize) -> usize {
        let (i, k) = (
            index as i64,
            if self.antizodiacal {
                -(k as i64)
            } else {
                k as i64
            },
        );
        let j = match self.antar_order {
            1 => i - k,
            2 => i + 1 + k,
            3 => i - k + 1,
            4 => i - 1 + k,
            5 => i - k - 1,
            _ => i + k,
        };
        j.rem_euclid(n as i64) as usize
    }
}

/// sidereal motion** for period lengths — the "actual solar year" method,
/// matching Jagannatha Hora. Works for any [`DashaScheme`] (Vimshottari or a
/// conditional dasha). Supports lazy drill-down to any depth: compute the
/// [`TrueDasha::mahadashas`] top level, then [`TrueDasha::subdivide`] any period
/// into its sub-periods on demand.
///
/// `sun_at(jd)` must return the Sun's sidereal ecliptic longitude (degrees) at
/// Julian Day `jd` (UT). One dasha-year is one full solar revolution.
pub struct TrueDasha<F: Fn(f64) -> f64> {
    scheme: &'static DashaScheme,
    /// Index in `scheme.periods` of the mahadasha running at birth.
    start_index: usize,
    /// How far through its nakshatra the seed point is (0..1).
    fraction: f64,
    reckoning: Reckoning,
    /// Dasha-years already elapsed within the first mahadasha at birth.
    elapsed: f64,
    sun0: f64,
    birth_jd: f64,
    sun_at: F,
    /// When set, the whole cycle is consolidated into this many days (an annual
    /// chart, e.g. Tithi Pravesha / Mudda): one cycle on a linear timeline
    /// instead of the natal multi-decade span driven by the Sun's real travel.
    annual_days: Option<f64>,
}

impl<F: Fn(f64) -> f64> TrueDasha<F> {
    /// Build the context from a scheme, the natal sidereal Moon longitude, and
    /// the birth JD (UT), using the scheme's own seed nakshatra and direction.
    pub fn new(
        scheme: &'static DashaScheme,
        moon_longitude: f64,
        birth_jd: f64,
        sun_at: F,
    ) -> Self {
        Self::new_with(
            scheme,
            moon_longitude,
            birth_jd,
            sun_at,
            scheme.seed,
            scheme.backward,
        )
    }

    /// Like [`new`](Self::new) but with an explicit seed nakshatra and direction,
    /// overriding the scheme's defaults (shifted nakshatra ownership /
    /// antizodiacal reckoning). `moon_longitude` is the seed-point longitude,
    /// which may be taken from any body in any divisional chart.
    pub fn new_with(
        scheme: &'static DashaScheme,
        moon_longitude: f64,
        birth_jd: f64,
        sun_at: F,
        seed: Nakshatra,
        backward: bool,
    ) -> Self {
        let (start_index, fraction) = scheme.start_from(moon_longitude, seed, backward);
        let elapsed = scheme.periods[start_index].1 * fraction;
        let sun0 = sun_at(birth_jd);
        TrueDasha {
            scheme,
            start_index,
            fraction,
            reckoning: Reckoning::default(),
            elapsed,
            sun0,
            birth_jd,
            sun_at,
            annual_days: None,
        }
    }

    /// Apply an antardasa order and (Vimshottari) antizodiacal reckoning. In
    /// antizodiacal reckoning the first lord's elapsed share is what remains of
    /// the nakshatra, since the dasha runs back through it.
    pub fn reckoned(mut self, reckoning: Reckoning) -> Self {
        self.reckoning = reckoning;
        if reckoning.antizodiacal {
            self.elapsed = self.scheme.periods[self.start_index].1 * (1.0 - self.fraction);
        }
        self
    }

    /// Consolidate the entire cycle into `year_days` (an annual chart such as
    /// Tithi Pravesha): one cycle on a linear timeline. `birth_jd` is the
    /// annual-chart moment.
    pub fn consolidated(mut self, year_days: f64) -> Self {
        self.annual_days = Some(year_days);
        self
    }

    /// JD at which `cumulative` dasha-years (from the epoch) have passed, from
    /// the Sun's real travel since birth.
    fn boundary(&self, cumulative: f64) -> f64 {
        // Annual (consolidated) charts run one cycle on a linear timeline that
        // spans `year_days` (this annual chart to the next). The chart moment
        // sits `elapsed` into the first period, so — like JHora — the running
        // lord's full period brackets the moment (a balance), not starts at it.
        if let Some(year_days) = self.annual_days {
            return self.birth_jd
                + (cumulative - self.elapsed) / self.scheme.total_years() * year_days;
        }
        let revolutions = cumulative - self.elapsed;
        let guess = self.birth_jd + revolutions * SOLAR_YEAR_DAYS;
        let target = (self.sun0 + revolutions * 360.0).rem_euclid(360.0);
        solar_time(target, guess, &self.sun_at)
    }

    /// The mahadashas — the top level of the hierarchy, one per lord in the
    /// scheme, in cycle order starting from the lord running at birth.
    pub fn mahadashas(&self) -> Vec<DashaSpan> {
        let n = self.scheme.len();
        let mut out = Vec::new();
        let mut cum = 0.0;
        let mut k = 0;
        // Annual (consolidated) charts show exactly one cycle scaled to the
        // year. Natal charts repeat the cycle to cover a ~120-year span, so
        // shorter dashas (e.g. Shattrimsa's 36 years) don't run out within a
        // lifetime (Vimshottari is exactly one cycle either way).
        let limit = self
            .annual_days
            .map_or(CYCLE_YEARS, |_| self.scheme.total_years());
        while cum < limit - 1e-9 {
            let index = if self.reckoning.antizodiacal {
                (self.start_index as i64 - k as i64).rem_euclid(n as i64) as usize
            } else {
                (self.start_index + k) % n
            };
            let (lord, years) = self.scheme.periods[index];
            out.push(DashaSpan {
                lord,
                span_start: cum,
                span_end: cum + years,
                start_jd: self.boundary(cum),
                end_jd: self.boundary(cum + years),
            });
            cum += years;
            k += 1;
        }
        out
    }

    /// The sub-periods of a period `[span_start, span_end]` ruled by `lord`.
    /// Sub-periods follow the [`Reckoning`]'s order (by default beginning with
    /// `lord` and proceeding in the scheme's cycle order), each taking its lord's share (`lord_years / total`) of the parent's
    /// duration. Applying this to a mahadasha yields antardashas, to an
    /// antardasha yields pratyantardashas, and so on without limit.
    pub fn subdivide(&self, span_start: f64, span_end: f64, lord: Graha) -> Vec<DashaSpan> {
        let n = self.scheme.len();
        let total = self.scheme.total_years();
        let duration = span_end - span_start;
        let start_idx = self.scheme.index_of(lord);
        let mut out = Vec::with_capacity(n);
        let mut cum = span_start;
        for i in 0..n {
            let (sub, sub_full) = self.scheme.periods[self.reckoning.sub_index(start_idx, i, n)];
            let sub_years = sub_full / total * duration;
            let s = cum;
            let e = cum + sub_years;
            out.push(DashaSpan {
                lord: sub,
                span_start: s,
                span_end: e,
                start_jd: self.boundary(s),
                end_jd: self.boundary(e),
            });
            cum = e;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rashi::Rashi;

    fn at(rashi: Rashi, degree: f64) -> f64 {
        rashi.index() as f64 * 30.0 + degree
    }

    #[test]
    fn antardasa_orders_follow_jhora() {
        // Mahadasha lord at index 5 ("F") of an 8-lord cycle A..H.
        let seq = |antar_order, antizodiacal| {
            (0..8)
                .map(|k| {
                    Reckoning {
                        antar_order,
                        antizodiacal,
                    }
                    .sub_index(5, k, 8)
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(seq(0, false), [5, 6, 7, 0, 1, 2, 3, 4]); // F, G, H, A…
        assert_eq!(seq(1, false), [5, 4, 3, 2, 1, 0, 7, 6]); // F, E, D…
        assert_eq!(seq(2, false), [6, 7, 0, 1, 2, 3, 4, 5]); // G, H, A…
        assert_eq!(seq(3, false), [6, 5, 4, 3, 2, 1, 0, 7]); // G, F, E…
        assert_eq!(seq(4, false), [4, 5, 6, 7, 0, 1, 2, 3]); // E, F, G…
        assert_eq!(seq(5, false), [4, 3, 2, 1, 0, 7, 6, 5]); // E, D, C…
                                                             // Antizodiacal reckoning reverses the direction.
        assert_eq!(seq(0, true), seq(1, false));
    }

    #[test]
    fn antizodiacal_runs_back_with_the_complementary_balance() {
        let sun = |jd: f64| ((jd - 2_451_545.0) * 360.0 / SOLAR_YEAR_DAYS).rem_euclid(360.0);
        // A quarter into Ashwini (Ketu): forward, a quarter of Ketu has gone;
        // antizodiacally three quarters have, and Ketu is followed by Mercury.
        let moon = 360.0 / 27.0 / 4.0;
        let fwd = TrueDasha::new(&VIMSHOTTARI, moon, 2_451_545.0, sun).mahadashas();
        let back = TrueDasha::new(&VIMSHOTTARI, moon, 2_451_545.0, sun)
            .reckoned(Reckoning {
                antar_order: 0,
                antizodiacal: true,
            })
            .mahadashas();
        assert_eq!(fwd[0].lord, Graha::Ketu);
        assert_eq!(back[0].lord, Graha::Ketu);
        assert_eq!(fwd[1].lord, Graha::Venus);
        assert_eq!(back[1].lord, Graha::Mercury);
        let left = |m: &[DashaSpan]| (m[0].end_jd - 2_451_545.0) / SOLAR_YEAR_DAYS;
        assert!((left(&fwd) - 7.0 * 0.75).abs() < 0.01, "{}", left(&fwd));
        assert!((left(&back) - 7.0 * 0.25).abs() < 0.01, "{}", left(&back));
    }

    #[test]
    fn nakshatra_start_gives_full_ketu_period() {
        // 0° Aries = start of Ashwini (Ketu). Nothing elapsed, so the first
        // mahadasha is a full 7 years and starts exactly at birth.
        let md = vimshottari(0.0, 2_451_545.0);
        assert_eq!(md[0].lord, Graha::Ketu);
        assert!((md[0].start_jd - 2_451_545.0).abs() < 1e-6);
        assert!((md[0].end_jd - md[0].start_jd - 7.0 * SOLAR_YEAR_DAYS).abs() < 1e-6);
        // Next is Venus for 20 years.
        assert_eq!(md[1].lord, Graha::Venus);
        assert!((md[1].end_jd - md[1].start_jd - 20.0 * SOLAR_YEAR_DAYS).abs() < 1e-6);
    }

    #[test]
    fn full_cycle_is_120_years() {
        let md = vimshottari(at(Rashi::Kumbha, 2.0 + 23.0 / 60.0), 2_451_662.0);
        assert_eq!(md.len(), 9);
        let total = md.last().unwrap().end_jd - md[0].start_jd;
        assert!(
            (total - 120.0 * SOLAR_YEAR_DAYS).abs() < 1e-6,
            "cycle was {total} days"
        );
    }

    #[test]
    fn default_matches_solar_and_differs_from_savana() {
        let moon = at(Rashi::Kumbha, 2.0 + 23.0 / 60.0);
        let birth = 2_451_662.0;
        let default = vimshottari(moon, birth);
        let solar = vimshottari_with(moon, birth, SOLAR_YEAR_DAYS);
        let savana = vimshottari_with(moon, birth, SAVANA_YEAR_DAYS);
        // The default is the solar convention.
        assert_eq!(default.last().unwrap().end_jd, solar.last().unwrap().end_jd);
        // Solar periods run longer, so the cycle ends later than savana.
        assert!(solar.last().unwrap().end_jd > savana.last().unwrap().end_jd);
    }

    // VAIA Example 50 (savana convention): Moon at 2°23' Aquarius. Dhanishtha
    // lord is Mars, and the balance of the Mars mahadasha at birth is
    // 7 × 0.32125 = 2.24875 years.
    #[test]
    fn vaia_example_50_mars_balance() {
        let birth = 2_451_662.9097; // arbitrary birth JD; balance is independent of it
        let md = vimshottari_with(
            at(Rashi::Kumbha, 2.0 + 23.0 / 60.0),
            birth,
            SAVANA_YEAR_DAYS,
        );
        assert_eq!(md[0].lord, Graha::Mars);
        let balance_days = md[0].end_jd - birth;
        let expected = 2.24875 * SAVANA_YEAR_DAYS; // 809.55 days
        assert!(
            (balance_days - expected).abs() < 0.05,
            "Mars balance was {balance_days} days, expected {expected}"
        );
        // The mahadasha after Mars is Rahu (18 years).
        assert_eq!(md[1].lord, Graha::Rahu);
        assert!((md[1].end_jd - md[1].start_jd - 18.0 * SAVANA_YEAR_DAYS).abs() < 1e-6);
    }

    // Seed nakshatras per the standard reference (deity in comments).
    #[test]
    fn seed_nakshatras_match_reference() {
        let expected = [
            ("Vimshottari", Nakshatra::Krittika),     // Sun
            ("Dwisaptati Sama", Nakshatra::Mula),     // Nirriti
            ("Shattrimsa Sama", Nakshatra::Shravana), // Vishnu
            ("Dwadasottari", Nakshatra::Revati),      // Pushan
            ("Chaturashiti Sama", Nakshatra::Swati),  // Vayu
            ("Shatabdika", Nakshatra::Revati),        // Pushan
            ("Shodasottari", Nakshatra::Pushya),      // Jupiter
            ("Panchottari", Nakshatra::Anuradha),     // Mitra
            ("Ashtottari", Nakshatra::Ardra),         // Rudra
            ("Shashtihayani", Nakshatra::Ashwini),    // Ashwins
        ];
        for (name, seed) in expected {
            assert_eq!(scheme_by_name(name).unwrap().seed, seed, "{name} seed");
        }
    }

    #[test]
    fn conditional_scheme_totals_are_correct() {
        let expected = [
            ("Vimshottari", 120.0, 9),
            ("Dwisaptati Sama", 72.0, 8),
            ("Shattrimsa Sama", 36.0, 8),
            ("Dwadasottari", 112.0, 8),
            ("Chaturashiti Sama", 84.0, 7),
            ("Shatabdika", 100.0, 7),
            ("Shodasottari", 116.0, 8),
            ("Panchottari", 105.0, 7),
            ("Ashtottari", 108.0, 8),
            ("Shashtihayani", 60.0, 8),
        ];
        for (name, total, count) in expected {
            let s = scheme_by_name(name).unwrap_or_else(|| panic!("missing {name}"));
            assert!((s.total_years() - total).abs() < 1e-9, "{name} total");
            assert_eq!(s.periods.len(), count, "{name} count");
        }
    }

    #[test]
    fn grouped_arcs_tile_360() {
        // Spans summing to 360° plus no-gaps (every longitude in ≥1 arc) implies
        // an exact tiling (a real overlap would force a gap to keep the sum).
        for name in ["Ashtottari", "Shashtihayani"] {
            let arcs = scheme_by_name(name).unwrap().arcs.unwrap();
            let sum: f64 = arcs.iter().map(|(_, span)| span).sum();
            assert!((sum - 360.0).abs() < 1e-9, "{name} spans sum to {sum}");
            for deg in 0..3600 {
                let l = deg as f64 / 10.0;
                let hits = arcs
                    .iter()
                    .filter(|(start, span)| (l - start).rem_euclid(360.0) < *span)
                    .count();
                assert!(hits >= 1, "{name} at {l}° is in no arc (gap)");
            }
        }
    }

    #[test]
    fn grouped_dasha_matches_book_examples() {
        // Chugh's worked examples for the two grouped dashas.
        let sidereal_year = 365.2564;
        let rate = 360.0 / sidereal_year;
        let birth = 2_451_545.0;
        let uniform = |jd: f64| (100.0 + (jd - birth) * rate).rem_euclid(360.0);

        // Ashtottari, Moon at 6s18°20′ (198°20′) → Mars, balance 2.25 y.
        let asht = scheme_by_name("Ashtottari").unwrap();
        let td = TrueDasha::new(asht, 6.0 * 30.0 + 18.0 + 20.0 / 60.0, birth, uniform);
        let md = td.mahadashas();
        assert_eq!(md[0].lord, Graha::Mars);
        let bal = (md[0].end_jd - birth) / sidereal_year;
        assert!((bal - 2.25).abs() < 1e-3, "Ashtottari Mars balance {bal}");
        // First cycle (8 lords) spans the scheme's 108-year total; it then repeats.
        assert!((md[7].end_jd - md[0].start_jd - 108.0 * sidereal_year).abs() < 1e-2);
        assert_eq!(md[8].lord, md[0].lord, "cycle repeats after 108 years");

        // Shashtihayani, Moon at 9s26°11′ (296°11′) → Saturn, balance 2Y1M5D
        // (≈2.0967 y); the Moon is in Dhanishta, inside Saturn's Abhijit-led arc.
        let sha = scheme_by_name("Shashtihayani").unwrap();
        let td = TrueDasha::new(sha, 9.0 * 30.0 + 26.0 + 11.0 / 60.0, birth, uniform);
        let md = td.mahadashas();
        assert_eq!(md[0].lord, Graha::Saturn);
        let bal = (md[0].end_jd - birth) / sidereal_year;
        assert!(
            (bal - 2.0967).abs() < 2e-3,
            "Shashtihayani Saturn balance {bal}"
        );
    }

    #[test]
    fn conditional_dasha_cycle_tiles_and_sums() {
        // For a conditional scheme, mahadashas are contiguous and span the
        // scheme's total (with a uniform Sun so a dasha-year is one revolution).
        let sidereal_year = 365.2564;
        let rate = 360.0 / sidereal_year;
        let birth = 2_451_545.0;
        let uniform = |jd: f64| (100.0 + (jd - birth) * rate).rem_euclid(360.0);
        let scheme = scheme_by_name("Shodasottari").unwrap();
        let td = TrueDasha::new(scheme, at(Rashi::Mithuna, 11.0), birth, uniform);
        let md = td.mahadashas();
        // The 8-lord cycle repeats to fill ~120 years, so there are more than 8,
        // and the 9th mahadasha restarts the cycle at the 116-year boundary.
        assert!(md.len() > 8, "cycle should repeat past one 116y run");
        assert_eq!(
            md[8].lord, md[0].lord,
            "9th mahadasha repeats the first lord"
        );
        assert!(
            (md[8].span_start - 116.0).abs() < 1e-9,
            "cycle repeats at 116 years"
        );
        for w in md.windows(2) {
            assert!((w[0].end_jd - w[1].start_jd).abs() < 1e-4);
        }
        // The first cycle spans the scheme's 116-year total.
        let cycle = md[7].end_jd - md[0].start_jd;
        assert!(
            (cycle - 116.0 * sidereal_year).abs() < 1e-2,
            "cycle {cycle}"
        );
        // Antardashas of the first mahadasha tile it and begin with its lord.
        let ad = td.subdivide(md[0].span_start, md[0].span_end, md[0].lord);
        assert_eq!(ad.len(), 8);
        assert_eq!(ad[0].lord, md[0].lord);
        assert!((ad[7].end_jd - md[0].end_jd).abs() < 1e-4);
    }

    #[test]
    fn consolidated_dasha_fills_exactly_one_year() {
        let sidereal_year = 365.2564;
        let rate = 360.0 / sidereal_year;
        let birth = 2_451_545.0;
        let uniform = |jd: f64| (100.0 + (jd - birth) * rate).rem_euclid(360.0);
        let td = TrueDasha::new(&VIMSHOTTARI, at(Rashi::Makara, 17.0), birth, uniform)
            .consolidated(SOLAR_YEAR_DAYS);
        let md = td.mahadashas();
        // Exactly one cycle (9 lords), spanning one year total.
        assert_eq!(md.len(), 9);
        let span = md.last().unwrap().end_jd - md[0].start_jd;
        assert!((span - SOLAR_YEAR_DAYS).abs() < 1e-6, "span {span}");
        // Each lord's share of the year is proportional to its Vimshottari years.
        let sun = md.iter().find(|m| m.lord == Graha::Sun).unwrap();
        assert!(((sun.end_jd - sun.start_jd) - 6.0 / 120.0 * SOLAR_YEAR_DAYS).abs() < 1e-6);
    }

    #[test]
    fn shatabdika_uses_27_restart_cycle() {
        // Moon in Shravana (idx 21, ~285°). Shatabdika seed is Revati (26), and
        // the Sama cycle restarts at the seed each 27-round: ((21-26) mod 27) mod
        // 7 = 22 mod 7 = 1 -> Moon (matches JHora). The continuous cycle would
        // give 2 (Venus) — the bug that appeared when Yogini was added.
        let td = TrueDasha::new(&SHATABDIKA, 285.0, 0.0, |_| 100.0);
        assert_eq!(td.mahadashas()[0].lord, Graha::Moon);
        assert!(!SHATABDIKA.absolute_cycle);
    }

    #[test]
    fn yogini_starting_yogini_matches_formula() {
        // Starting yogini = (nakshatra index + 3) mod 8, 1..8-year periods.
        let uniform = |_jd: f64| 100.0;
        // Ardra (idx 5) → Mangala (Moon); a Moon at 70° sits in Ardra.
        assert_eq!(
            TrueDasha::new(&YOGINI, 70.0, 0.0, uniform).mahadashas()[0].lord,
            Graha::Moon
        );
        // Ashwini (idx 0) → Bhramari (Mars); a Moon at 5° sits in Ashwini. This
        // is the wrap case the rem_euclid fix corrects (nak before the seed).
        assert_eq!(
            TrueDasha::new(&YOGINI, 5.0, 0.0, uniform).mahadashas()[0].lord,
            Graha::Mars
        );
        assert_eq!(YOGINI.total_years(), 36.0);
    }

    #[test]
    fn short_dasha_repeats_to_fill_life() {
        let sidereal_year = 365.2564;
        let rate = 360.0 / sidereal_year;
        let birth = 2_451_545.0;
        let uniform = |jd: f64| (100.0 + (jd - birth) * rate).rem_euclid(360.0);
        // Shattrimsa's 8-lord cycle is only 36 years, so it repeats to cover ~120.
        let td = TrueDasha::new(
            scheme_by_name("Shattrimsa Sama").unwrap(),
            at(Rashi::Makara, 17.0),
            birth,
            uniform,
        );
        let md = td.mahadashas();
        assert!(md.len() > 8, "36-year cycle must repeat past one run");
        let span = md.last().unwrap().end_jd - md[0].start_jd;
        assert!(
            span >= 120.0 * sidereal_year,
            "span {span} should reach ~120 years"
        );
    }

    #[test]
    fn true_dasha_with_uniform_sun_matches_fixed_cycle() {
        // A Sun moving at a constant sidereal rate makes every revolution one
        // sidereal year, so the actual method must reproduce a fixed cycle of
        // that length, with correct structure and exact tiling — at every level.
        let sidereal_year = 365.2564;
        let rate = 360.0 / sidereal_year;
        let birth = 2_451_545.0;
        let sun0 = 100.0;
        let uniform = |jd: f64| (sun0 + (jd - birth) * rate).rem_euclid(360.0);

        let moon = at(Rashi::Kumbha, 2.0 + 23.0 / 60.0); // Dhanishtha -> Mars first
        let td = TrueDasha::new(&VIMSHOTTARI, moon, birth, uniform);
        let md = td.mahadashas();

        assert_eq!(md.len(), 9);
        assert_eq!(md[0].lord, Graha::Mars);
        // Mahadashas are contiguous and span 120 sidereal years.
        for w in md.windows(2) {
            assert!((w[0].end_jd - w[1].start_jd).abs() < 1e-4);
        }
        let span = md.last().unwrap().end_jd - md[0].start_jd;
        assert!((span - 120.0 * sidereal_year).abs() < 1e-2, "span {span}");

        // Drill down: antardashas of the first (Mars) mahadasha tile it exactly
        // and begin with Mars; pratyantardashas of the first antardasha likewise.
        let ad = td.subdivide(md[0].span_start, md[0].span_end, md[0].lord);
        assert_eq!(ad.len(), 9);
        assert_eq!(ad[0].lord, Graha::Mars);
        assert!((ad[0].start_jd - md[0].start_jd).abs() < 1e-4);
        assert!((ad[8].end_jd - md[0].end_jd).abs() < 1e-4);

        let pd = td.subdivide(ad[0].span_start, ad[0].span_end, ad[0].lord);
        assert_eq!(pd.len(), 9);
        assert_eq!(pd[0].lord, Graha::Mars);
        assert!((pd[0].start_jd - ad[0].start_jd).abs() < 1e-4);
        assert!((pd[8].end_jd - ad[0].end_jd).abs() < 1e-4);
    }

    // VAIA §16.3 (savana): in Venus mahadasha (20y), Venus AD = 20×20/120 = 3y4m,
    // Sun AD = 1y, Moon AD = 1y8m, and antardashas start from Venus.
    #[test]
    fn vaia_venus_mahadasha_antardashas() {
        let md = vimshottari_with(
            at(Rashi::Kumbha, 2.0 + 23.0 / 60.0),
            2_451_662.0,
            SAVANA_YEAR_DAYS,
        );
        let venus = md.iter().find(|m| m.lord == Graha::Venus).unwrap();
        assert_eq!(venus.antardashas.len(), 9);
        assert_eq!(venus.antardashas[0].lord, Graha::Venus);
        assert_eq!(venus.antardashas[1].lord, Graha::Sun);
        assert_eq!(venus.antardashas[2].lord, Graha::Moon);

        let ad_days = |p: &DashaPeriod| p.end_jd - p.start_jd;
        assert!((ad_days(&venus.antardashas[0]) - 20.0 * 20.0 / 120.0 * 360.0).abs() < 1e-6); // 1200 d
        assert!((ad_days(&venus.antardashas[1]) - 20.0 * 6.0 / 120.0 * 360.0).abs() < 1e-6); // 360 d
        assert!((ad_days(&venus.antardashas[2]) - 20.0 * 10.0 / 120.0 * 360.0).abs() < 1e-6); // 600 d

        // Antardashas exactly tile the mahadasha.
        assert!((venus.antardashas[8].end_jd - venus.end_jd).abs() < 1e-6);
        assert!((venus.antardashas[0].start_jd - venus.start_jd).abs() < 1e-6);
    }
}
