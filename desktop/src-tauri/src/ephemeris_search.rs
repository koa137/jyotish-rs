//! Search time intervals by splitting at source-varga and target boundaries.
//! Narrow degree intervals are found by crossings, not by sampling a boolean.
use jyotish_core::{Nakshatra, NakshatraPosition, Rashi, Varga};

#[derive(Clone, Copy)]
pub(super) enum Criterion {
    Sign(Rashi),
    /// A nakshatra, optionally restricted to one of its four padas (1–4).
    Nakshatra { nakshatra: Nakshatra, pada: Option<u8> },
    Degree { sign: Option<Rashi>, from: f64, to: f64 },
}

#[derive(Clone, Copy)]
pub(super) struct Sample {
    pub source: f64,
    pub speed: f64,
    pub sign: Rashi,
    pub degree: f64,
    /// Divisional longitude in the nakshatra frame (not necessarily normalized).
    pub nak_longitude: f64,
}

impl Criterion {
    fn matches(self, s: Sample) -> bool {
        match self {
            Criterion::Sign(sign) => s.sign == sign,
            Criterion::Nakshatra { nakshatra: n, pada } => {
                let pos = NakshatraPosition::from_longitude(s.nak_longitude);
                pos.nakshatra == n && pada.map_or(true, |p| pos.pada == p)
            }
            Criterion::Degree { sign, from, to } => sign.is_none_or(|x| x == s.sign) && s.degree >= from && s.degree < to,
        }
    }
}

/// D1 longitude breakpoints at which the selected varga's mapping can jump.
fn source_boundaries(varga: Varga, method: u8) -> (Vec<f64>, f64) {
    let mut edges = Vec::new();
    let mut min_width = f64::INFINITY;
    for sign in 0..12 {
        let local: Vec<f64> = if varga == Varga::D30 && method != 2 {
            if sign % 2 == 0 { vec![0., 5., 10., 18., 25., 30.] }
            else { vec![0., 5., 12., 20., 25., 30.] }
        } else {
            let n = varga.divisions() as usize;
            (0..=n).map(|i| 30.0 * i as f64 / n as f64).collect()
        };
        for pair in local.windows(2) { min_width = min_width.min(pair[1] - pair[0]); }
        for &x in local.iter().take(local.len() - 1) { edges.push(sign as f64 * 30.0 + x); }
    }
    let base = edges.clone();
    for shift in [-360.0, 360.0] { edges.extend(base.iter().map(|x| x + shift)); }
    edges.sort_by(|a, b| a.total_cmp(b));
    (edges, min_width)
}

fn angular_delta(a: f64, b: f64) -> f64 { (a - b + 180.0).rem_euclid(360.0) - 180.0 }

/// Gaps smaller than this (~0.9 s, well above the ~0.02 s bisection
/// precision) count as touching when the results of separate condition
/// searches are combined, so rounding cannot slice one placement into slivers.
const COMBINE_EPSILON: f64 = 1e-5;

/// Order, drop empties, and merge intervals separated by less than
/// [`COMBINE_EPSILON`].
pub(super) fn normalize(mut intervals: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    intervals.retain(|(start, end)| *end > *start);
    intervals.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut out: Vec<(f64, f64)> = Vec::new();
    for (start, end) in intervals {
        let touching = match out.last() {
            Some(&(_, last_end)) => start - last_end <= COMBINE_EPSILON,
            None => false,
        };
        if touching {
            let last = out.last_mut().unwrap();
            last.1 = last.1.max(end);
        } else {
            out.push((start, end));
        }
    }
    out
}

/// Times present in **both** sorted condition interval sets.
pub(super) fn intersect(a: &[(f64, f64)], b: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let (sorted_a, sorted_b) = (normalize(a.to_vec()), normalize(b.to_vec()));
    let (mut i, mut j) = (0usize, 0usize);
    let mut out = Vec::new();
    while i < sorted_a.len() && j < sorted_b.len() {
        let (start, end) = (sorted_a[i].0.max(sorted_b[j].0), sorted_a[i].1.min(sorted_b[j].1));
        if end > start { out.push((start, end)); }
        if sorted_a[i].1 <= sorted_b[j].1 { i += 1; } else { j += 1; }
    }
    normalize(out)
}

