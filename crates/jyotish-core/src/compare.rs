//! Comparative analysis: aggregate placements across a set of charts and
//! measure how over- or under-represented each placement is versus a baseline.
//!
//! Pure and ephemeris-free: it consumes already-resolved [`VargaPlacements`],
//! so it can be verified in isolation against hand-built inputs.

use crate::graha::Graha;
use crate::nakshatra::Nakshatra;
use crate::rashi::Rashi;

/// One body's placement within a single divisional chart.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyPlacement {
    pub sign: Rashi,
    pub nakshatra: Nakshatra,
    /// Sidereal longitude within this divisional chart, `[0, 360)`. Needed for
    /// the equal-chalit bhava (which depends on the degree, not just the sign).
    pub longitude: f64,
}

/// Every analyzed body's placement within one divisional chart: the nine grahas
/// (in [`Graha::ALL`] order) plus the lagna.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VargaPlacements {
    pub lagna: BodyPlacement,
    pub bodies: [BodyPlacement; 9],
}

/// A body analyzed for the sign / house / nakshatra metrics: a graha or the lagna.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Body {
    Graha(Graha),
    Lagna,
}

/// Zero-based whole-sign house of `body_sign` counted from `lagna_sign`
/// (0 = 1st house … 11 = 12th).
pub fn house_of(body_sign: Rashi, lagna_sign: Rashi) -> usize {
    (body_sign.index() + 12 - lagna_sign.index()) % 12
}

/// Zero-based equal-chalit bhava (0 = 1st … 11 = 12th) for a body at
/// `body_lon`, given the ascendant at `lagna_lon` (both sidereal degrees).
///
/// The ascendant sits at the midpoint of the 1st bhava, so cusps fall at
/// `lagna ± 15°, ± 45°, …` and each bhava is the 30° segment centred on a cusp.
/// This is the longitude-only method the chart component draws (JHora's chalit),
/// and unlike [`house_of`] it depends on the degree within the sign.
pub fn bhava_chalit(body_lon: f64, lagna_lon: f64) -> usize {
    ((body_lon - lagna_lon + 15.0).rem_euclid(360.0) / 30.0).floor() as usize % 12
}

/// One bucket's frequency in the category and baseline, with enrichment.
///
/// `ratio` is `cat_pct / base_pct`, or `None` when the baseline never shows this
/// bucket (an "only in group" novelty). `score` is an add-one-smoothed
/// enrichment used only for ranking, so tiny counts do not dominate.
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    pub bucket: usize,
    pub cat_count: u32,
    pub cat_pct: f64,
    pub base_count: u32,
    pub base_pct: f64,
    pub ratio: Option<f64>,
    pub score: f64,
    pub low_confidence: bool,
    pub only_in_group: bool,
}

/// Build a [`Cell`] from raw counts and group sizes.
pub fn cell(
    bucket: usize,
    cat_count: u32,
    cat_n: u32,
    base_count: u32,
    base_n: u32,
    min_support: u32,
) -> Cell {
    let cat_pct = if cat_n > 0 { cat_count as f64 / cat_n as f64 } else { 0.0 };
    let base_pct = if base_n > 0 { base_count as f64 / base_n as f64 } else { 0.0 };
    let only_in_group = base_count == 0 && cat_count > 0;
    let ratio = if base_pct > 0.0 { Some(cat_pct / base_pct) } else { None };
    // Add-one (Laplace) smoothing on both proportions for a stable sort key.
    let cat_s = (cat_count as f64 + 1.0) / (cat_n as f64 + 2.0);
    let base_s = (base_count as f64 + 1.0) / (base_n as f64 + 2.0);
    let score = cat_s / base_s;
    Cell {
        bucket,
        cat_count,
        cat_pct,
        base_count,
        base_pct,
        ratio,
        score,
        low_confidence: cat_count < min_support,
        only_in_group,
    }
}

/// A body's frequency table for one metric: one [`Cell`] per bucket, in bucket
/// order (12 signs, 12 houses, or 27 nakshatras). Callers sort as they display.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyCells {
    pub body: Body,
    pub cells: Vec<Cell>,
}

/// A graha-pair conjunction (both bodies sharing a sign) frequency.
#[derive(Debug, Clone, PartialEq)]
pub struct ConjCell {
    pub a: Graha,
    pub b: Graha,
    pub cell: Cell,
}

/// All metric tables for a single divisional chart. `house` uses whole-sign
/// houses; `house_chalit` uses the equal-chalit bhava (degree-based).
#[derive(Debug, Clone, PartialEq)]
pub struct MetricTables {
    pub sign: Vec<BodyCells>,
    pub house: Vec<BodyCells>,
    pub house_chalit: Vec<BodyCells>,
    pub nakshatra: Vec<BodyCells>,
    pub conjunctions: Vec<ConjCell>,
}

