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
}
