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
use crate::nakshatra::NakshatraPosition;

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

/// Vimshottari for one birth using the Sun's **actual (non-uniform) sidereal
/// motion** for period lengths — the "actual solar year" method, matching the
/// default in Jagannatha Hora. Supports lazy drill-down to any depth: compute
/// the [`TrueDasha::mahadashas`] top level, then [`TrueDasha::subdivide`] any
/// period into its nine sub-periods on demand.
///
/// `sun_at(jd)` must return the Sun's sidereal ecliptic longitude (degrees) at
/// Julian Day `jd` (UT). One dasha-year is one full solar revolution.
pub struct TrueDasha<F: Fn(f64) -> f64> {
    nakshatra_lord: Graha,
    /// Dasha-years already elapsed within the first mahadasha at birth.
    elapsed: f64,
    sun0: f64,
    birth_jd: f64,
    sun_at: F,
}

impl<F: Fn(f64) -> f64> TrueDasha<F> {
    /// Build the context from the natal sidereal Moon longitude and birth JD.
    pub fn new(moon_longitude: f64, birth_jd: f64, sun_at: F) -> Self {
        let np = NakshatraPosition::from_longitude(moon_longitude);
        let nakshatra_lord = ORDER[np.nakshatra.index() % 9];
        let elapsed = dasha_years(nakshatra_lord) * np.fraction;
        let sun0 = sun_at(birth_jd);
        TrueDasha {
            nakshatra_lord,
            elapsed,
            sun0,
            birth_jd,
            sun_at,
        }
    }

    /// JD at which `cumulative` dasha-years (from the epoch) have passed, from
    /// the Sun's real travel since birth.
    fn boundary(&self, cumulative: f64) -> f64 {
        let revolutions = cumulative - self.elapsed;
        let guess = self.birth_jd + revolutions * SOLAR_YEAR_DAYS;
        let target = (self.sun0 + revolutions * 360.0).rem_euclid(360.0);
        solar_time(target, guess, &self.sun_at)
    }

    /// The nine mahadashas — the top level of the hierarchy.
    pub fn mahadashas(&self) -> Vec<DashaSpan> {
        self.subdivide(0.0, CYCLE_YEARS, self.nakshatra_lord)
    }

    /// The nine sub-periods of a period `[span_start, span_end]` ruled by
    /// `lord`. Sub-periods begin with `lord` and proceed in Vimshottari order,
    /// each taking its lord's share (`lord_years / 120`) of the parent's
    /// duration. Applying this to a mahadasha yields antardashas, to an
    /// antardasha yields pratyantardashas, and so on without limit.
    pub fn subdivide(&self, span_start: f64, span_end: f64, lord: Graha) -> Vec<DashaSpan> {
        let duration = span_end - span_start;
        let start_idx = ORDER
            .iter()
            .position(|&g| g == lord)
            .expect("lord is a Vimshottari graha");
        let mut out = Vec::with_capacity(9);
        let mut cum = span_start;
        for i in 0..9 {
            let sub = ORDER[(start_idx + i) % 9];
            let sub_years = dasha_years(sub) / CYCLE_YEARS * duration;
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
        assert!((total - 120.0 * SOLAR_YEAR_DAYS).abs() < 1e-6, "cycle was {total} days");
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
        let md = vimshottari_with(at(Rashi::Kumbha, 2.0 + 23.0 / 60.0), birth, SAVANA_YEAR_DAYS);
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
        let td = TrueDasha::new(moon, birth, uniform);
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
        let md = vimshottari_with(at(Rashi::Kumbha, 2.0 + 23.0 / 60.0), 2_451_662.0, SAVANA_YEAR_DAYS);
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