/// The ten bodies analyzed for sign / nakshatra: the nine grahas then the Lagna.
pub const ANALYZED_BODIES: [Body; 10] = [
    Body::Graha(Graha::Sun),
    Body::Graha(Graha::Moon),
    Body::Graha(Graha::Mars),
    Body::Graha(Graha::Mercury),
    Body::Graha(Graha::Jupiter),
    Body::Graha(Graha::Venus),
    Body::Graha(Graha::Saturn),
    Body::Graha(Graha::Rahu),
    Body::Graha(Graha::Ketu),
    Body::Lagna,
];

fn placement(vp: &VargaPlacements, body: Body) -> BodyPlacement {
    match body {
        Body::Graha(g) => vp.bodies[g.index()],
        Body::Lagna => vp.lagna,
    }
}

/// Count one bucketed metric for a body across both groups into a [`BodyCells`].
fn body_cells(
    body: Body,
    n_buckets: usize,
    category: &[VargaPlacements],
    baseline: &[VargaPlacements],
    bucket_of: impl Fn(&VargaPlacements) -> usize,
    min_support: u32,
) -> BodyCells {
    let cat_n = category.len() as u32;
    let base_n = baseline.len() as u32;
    let mut cat_counts = vec![0u32; n_buckets];
    let mut base_counts = vec![0u32; n_buckets];
    for vp in category {
        cat_counts[bucket_of(vp)] += 1;
    }
    for vp in baseline {
        base_counts[bucket_of(vp)] += 1;
    }
    let cells = (0..n_buckets)
        .map(|b| cell(b, cat_counts[b], cat_n, base_counts[b], base_n, min_support))
        .collect();
    BodyCells { body, cells }
}

/// Aggregate the sign, house, nakshatra, and conjunction tables for one varga.
pub fn analyze_varga(
    category: &[VargaPlacements],
    baseline: &[VargaPlacements],
    min_support: u32,
) -> MetricTables {
    let sign = ANALYZED_BODIES
        .iter()
        .map(|&body| {
            body_cells(body, 12, category, baseline, |vp| placement(vp, body).sign.index(), min_support)
        })
        .collect();

    let house = Graha::ALL
        .iter()
        .map(|&g| {
            let body = Body::Graha(g);
            body_cells(body, 12, category, baseline, |vp| house_of(vp.bodies[g.index()].sign, vp.lagna.sign), min_support)
        })
        .collect();

    let house_chalit = Graha::ALL
        .iter()
        .map(|&g| {
            let body = Body::Graha(g);
            body_cells(body, 12, category, baseline, |vp| bhava_chalit(vp.bodies[g.index()].longitude, vp.lagna.longitude), min_support)
        })
        .collect();

    let nakshatra = ANALYZED_BODIES
        .iter()
        .map(|&body| {
            body_cells(body, 27, category, baseline, |vp| placement(vp, body).nakshatra.index(), min_support)
        })
        .collect();

    let cat_n = category.len() as u32;
    let base_n = baseline.len() as u32;
    let mut conjunctions = Vec::with_capacity(36);
    for i in 0..9 {
        for j in (i + 1)..9 {
            let a = Graha::ALL[i];
            let b = Graha::ALL[j];
            let share = |vp: &VargaPlacements| vp.bodies[i].sign == vp.bodies[j].sign;
            let cat_count = category.iter().filter(|vp| share(vp)).count() as u32;
            let base_count = baseline.iter().filter(|vp| share(vp)).count() as u32;
            conjunctions.push(ConjCell {
                a,
                b,
                cell: cell(0, cat_count, cat_n, base_count, base_n, min_support),
            });
        }
    }

    MetricTables { sign, house, house_chalit, nakshatra, conjunctions }
}

/// The grahas that can be retrograde. Sun and Moon never are; Rahu and Ketu are
/// always retrograde — all four are excluded, leaving these five.
pub const RETRO_GRAHAS: [Graha; 5] = [
    Graha::Mars,
    Graha::Mercury,
    Graha::Jupiter,
    Graha::Venus,
    Graha::Saturn,
];

