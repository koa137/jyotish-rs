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
    /// Each graha's chalit house (0 = the first) from the lagna, by whatever
    /// bhava method the caller uses (see [`VargaPlacements::new`]).
    pub chalit: [usize; 9],
}

impl VargaPlacements {
    /// Placements whose chalit houses are equal bhavas with the lagna in the
    /// middle of the first.
    pub fn new(lagna: BodyPlacement, bodies: [BodyPlacement; 9]) -> Self {
        let chalit = bodies.map(|b| bhava_chalit(b.longitude, lagna.longitude));
        VargaPlacements {
            lagna,
            bodies,
            chalit,
        }
    }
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

/// Zero-based "sign shift" bucket: how far a body's sign in some varga is from
/// the sign it holds in the rasi (D1), counted inclusively in the classical way
/// — the D1 sign itself is the 1st. Bucket 0 is therefore the same sign
/// (vargottama) and bucket 11 the 12th.
///
/// This is the same forward count as [`house_of`], reckoned from the body's own
/// D1 sign instead of the lagna: Mercury in Kanya falling in Mesha in D9 has
/// moved to the 8th sign from where it started — bucket 7.
pub fn shift_of(d1_sign: Rashi, varga_sign: Rashi) -> usize {
    house_of(varga_sign, d1_sign)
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
    let cat_pct = if cat_n > 0 {
        cat_count as f64 / cat_n as f64
    } else {
        0.0
    };
    let base_pct = if base_n > 0 {
        base_count as f64 / base_n as f64
    } else {
        0.0
    };
    let only_in_group = base_count == 0 && cat_count > 0;
    let ratio = if base_pct > 0.0 {
        Some(cat_pct / base_pct)
    } else {
        None
    };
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
/// houses; `house_chalit` the placements' chalit houses.
#[derive(Debug, Clone, PartialEq)]
pub struct MetricTables {
    pub sign: Vec<BodyCells>,
    /// Each body's sign grouped into its element — four buckets in
    /// [`crate::rashi::Element::ALL`] order.
    pub element: Vec<BodyCells>,
    pub house: Vec<BodyCells>,
    pub house_chalit: Vec<BodyCells>,
    pub nakshatra: Vec<BodyCells>,
    /// How far each body moved from its D1 sign to this varga's — see
    /// [`shift_of`]. Bucket 0 is the same sign (vargottama).
    pub shift: Vec<BodyCells>,
    /// Which sign each body is vargottama *in*, counted only over the charts
    /// where it is vargottama at all — the breakdown behind `shift`'s bucket 0.
    /// Both group sizes are those restricted counts, so the percentages are
    /// shares of a body's vargottama placements and sum to 1.
    pub vargottama_signs: Vec<BodyCells>,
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

/// Tally one body's already-bucketed values from both groups into a
/// [`BodyCells`]. Each iterator yields one bucket index per chart in its group.
fn counts_to_cells(
    body: Body,
    n_buckets: usize,
    cat_buckets: impl Iterator<Item = usize>,
    cat_n: u32,
    base_buckets: impl Iterator<Item = usize>,
    base_n: u32,
    min_support: u32,
) -> BodyCells {
    let mut cat_counts = vec![0u32; n_buckets];
    let mut base_counts = vec![0u32; n_buckets];
    for b in cat_buckets {
        cat_counts[b] += 1;
    }
    for b in base_buckets {
        base_counts[b] += 1;
    }
    let cells = (0..n_buckets)
        .map(|b| cell(b, cat_counts[b], cat_n, base_counts[b], base_n, min_support))
        .collect();
    BodyCells { body, cells }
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
    counts_to_cells(
        body,
        n_buckets,
        category.iter().map(&bucket_of),
        category.len() as u32,
        baseline.iter().map(&bucket_of),
        baseline.len() as u32,
        min_support,
    )
}

/// Aggregate the sign, house, nakshatra, shift, and conjunction tables for one
/// varga.
///
/// `category_d1` / `baseline_d1` are the same charts' **rasi (D1)** placements,
/// index-aligned with `category` / `baseline` — the shift metric needs each
/// chart's D1 signs to measure against. Analyzing D1 itself means passing the
/// same slices twice, which puts every body in shift bucket 0 by definition.
pub fn analyze_varga(
    category: &[VargaPlacements],
    baseline: &[VargaPlacements],
    category_d1: &[VargaPlacements],
    baseline_d1: &[VargaPlacements],
    min_support: u32,
) -> MetricTables {
    let sign = ANALYZED_BODIES
        .iter()
        .map(|&body| {
            body_cells(
                body,
                12,
                category,
                baseline,
                |vp| placement(vp, body).sign.index(),
                min_support,
            )
        })
        .collect();

    let element = ANALYZED_BODIES
        .iter()
        .map(|&body| {
            body_cells(
                body,
                4,
                category,
                baseline,
                |vp| placement(vp, body).sign.element().index(),
                min_support,
            )
        })
        .collect();

    let house = Graha::ALL
        .iter()
        .map(|&g| {
            let body = Body::Graha(g);
            body_cells(
                body,
                12,
                category,
                baseline,
                |vp| house_of(vp.bodies[g.index()].sign, vp.lagna.sign),
                min_support,
            )
        })
        .collect();

    let house_chalit = Graha::ALL
        .iter()
        .map(|&g| {
            let body = Body::Graha(g);
            body_cells(
                body,
                12,
                category,
                baseline,
                |vp| vp.chalit[g.index()],
                min_support,
            )
        })
        .collect();

    let nakshatra = ANALYZED_BODIES
        .iter()
        .map(|&body| {
            body_cells(
                body,
                27,
                category,
                baseline,
                |vp| placement(vp, body).nakshatra.index(),
                min_support,
            )
        })
        .collect();

    let cat_n = category.len() as u32;
    let base_n = baseline.len() as u32;

    let shift = ANALYZED_BODIES
        .iter()
        .map(|&body| {
            let bucket = |(vp, d1): (&VargaPlacements, &VargaPlacements)| {
                shift_of(placement(d1, body).sign, placement(vp, body).sign)
            };
            counts_to_cells(
                body,
                12,
                category.iter().zip(category_d1).map(&bucket),
                cat_n,
                baseline.iter().zip(baseline_d1).map(&bucket),
                base_n,
                min_support,
            )
        })
        .collect();

    // The signs behind each body's vargottama placements. Restricted to the
    // charts where the body is vargottama, so a sign's share is read against
    // that body's vargottama count rather than the whole group.
    let vargottama_signs = ANALYZED_BODIES
        .iter()
        .map(|&body| {
            let signs = |group: &[VargaPlacements], d1: &[VargaPlacements]| -> Vec<usize> {
                group
                    .iter()
                    .zip(d1)
                    .map(|(vp, d1)| (placement(vp, body).sign, placement(d1, body).sign))
                    .filter(|(varga_sign, d1_sign)| varga_sign == d1_sign)
                    .map(|(varga_sign, _)| varga_sign.index())
                    .collect()
            };
            let cat_signs = signs(category, category_d1);
            let base_signs = signs(baseline, baseline_d1);
            counts_to_cells(
                body,
                12,
                cat_signs.iter().copied(),
                cat_signs.len() as u32,
                base_signs.iter().copied(),
                base_signs.len() as u32,
                min_support,
            )
        })
        .collect();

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

    MetricTables {
        sign,
        element,
        house,
        house_chalit,
        nakshatra,
        shift,
        vargottama_signs,
        conjunctions,
    }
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
                cell(
                    0,
                    cat_n - cat_r,
                    cat_n,
                    base_n - base_r,
                    base_n,
                    min_support,
                ),
                cell(1, cat_r, cat_n, base_r, base_n, min_support),
            ];
            BodyCells {
                body: Body::Graha(g),
                cells,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rashi::Element;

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
        VargaPlacements::new(p, [p; 9])
    }

    #[test]
    fn analyze_counts_sign_frequency_per_body() {
        // Three category charts, everyone in Simha; one baseline chart in Mesha.
        let cat = vec![
            all_in(Rashi::Simha),
            all_in(Rashi::Simha),
            all_in(Rashi::Simha),
        ];
        let base = vec![all_in(Rashi::Mesha)];
        let tables = analyze_varga(&cat, &base, &cat, &base, 3);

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
        let tables = analyze_varga(&cat, &base, &cat, &base, 3);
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
        assert!(!bodies
            .iter()
            .any(|b| b.body == Body::Graha(Graha::Sun) || b.body == Body::Graha(Graha::Rahu)));
    }

    #[test]
    fn analyze_house_excludes_lagna_and_has_nine_bodies() {
        let cat = vec![all_in(Rashi::Mesha)];
        let base = vec![all_in(Rashi::Mesha)];
        let tables = analyze_varga(&cat, &base, &cat, &base, 3);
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
    fn shift_counts_inclusively_from_the_d1_sign() {
        // The classical count: the D1 sign itself is the 1st, so Mercury in
        // Kanya landing in Mesha has moved to the 8th sign — bucket 7.
        assert_eq!(shift_of(Rashi::Kanya, Rashi::Mesha), 7);
        // Same sign is vargottama — the 1st, bucket 0.
        assert_eq!(shift_of(Rashi::Kanya, Rashi::Kanya), 0);
        // The next sign forward is the 2nd, and the previous one the 12th.
        assert_eq!(shift_of(Rashi::Kanya, Rashi::Tula), 1);
        assert_eq!(shift_of(Rashi::Kanya, Rashi::Simha), 11);
        // Every shift is a valid bucket, whichever pair of signs it is.
        for &d1 in Rashi::ALL.iter() {
            for &v in Rashi::ALL.iter() {
                assert!(shift_of(d1, v) < 12);
            }
        }
    }

    #[test]
    fn analyze_counts_shift_per_body_against_d1() {
        // D1: Sun in Kanya, everyone else in Mesha. Varga: everyone in Mesha.
        // So the Sun moved to the 8th sign (bucket 7) and the rest are
        // vargottama (bucket 0).
        let mut d1 = all_in(Rashi::Mesha);
        d1.bodies[Graha::Sun.index()] = BodyPlacement {
            sign: Rashi::Kanya,
            nakshatra: Nakshatra::Ashwini,
            longitude: 5.0 * 30.0,
        };
        let varga = all_in(Rashi::Mesha);
        let tables = analyze_varga(&[varga], &[varga], &[d1], &[d1], 1);

        assert_eq!(tables.shift.len(), 10); // nine grahas + the Lagna
        let sun = &tables.shift[0];
        assert_eq!(sun.body, Body::Graha(Graha::Sun));
        assert_eq!(sun.cells[7].cat_count, 1);
        assert_eq!(sun.cells[0].cat_count, 0);
        // The Moon (body 1) and the Lagna (body 9) never left their sign.
        assert_eq!(tables.shift[1].cells[0].cat_count, 1);
        assert_eq!(tables.shift[9].body, Body::Lagna);
        assert_eq!(tables.shift[9].cells[0].cat_count, 1);
    }

    #[test]
    fn analyze_groups_signs_into_their_elements() {
        // Two category charts in Dhanu (fire) and one in Kanya (earth); the
        // baseline chart is in Karka (water).
        let cat = vec![
            all_in(Rashi::Dhanu),
            all_in(Rashi::Dhanu),
            all_in(Rashi::Kanya),
        ];
        let base = vec![all_in(Rashi::Karka)];
        let tables = analyze_varga(&cat, &base, &cat, &base, 1);

        assert_eq!(tables.element.len(), 10); // nine grahas + the Lagna
        let sun = &tables.element[0];
        assert_eq!(sun.body, Body::Graha(Graha::Sun));
        assert_eq!(sun.cells.len(), 4);
        assert_eq!(sun.cells[Element::Fire.index()].cat_count, 2);
        assert_eq!(sun.cells[Element::Earth.index()].cat_count, 1);
        assert_eq!(sun.cells[Element::Water.index()].cat_count, 0);
        assert_eq!(sun.cells[Element::Air.index()].cat_count, 0);
        // Only the baseline chart is water, and it is entirely water.
        assert_eq!(sun.cells[Element::Water.index()].base_count, 1);
        assert!(sun.cells[Element::Water.index()].cat_pct == 0.0);
        // Every chart lands in exactly one element, so the shares sum to 1.
        assert!((sun.cells.iter().map(|c| c.cat_pct).sum::<f64>() - 1.0).abs() < 1e-9);
        // The Lagna is grouped the same way.
        assert_eq!(tables.element[9].body, Body::Lagna);
        assert_eq!(tables.element[9].cells[Element::Fire.index()].cat_count, 2);
    }

    #[test]
    fn vargottama_signs_break_down_only_the_vargottama_charts() {
        // Three charts. In two the Sun is vargottama — once in Simha, once in
        // Karka; in the third it moved Mesha → Vrishabha and must not count.
        let vargottama = |sign: Rashi| (all_in(sign), all_in(sign));
        let moved = (all_in(Rashi::Vrishabha), all_in(Rashi::Mesha));
        let charts = [vargottama(Rashi::Simha), vargottama(Rashi::Karka), moved];
        let varga: Vec<VargaPlacements> = charts.iter().map(|(v, _)| *v).collect();
        let d1: Vec<VargaPlacements> = charts.iter().map(|(_, d)| *d).collect();

        let tables = analyze_varga(&varga, &varga, &d1, &d1, 1);
        let sun = &tables.vargottama_signs[0];
        assert_eq!(sun.body, Body::Graha(Graha::Sun));
        // One vargottama each in Simha and Karka, and none in the sign the Sun
        // merely moved into.
        assert_eq!(sun.cells[Rashi::Simha.index()].cat_count, 1);
        assert_eq!(sun.cells[Rashi::Karka.index()].cat_count, 1);
        assert_eq!(sun.cells[Rashi::Vrishabha.index()].cat_count, 0);
        assert_eq!(sun.cells[Rashi::Mesha.index()].cat_count, 0);
        // Shares are of the two vargottama charts, not of all three, so they
        // sum to 1 and agree with shift's own vargottama count.
        assert!((sun.cells.iter().map(|c| c.cat_pct).sum::<f64>() - 1.0).abs() < 1e-9);
        assert!((sun.cells[Rashi::Simha.index()].cat_pct - 0.5).abs() < 1e-9);
        assert_eq!(tables.shift[0].cells[0].cat_count, 2);
    }

    #[test]
    fn vargottama_signs_are_empty_when_nothing_is_vargottama() {
        // Everything moved Mesha → Vrishabha: no vargottama charts at all, so
        // every sign share is zero rather than a division by zero.
        let varga = vec![all_in(Rashi::Vrishabha)];
        let d1 = vec![all_in(Rashi::Mesha)];
        let tables = analyze_varga(&varga, &varga, &d1, &d1, 1);
        for bc in &tables.vargottama_signs {
            assert!(
                bc.cells
                    .iter()
                    .all(|c| c.cat_count == 0 && c.cat_pct == 0.0),
                "{:?}",
                bc.body
            );
        }
    }

    #[test]
    fn shift_against_d1_itself_is_always_vargottama() {
        // Analyzing D1 passes the same placements as its own reference, so
        // every body sits in bucket 0 by definition.
        let cat = vec![all_in(Rashi::Simha), all_in(Rashi::Dhanu)];
        let base = vec![all_in(Rashi::Mesha)];
        let tables = analyze_varga(&cat, &base, &cat, &base, 1);
        for bc in &tables.shift {
            assert_eq!(bc.cells[0].cat_count, 2, "{:?}", bc.body);
            assert_eq!(bc.cells[0].base_count, 1, "{:?}", bc.body);
            assert!(bc.cells[1..].iter().all(|c| c.cat_count == 0));
        }
    }

    #[test]
    fn analyze_produces_both_house_systems() {
        // Lagna at 25° Aries; a body at 5° Taurus. Whole-sign → 2nd house;
        // chalit → 1st bhava. Everything else at 0° Aries (1st in both).
        let asc = BodyPlacement {
            sign: Rashi::Mesha,
            nakshatra: Nakshatra::Ashwini,
            longitude: 25.0,
        };
        let taurus_body = BodyPlacement {
            sign: Rashi::Vrishabha,
            nakshatra: Nakshatra::Krittika,
            longitude: 35.0,
        };
        let mut bodies = [BodyPlacement {
            sign: Rashi::Mesha,
            nakshatra: Nakshatra::Ashwini,
            longitude: 0.0,
        }; 9];
        bodies[Graha::Sun.index()] = taurus_body;
        let vp = VargaPlacements::new(asc, bodies);
        let tables = analyze_varga(&[vp], &[vp], &[vp], &[vp], 1);

        assert_eq!(tables.house_chalit.len(), 9);
        // Sun (body 0): whole-sign 2nd house (bucket 1), chalit 1st (bucket 0).
        assert_eq!(tables.house[0].cells[1].cat_count, 1);
        assert_eq!(tables.house_chalit[0].cells[0].cat_count, 1);
    }
}