/// Times present in **either** of two condition interval sets.
pub(super) fn union(a: &[(f64, f64)], b: &[(f64, f64)]) -> Vec<(f64, f64)> {
    normalize(a.iter().copied().chain(b.iter().copied()).collect())
}

/// Bisect a continuous, monotonic scalar crossing within a known bracket.
fn crossing<F>(mut lo: f64, mut hi: f64, mut low_value: f64, target: f64, f: &F) -> Result<f64, String>
where F: Fn(f64) -> Result<f64, String> {
    for _ in 0..36 {
        if (hi - lo) * 86400.0 <= 0.02 { break; }
        let mid = (lo + hi) / 2.0;
        let value = f(mid)?;
        if (value < target) == (low_value < target) { lo = mid; low_value = value; } else { hi = mid; }
    }
    Ok((lo + hi) / 2.0)
}

/// Analyze a monotonic source-longitude stretch, splitting first at varga
/// boundaries, then at every relevant degree or nakshatra boundary.
fn monotonic<F>(a: f64, b: f64, left: Sample, right: Sample, edges: &[f64], criterion: Criterion,
    sample: &F, found: &mut Vec<(f64, f64)>) -> Result<(), String>
where F: Fn(f64) -> Result<Sample, String> {
    let end_lon = left.source + angular_delta(right.source, left.source);
    let (low, high) = (left.source.min(end_lon), left.source.max(end_lon));
    let mut cuts = vec![a, b];
    let index = edges.partition_point(|&edge| edge <= low + 1e-10);
    for &edge in edges[index..].iter().take_while(|&&edge| edge < high - 1e-10) {
        let f = |jd| Ok(left.source + angular_delta(sample(jd)?.source, left.source));
        cuts.push(crossing(a, b, left.source, edge, &f)?);
    }
    cuts.sort_by(|x, y| x.total_cmp(y));
    for pair in cuts.windows(2) {
        let (start, end) = (pair[0], pair[1]);
        if end <= start { continue; }
        // Stay just inside a varga division: its exact edge belongs to one
        // branch and may otherwise make the continuous value jump by 30°.
        let inset = ((end - start) / 4.0).min(0.02 / 86400.0);
        let (x, y) = (start + inset, end - inset);
        let sx = sample(x)?;
        let sy = sample(y)?;
        let mut local = vec![start, end];
        match criterion {
            Criterion::Sign(_) => {}
            Criterion::Degree { from, to, .. } => {
                for boundary in [from, to] {
                    if boundary > sx.degree.min(sy.degree) && boundary < sx.degree.max(sy.degree) {
                        let f = |jd| Ok(sample(jd)?.degree);
                        local.push(crossing(x, y, sx.degree, boundary, &f)?);
                    }
                }
            }
            Criterion::Nakshatra { nakshatra: n, pada } => {
                // Cut at the edges of one nakshatra (33°20′ of longitude) or,
                // when a pada is chosen, at the edges of its chosen quarter.
                let width = 40.0 / 3.0;
                let (first, span) = match pada {
                    Some(p) => {
                        let cell = width / 4.0;
                        (n.index() as f64 * width + (p - 1) as f64 * cell, cell)
                    }
                    None => (n.index() as f64 * width, width),
                };
                for cycle in -2..=2 {
                    for boundary in [first + cycle as f64 * 360.0, first + span + cycle as f64 * 360.0] {
                        if boundary > sx.nak_longitude.min(sy.nak_longitude) && boundary < sx.nak_longitude.max(sy.nak_longitude) {
                            let f = |jd| Ok(sample(jd)?.nak_longitude);
                            local.push(crossing(x, y, sx.nak_longitude, boundary, &f)?);
                        }
                    }
                }
            }
        }
        local.sort_by(|x, y| x.total_cmp(y));
        for interval in local.windows(2) {
            if interval[1] <= interval[0] { continue; }
            if criterion.matches(sample((interval[0] + interval[1]) / 2.0)?) {
                if let Some(last) = found.last_mut() {
                    if interval[0] == last.1 {
                        last.1 = interval[1];
                        continue;
                    }
                }
                found.push((interval[0], interval[1]));
            }
        }
    }
    Ok(())
}