/// For each retrograde-capable graha, its **Direct** (bucket 0) and
/// **Retrograde** (bucket 1) frequencies, so the two can be compared. Retrograde
/// is a natal (chart-level) property, so `category` / `baseline` give one flag
/// array per chart (indexed by [`Graha::index`]).
pub fn analyze_retrograde(
    category: &[[bool; 9]],
    baseline: &[[bool; 9]],
    min_support: u32,
) -> Vec<BodyCells> {
    let cat_n = category.len() as u32;
    let base_n = baseline.len() as u32;
    RETRO_GRAHAS
        .iter()
        .map(|&g| {
            let i = g.index();
            let cat_r = category.iter().filter(|r| r[i]).count() as u32;
            let base_r = baseline.iter().filter(|r| r[i]).count() as u32;
            let cells = vec![
                // Bucket 0 = Direct (the complement), bucket 1 = Retrograde.
                cell(0, cat_n - cat_r, cat_n, base_n - base_r, base_n, min_support),
                cell(1, cat_r, cat_n, base_r, base_n, min_support),
            ];
            BodyCells { body: Body::Graha(g), cells }
        })
        .collect()
}

/// For each analyzed body (the 9 grahas + the Lagna), its distribution over D60
/// (shashtiamsa) deities. Each chart's `category`/`baseline` entry gives every
/// body's deity as an index into `crate::deity::d60_deities()`, ordered like
/// [`ANALYZED_BODIES`] (grahas 0–8, then the Lagna at 9); `n_deities` is that
/// list's length.
pub fn analyze_d60_deity(
    category: &[[usize; 10]],
    baseline: &[[usize; 10]],
    n_deities: usize,
    min_support: u32,
) -> Vec<BodyCells> {
    let cat_n = category.len() as u32;
    let base_n = baseline.len() as u32;
    (0..ANALYZED_BODIES.len())
        .map(|i| {
            let mut cat_counts = vec![0u32; n_deities];
            let mut base_counts = vec![0u32; n_deities];
            for c in category {
                cat_counts[c[i]] += 1;
            }
            for c in baseline {
                base_counts[c[i]] += 1;
            }
            let cells = (0..n_deities)
                .map(|b| cell(b, cat_counts[b], cat_n, base_counts[b], base_n, min_support))
                .collect();
            BodyCells { body: ANALYZED_BODIES[i], cells }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn house_counts_whole_sign_from_lagna() {
        // Lagna in Mesha (index 0): a body in Mesha is the 1st house (0).
        assert_eq!(house_of(Rashi::Mesha, Rashi::Mesha), 0);
        // Body in Karka (3) with lagna Mesha (0) → 4th house (index 3).
        assert_eq!(house_of(Rashi::Karka, Rashi::Mesha), 3);
        // Wrap: body in Mesha (0), lagna in Meena (11) → 2nd house (index 1).
        assert_eq!(house_of(Rashi::Mesha, Rashi::Meena), 1);
    }

    #[test]
    fn cell_computes_enrichment_and_flags() {
        // 12 of 50 vs 9% baseline (43 of ~478 ≈ 9%). Use round numbers.
        let c = cell(4, 12, 50, 43, 478, 3);
        assert_eq!(c.cat_count, 12);
        assert!((c.cat_pct - 0.24).abs() < 1e-9);
        assert!((c.base_pct - 43.0 / 478.0).abs() < 1e-9);
        assert!(c.ratio.unwrap() > 2.6 && c.ratio.unwrap() < 2.7);
        assert!(!c.low_confidence);
        assert!(!c.only_in_group);
    }

    #[test]
    fn cell_flags_low_confidence_below_min_support() {
        let c = cell(0, 2, 50, 1, 478, 3);
        assert!(c.low_confidence);
    }

    #[test]
    fn cell_flags_only_in_group_when_baseline_empty() {
        let c = cell(0, 5, 50, 0, 478, 3);
        assert!(c.only_in_group);
        assert_eq!(c.ratio, None);
    }

    // Build a VargaPlacements with every graha and the lagna in `sign` (at 0° of
    // that sign), and a fixed nakshatra, for concise fixtures.
    fn all_in(sign: Rashi) -> VargaPlacements {
        let p = BodyPlacement {
            sign,
            nakshatra: Nakshatra::Ashwini,
            longitude: sign.index() as f64 * 30.0,
        };
        VargaPlacements { lagna: p, bodies: [p; 9] }
    }

    #[test]
    fn analyze_counts_sign_frequency_per_body() {
        // Three category charts, everyone in Simha; one baseline chart in Mesha.
        let cat = vec![all_in(Rashi::Simha), all_in(Rashi::Simha), all_in(Rashi::Simha)];
        let base = vec![all_in(Rashi::Mesha)];
        let tables = analyze_varga(&cat, &base, 3);

        // Sun is body 0 in ANALYZED_BODIES.
        let sun = &tables.sign[0];
        assert_eq!(sun.body, Body::Graha(Graha::Sun));
        // Simha is index 4: all three category charts, zero baseline.
        assert_eq!(sun.cells[Rashi::Simha.index()].cat_count, 3);
        assert!(sun.cells[Rashi::Simha.index()].only_in_group);
        // Mesha (0): none in category.
        assert_eq!(sun.cells[Rashi::Mesha.index()].cat_count, 0);
        // Last sign body is the Lagna.
        assert_eq!(tables.sign[9].body, Body::Lagna);
    }

    #[test]
    fn analyze_counts_conjunctions_when_bodies_share_a_sign() {
        // Everyone in one sign → every one of the 36 pairs is conjunct.
        let cat = vec![all_in(Rashi::Karka), all_in(Rashi::Karka)];
        let base = vec![all_in(Rashi::Mesha)];
        let tables = analyze_varga(&cat, &base, 3);
        assert_eq!(tables.conjunctions.len(), 36);
        for cc in &tables.conjunctions {
            assert_eq!(cc.cell.cat_count, 2);
        }
    }

    #[test]
    fn analyze_retrograde_counts_the_five_capable_grahas() {
        // Two category charts, both with Mercury retrograde; one also Saturn.
        let mut a = [false; 9];
        a[Graha::Mercury.index()] = true;
        let mut b = [false; 9];
        b[Graha::Mercury.index()] = true;
        b[Graha::Saturn.index()] = true;
        let base = [[false; 9]];
        let bodies = analyze_retrograde(&[a, b], &base, 1);
        assert_eq!(bodies.len(), 5); // Mars, Mercury, Jupiter, Venus, Saturn
        let by = |g: Graha| bodies.iter().find(|b| b.body == Body::Graha(g)).unwrap();
        // cells[1] = Retrograde, cells[0] = Direct.
        assert_eq!(by(Graha::Mercury).cells[1].cat_count, 2); // both retrograde
        assert_eq!(by(Graha::Mercury).cells[0].cat_count, 0); // none direct
        assert_eq!(by(Graha::Saturn).cells[1].cat_count, 1);
        assert_eq!(by(Graha::Saturn).cells[0].cat_count, 1); // one direct
        assert_eq!(by(Graha::Mars).cells[1].cat_count, 0);
        // Sun/Moon/Rahu/Ketu are not in the list at all.
        assert!(!bodies.iter().any(|b| b.body == Body::Graha(Graha::Sun) || b.body == Body::Graha(Graha::Rahu)));
    }

    #[test]
    fn analyze_house_excludes_lagna_and_has_nine_bodies() {
        let cat = vec![all_in(Rashi::Mesha)];
        let base = vec![all_in(Rashi::Mesha)];
        let tables = analyze_varga(&cat, &base, 3);
        assert_eq!(tables.house.len(), 9);
        // All bodies share the lagna's sign → 1st house (bucket 0).
        assert_eq!(tables.house[0].cells[0].cat_count, 1);
    }

    #[test]
    fn bhava_chalit_places_by_degree() {
        // Ascendant at 25° Aries. A body at 5° Taurus (35°) is only 10° ahead,
        // still within the 1st bhava (asc ± 15°) → bhava 0. Whole-sign would put
        // it in the 2nd house.
        assert_eq!(bhava_chalit(35.0, 25.0), 0);
        assert_eq!(house_of(Rashi::Vrishabha, Rashi::Mesha), 1);
        // A body exactly on the ascendant is in the 1st bhava.
        assert_eq!(bhava_chalit(25.0, 25.0), 0);
        // 20° ahead of the ascendant crosses into the 2nd bhava (past +15°).
        assert_eq!(bhava_chalit(45.0, 25.0), 1);
        // 20° behind the ascendant is the 12th bhava (wraps).
        assert_eq!(bhava_chalit(5.0, 25.0), 11);
    }

    #[test]
    fn analyze_produces_both_house_systems() {
        // Lagna at 25° Aries; a body at 5° Taurus. Whole-sign → 2nd house;
        // chalit → 1st bhava. Everything else at 0° Aries (1st in both).
        let asc = BodyPlacement { sign: Rashi::Mesha, nakshatra: Nakshatra::Ashwini, longitude: 25.0 };
        let taurus_body =
            BodyPlacement { sign: Rashi::Vrishabha, nakshatra: Nakshatra::Krittika, longitude: 35.0 };
        let mut vp = VargaPlacements {
            lagna: asc,
            bodies: [BodyPlacement { sign: Rashi::Mesha, nakshatra: Nakshatra::Ashwini, longitude: 0.0 }; 9],
        };
        vp.bodies[Graha::Sun.index()] = taurus_body;
        let tables = analyze_varga(&[vp], &[vp], 1);

        assert_eq!(tables.house_chalit.len(), 9);
        // Sun (body 0): whole-sign 2nd house (bucket 1), chalit 1st (bucket 0).
        assert_eq!(tables.house[0].cells[1].cat_count, 1);
        assert_eq!(tables.house_chalit[0].cells[0].cat_count, 1);
    }
}