pub(super) fn search<F>(start: f64, end: f64, varga: Varga, method: u8, criterion: Criterion, sample: F)
    -> Result<Vec<(f64, f64)>, String>
where F: Fn(f64) -> Result<Sample, String> {
    let (edges, smallest_band) = source_boundaries(varga, method);
    // Conservative 20°/day bound exceeds supported geocentric planetary
    // speeds. A step spans at most half the narrowest source-varga band.
    let step = (smallest_band / 40.0).min(0.25);
    let mut found = Vec::new();
    let mut a = start;
    let mut left = sample(a)?;
    while a < end {
        let b = (a + step).min(end);
        let right = sample(b)?;
        // Split at a retrograde station so a narrow interval entered and left
        // between sample times is not lost when endpoint predicates agree.
        if left.speed * right.speed < 0.0 {
            let station = crossing(a, b, left.speed, 0.0, &|jd| Ok(sample(jd)?.speed))?;
            let pivot = sample(station)?;
            monotonic(a, station, left, pivot, &edges, criterion, &sample, &mut found)?;
            monotonic(station, b, pivot, right, &edges, criterion, &sample, &mut found)?;
        } else {
            monotonic(a, b, left, right, &edges, criterion, &sample, &mut found)?;
        }
        a = b;
        left = right;
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jyotish_core::varga_position;

    fn point(source: f64, speed: f64, varga: Varga, method: u8, offset: f64) -> Sample {
        let source = source.rem_euclid(360.0);
        let v = varga_position(source, varga, method);
        Sample { source, speed, sign: v.rashi, degree: v.degree_in_sign, nak_longitude: v.longitude() - offset }
    }

    #[test]
    fn intersect_keeps_only_mutual_time() {
        let a = [(0.0, 2.0), (3.0, 5.0), (6.0, 7.0)];
        let b = [(1.0, 4.0), (6.5, 8.0)];
        let out = intersect(&a, &b);
        assert_eq!(out, vec![(1.0, 2.0), (3.0, 4.0), (6.5, 7.0)]);
        assert!(intersect(&[(0.0, 1.0)], &[(2.0, 3.0)]).is_empty());
    }

    #[test]
    fn union_merges_only_touching_pieces() {
        assert_eq!(union(&[(0.0, 1.0)], &[(1.0 + COMBINE_EPSILON / 2.0, 2.0)]), vec![(0.0, 2.0)]);
        assert_eq!(
            union(&[(0.0, 1.0)], &[(1.01, 2.0), (0.5, 0.8)]),
            vec![(0.0, 1.0), (1.01, 2.0)]
        );
        assert_eq!(union(&[(0.0, 3.0)], &[(1.0, 2.0)]), vec![(0.0, 3.0)]);
    }

    #[test]
    fn finds_windows_shorter_than_a_sample_step() {
        let criterion = Criterion::Degree { sign: None, from: 14.12, to: 14.13 };
        let found = search(0.0, 1.0, Varga::D60, 1, criterion, |t| Ok(point(10.0*t, 10.0, Varga::D60, 1, 0.0))).unwrap();
        assert_eq!(found.len(), 20);
        for (start, end) in found {
            assert!(((end-start) * 86400.0 - 1.44).abs() < 0.1);
            assert!(criterion.matches(point(10.0*(start+end)/2.0, 10.0, Varga::D60, 1, 0.0)));
        }
    }

    #[test]
    fn detects_both_passages_around_retrograde_station() {
        let criterion = Criterion::Degree { sign: Some(Rashi::Mesha), from: 15.001, to: 15.011 };
        let trajectory = |t: f64| point(15.0 + 2.0*(t-0.37).powi(2), 4.0*(t-0.37), Varga::D1, 1, 0.0);
        let found = search(0.0, 1.0, Varga::D1, 1, criterion, |t| Ok(trajectory(t))).unwrap();
        assert_eq!(found.len(), 2);
        let inner = (0.001_f64 / 2.0).sqrt();
        let outer = (0.011_f64 / 2.0).sqrt();
        for (actual, expected) in [found[0].0, found[0].1, found[1].0, found[1].1].into_iter()
            .zip([0.37-outer, 0.37-inner, 0.37+inner, 0.37+outer]) {
            assert!((actual-expected).abs()*86400.0 < 0.1);
        }
    }

    #[test]
    fn reversed_division_and_unequal_d30_bands_are_split() {
        let criterion = Criterion::Degree { sign: None, from: 5.0, to: 6.0 };
        let reverse = search(0.0, 1.0, Varga::D12, 2, criterion, |t| Ok(point(30.0 + 10.0*t, 10.0, Varga::D12, 2, 0.0))).unwrap();
        assert_eq!(reverse.len(), 4);
        let d30_criterion = Criterion::Degree { sign: None, from: 10.0, to: 20.0 };
        let d30 = search(0.0, 1.0, Varga::D30, 1, d30_criterion, |t| Ok(point(4.0 + 8.0*t, 8.0, Varga::D30, 1, 0.0))).unwrap();
        assert_eq!(d30.len(), 1);
        assert!((d30[0].0 - 1.0/3.0).abs()*86400.0 < 0.1);
        assert!((d30[0].1 - 13.0/24.0).abs()*86400.0 < 0.1);
    }

    #[test]
    fn nakshatra_frame_wrap_does_not_split_a_continuous_interval() {
        let target = NakshatraPosition::from_longitude(335.5).nakshatra;
        let found = search(0.0, 1.0, Varga::D1, 1, Criterion::Nakshatra { nakshatra: target, pada: None },
            |t| Ok(point(359.0 + 2.0*t, 2.0, Varga::D1, 1, 24.0))).unwrap();
        assert_eq!(found.len(), 1);
        assert!((found[0].0 - 0.0).abs() < 1e-10 && (found[0].1 - 1.0).abs() < 1e-10);
    }

    #[test]
    fn pada_interval_spans_only_the_chosen_quarter() {
        // Source at 10° per day inside Ashwini (0–40/3°): each pada spans
        // 40/12°, so the 2nd pada (3°20′–6°40′) lasts 1/3–2/3 days here.
        let criterion = Criterion::Nakshatra { nakshatra: Nakshatra::Ashwini, pada: Some(2) };
        let found = search(0.0, 1.0, Varga::D1, 1, criterion,
            |t| Ok(point(10.0*t, 10.0, Varga::D1, 1, 0.0))).unwrap();
        assert_eq!(found.len(), 1);
        assert!((found[0].0 - 1.0/3.0).abs() < 1e-6, "pada start {:?}", found);
        assert!((found[0].1 - 2.0/3.0).abs() < 1e-6, "pada end {:?}", found);
        // A neighboring pada in the same nakshatra shifts the window.
        let shifted = search(0.0, 1.0, Varga::D1, 1,
            Criterion::Nakshatra { nakshatra: Nakshatra::Ashwini, pada: Some(1) },
            |t| Ok(point(10.0*t, 10.0, Varga::D1, 1, 0.0))).unwrap();
        assert_eq!(shifted.len(), 1);
        assert!((shifted[0].0 - 0.0).abs() < 1e-6 && (shifted[0].1 - 1.0/3.0).abs() < 1e-6);
    }
}
