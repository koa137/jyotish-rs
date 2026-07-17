# Comparative Analysis Tab Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a "Compare" tab that scans every saved chart in a category, casts each through the engine, and displays which sign / house / nakshatra / conjunction placements are over- and under-represented versus a user-selectable baseline, per divisional chart.

**Architecture:** A pure `jyotish-core::compare` module does all counting and enrichment on ephemeris-free placement structs (unit-testable in isolation). The Tauri backend adds an `analyze_category` command that loads `charts.json`, casts the category + baseline charts, reduces each to placement structs, calls the core aggregator, and returns a compact camelCase DTO. A self-contained `CompareView` Solid component renders it.

**Tech Stack:** Rust (jyotish-core, Tauri v2 backend), Solid.js + Tailwind (desktop UI), Vitest + `cargo test`.

## Global Constraints

- Package manager for the desktop app is **Bun** (`bun run …`, `bunx …`) — never npm.
- The engine crates build/test via plain `cargo test` (they are `default-members`); the `src-tauri` crate is excluded from `default-members`, so its tests run with `cargo test -p desktop` (see the crate name in `desktop/src-tauri/Cargo.toml`).
- Backend response DTOs use `#[serde(rename_all = "camelCase")]`; command *input* structs that mirror `BirthInput` (settings) keep snake_case field names (e.g. `varga_methods`). Tauri v2 auto-converts camelCase JS command-argument keys to snake_case Rust parameter names (so JS `minSupport` → Rust `min_support`).
- Grahas are indexed by `Graha::ALL` order (Sun = 0 … Ketu = 8); `p.graha as usize` equals `p.graha.index()`. This matches existing code in `build_chart_response`.
- Bodies analyzed in v1: the 9 grahas + Lagna. Conjunctions cover the 9 grahas only (36 unordered pairs); Lagna is excluded from conjunctions and from the house metric.
- Default minimum-support threshold: **3 charts**.
- English names are the display default (`Rashi::english_name`, `Graha::english_name`, `Nakshatra::name`).

---

## File Structure

- **Create** `crates/jyotish-core/src/compare.rs` — pure aggregator: placement input types, `Cell`, `analyze_varga`. One responsibility: turn placement lists into enrichment tables.
- **Modify** `crates/jyotish-core/src/lib.rs` — declare + re-export the `compare` module.
- **Modify** `desktop/src-tauri/src/lib.rs` — refactor `BirthData` construction into `birthdata_from`; add `chart_placements` reducer, `analyze_category` command + `run_analysis` inner fn + DTO structs; register the command.
- **Create** `desktop/src/compare/analysis.ts` — pure presentation helpers (sort, ratio label) + Vitest-friendly.
- **Create** `desktop/src/compare/analysis.test.ts` — Vitest for the helpers.
- **Create** `desktop/src/compare/CompareView.tsx` — the tab UI.
- **Modify** `desktop/src/lib/types.ts` — `AnalysisResponse` and related types.
- **Modify** `desktop/src/App.tsx` — register the "compare" tab and mount `CompareView`.

---

### Task 1: Core module — placement types, `house_of`, and `Cell`

**Files:**
- Create: `crates/jyotish-core/src/compare.rs`
- Modify: `crates/jyotish-core/src/lib.rs:29` (module decl) and `:45` (re-export)
- Test: inline `#[cfg(test)]` in `compare.rs`

**Interfaces:**
- Consumes: `crate::graha::Graha`, `crate::rashi::Rashi`, `crate::nakshatra::Nakshatra`.
- Produces:
  - `pub struct BodyPlacement { pub sign: Rashi, pub nakshatra: Nakshatra }` (Clone, Copy)
  - `pub struct VargaPlacements { pub lagna: BodyPlacement, pub bodies: [BodyPlacement; 9] }` (Clone, Copy)
  - `pub enum Body { Graha(Graha), Lagna }` (Clone, Copy, PartialEq)
  - `pub fn house_of(body_sign: Rashi, lagna_sign: Rashi) -> usize` — 0-based house index (0 = 1st house)
  - `pub struct Cell { pub bucket: usize, pub cat_count: u32, pub cat_pct: f64, pub base_count: u32, pub base_pct: f64, pub ratio: Option<f64>, pub score: f64, pub low_confidence: bool, pub only_in_group: bool }`
  - `pub fn cell(bucket: usize, cat_count: u32, cat_n: u32, base_count: u32, base_n: u32, min_support: u32) -> Cell`

- [ ] **Step 1: Write the failing test**

Add to a new file `crates/jyotish-core/src/compare.rs`:

```rust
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
```

Then wire the module in `crates/jyotish-core/src/lib.rs`. Add `pub mod compare;` next to the other `pub mod` lines (after line 20, `pub mod ayanamsa;`... place it alphabetically after `pub mod aspect;`), and add a re-export line after line 32:

```rust
pub mod compare;
```

```rust
pub use compare::{cell, house_of, Body, BodyPlacement, Cell, VargaPlacements};
```

- [ ] **Step 2: Run the tests to verify they fail**

Run: `cargo test -p jyotish-core compare::`
Expected: FAIL — the file/module does not compile yet until both edits are saved; once saved, the four tests should be discovered. If you see "unresolved module", confirm `pub mod compare;` was added to `lib.rs`.

- [ ] **Step 3: (Implementation already written in Step 1)**

The module body above is the implementation. No additional code needed for this task.

- [ ] **Step 4: Run the tests to verify they pass**

Run: `cargo test -p jyotish-core compare::`
Expected: PASS — 4 tests (`house_counts_whole_sign_from_lagna`, `cell_computes_enrichment_and_flags`, `cell_flags_low_confidence_below_min_support`, `cell_flags_only_in_group_when_baseline_empty`).

- [ ] **Step 5: Commit**

```bash
git add crates/jyotish-core/src/compare.rs crates/jyotish-core/src/lib.rs
git commit -m "feat(core): compare module scaffold — placements, house_of, enrichment cell"
```

---

### Task 2: Core `analyze_varga` — sign / house / nakshatra / conjunction tables

**Files:**
- Modify: `crates/jyotish-core/src/compare.rs` (append below the `cell` fn, above `#[cfg(test)]`)
- Modify: `crates/jyotish-core/src/lib.rs:45` (extend the re-export)
- Test: inline `#[cfg(test)]` in `compare.rs`

**Interfaces:**
- Consumes: `VargaPlacements`, `Body`, `Cell`, `cell`, `house_of` (Task 1).
- Produces:
  - `pub struct BodyCells { pub body: Body, pub cells: Vec<Cell> }`
  - `pub struct ConjCell { pub a: Graha, pub b: Graha, pub cell: Cell }`
  - `pub struct MetricTables { pub sign: Vec<BodyCells>, pub house: Vec<BodyCells>, pub nakshatra: Vec<BodyCells>, pub conjunctions: Vec<ConjCell> }`
  - `pub fn analyze_varga(category: &[VargaPlacements], baseline: &[VargaPlacements], min_support: u32) -> MetricTables`
  - `pub const ANALYZED_BODIES: [Body; 10]` — 9 grahas then Lagna

- [ ] **Step 1: Write the failing test**

Append to the `#[cfg(test)] mod tests` block in `compare.rs`:

```rust
    // Build a VargaPlacements with every graha and the lagna in `sign`, and a
    // fixed nakshatra, for concise fixtures.
    fn all_in(sign: Rashi) -> VargaPlacements {
        let p = BodyPlacement { sign, nakshatra: Nakshatra::Ashwini };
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
    fn analyze_house_excludes_lagna_and_has_nine_bodies() {
        let cat = vec![all_in(Rashi::Mesha)];
        let base = vec![all_in(Rashi::Mesha)];
        let tables = analyze_varga(&cat, &base, 3);
        assert_eq!(tables.house.len(), 9);
        // All bodies share the lagna's sign → 1st house (bucket 0).
        assert_eq!(tables.house[0].cells[0].cat_count, 1);
    }
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `cargo test -p jyotish-core compare::tests::analyze`
Expected: FAIL to compile — `analyze_varga`, `MetricTables`, `ANALYZED_BODIES` not defined.

- [ ] **Step 3: Write the implementation**

Insert this above the `#[cfg(test)]` block in `compare.rs`:

```rust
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

/// All four metric tables for a single divisional chart.
#[derive(Debug, Clone, PartialEq)]
pub struct MetricTables {
    pub sign: Vec<BodyCells>,
    pub house: Vec<BodyCells>,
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

    MetricTables { sign, house, nakshatra, conjunctions }
}
```

Extend the re-export in `crates/jyotish-core/src/lib.rs` (the line added in Task 1):

```rust
pub use compare::{
    analyze_varga, cell, house_of, Body, BodyCells, BodyPlacement, Cell, ConjCell, MetricTables,
    VargaPlacements, ANALYZED_BODIES,
};
```

- [ ] **Step 4: Run the tests to verify they pass**

Run: `cargo test -p jyotish-core compare::`
Expected: PASS — all Task 1 + Task 2 tests (7 total).

- [ ] **Step 5: Commit**

```bash
git add crates/jyotish-core/src/compare.rs crates/jyotish-core/src/lib.rs
git commit -m "feat(core): analyze_varga — sign/house/nakshatra/conjunction enrichment tables"
```

---

### Task 3: Backend reducer — `birthdata_from` refactor + `chart_placements`

**Files:**
- Modify: `desktop/src-tauri/src/lib.rs` — extract `birthdata_from`; add `chart_placements`
- Test: `desktop/src-tauri/src/lib.rs` `#[cfg(test)]` module (a real Moshier cast)

**Interfaces:**
- Consumes: `Chart`, `BirthInput`, `varga_method`, `Varga::SHODASAVARGA`, `varga_position`, `NakshatraPosition`, and `jyotish_core::{BodyPlacement, VargaPlacements}`.
- Produces:
  - `fn birthdata_from(birth: &BirthInput) -> Result<BirthData, String>`
  - `fn chart_placements(chart: &Chart) -> Vec<VargaPlacements>` (aligned to `Varga::SHODASAVARGA` order) — takes the per-varga method from `birth` via a small wrapper `chart_placements_for(chart, birth)`

- [ ] **Step 1: Refactor `BirthData` construction into a helper (no behavior change)**

In `cast_chart` (around `desktop/src-tauri/src/lib.rs:388`), replace the inline `BirthData { … }` construction with a call to a new helper. Add the helper near `settings_for` (after line ~195):

```rust
/// Build engine [`BirthData`] from a UI [`BirthInput`], resolving its time zone.
fn birthdata_from(birth: &BirthInput) -> Result<BirthData, String> {
    let tz: Tz = birth
        .timezone
        .parse()
        .map_err(|_| format!("Unknown time zone: {}", birth.timezone))?;
    Ok(BirthData {
        year: birth.year,
        month: birth.month,
        day: birth.day,
        hour: birth.hour,
        minute: birth.minute,
        second: birth.second,
        zone: Zone::Iana(tz),
        latitude: birth.latitude,
        longitude: birth.longitude,
    })
}
```

Then rewrite the body of `cast_chart` to:

```rust
#[tauri::command]
fn cast_chart(birth: BirthInput) -> Result<ChartResponse, String> {
    let bd = birthdata_from(&birth)?;
    check_jd_range(bd.julian_day_ut().map_err(|e| e.to_string())?)?;
    let settings = settings_for(&birth);
    let chart = engine_cast(&bd, settings).map_err(|e| e.to_string())?;
    build_chart_response(&chart, &birth)
}
```

- [ ] **Step 2: Add the `chart_placements_for` reducer with a failing test**

Add the reducer near `build_chart_response` (it needs `jyotish_core::{BodyPlacement, VargaPlacements}` — extend the existing `use jyotish_core::{…}` import at line 8 to include them):

```rust
/// Reduce a cast chart to per-varga placement structs for comparative analysis:
/// each varga's nine grahas + lagna, as (sign, nakshatra). Aligned to
/// `Varga::SHODASAVARGA` order.
fn chart_placements_for(chart: &Chart, birth: &BirthInput) -> Vec<VargaPlacements> {
    Varga::SHODASAVARGA
        .iter()
        .map(|&v| {
            let method = varga_method(birth, v);
            let mut bodies: [Option<BodyPlacement>; 9] = [None; 9];
            for p in &chart.grahas {
                let vp = varga_position(p.longitude, v, method);
                let nak = NakshatraPosition::from_longitude(vp.longitude());
                bodies[p.graha as usize] = Some(BodyPlacement {
                    sign: vp.rashi,
                    nakshatra: nak.nakshatra,
                });
            }
            let vl = varga_position(chart.lagna.longitude, v, method);
            let vl_nak = NakshatraPosition::from_longitude(vl.longitude());
            VargaPlacements {
                lagna: BodyPlacement { sign: vl.rashi, nakshatra: vl_nak.nakshatra },
                bodies: std::array::from_fn(|i| bodies[i].expect("all nine grahas are present")),
            }
        })
        .collect()
}
```

Add a test to the crate's `#[cfg(test)] mod tests` block (find it near line 1060, which already declares `SIDEREAL_LOCK`). This casts the New Delhi example on the Moshier fallback:

```rust
    #[test]
    fn chart_placements_has_16_vargas_with_full_bodies() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let birth = BirthInput {
            year: 1990, month: 3, day: 15, hour: 14, minute: 30, second: 0,
            timezone: "Asia/Kolkata".into(),
            latitude: 28.6139, longitude: 77.209,
            ayanamsa: None, node: None, varga_methods: None,
        };
        let bd = birthdata_from(&birth).unwrap();
        let chart = engine_cast(&bd, settings_for(&birth)).unwrap();
        let placements = chart_placements_for(&chart, &birth);
        assert_eq!(placements.len(), 16); // Shodasavarga
        // D1 is first; its lagna sign must equal the cast chart's lagna sign.
        assert_eq!(placements[0].lagna.sign, chart.lagna.rashi);
        // Every graha's D1 sign matches the cast chart.
        for p in &chart.grahas {
            assert_eq!(placements[0].bodies[p.graha as usize].sign, p.rashi);
        }
    }
```

(If the `BirthInput` literal above does not compile because fields were added later, construct it to match the current struct — every field is shown in the definition at `lib.rs:22`.)

- [ ] **Step 3: Run the test to verify it fails, then passes after the code compiles**

Run: `cargo test -p desktop chart_placements_has_16_vargas`
Expected: first FAIL to compile if the reducer/import is missing; after adding both, PASS.

- [ ] **Step 4: Verify the whole crate still builds and existing tests pass**

Run: `cargo test -p desktop`
Expected: PASS — existing tests plus the new one. (The `cast_chart` refactor is behavior-preserving.)

- [ ] **Step 5: Commit**

```bash
git add desktop/src-tauri/src/lib.rs
git commit -m "feat(desktop): birthdata_from helper + chart_placements reducer for analysis"
```

---

### Task 4: Backend command — `analyze_category` + `run_analysis` + DTO

**Files:**
- Modify: `desktop/src-tauri/src/lib.rs` — input structs, DTO structs, `run_analysis`, `analyze_category`, handler registration
- Test: `#[cfg(test)]` in `lib.rs` — `run_analysis` over hand-built `SavedChart`s

**Interfaces:**
- Consumes: `SavedChart`, `read_json`, `config_dir`, `birthdata_from`, `chart_placements_for`, `settings_for`, `check_jd_range`, and `jyotish_core::{analyze_varga, MetricTables, Body, ANALYZED_BODIES}`, `Varga::SHODASAVARGA`, `Rashi`, `Graha`, `Nakshatra`.
- Produces: `#[tauri::command] fn analyze_category(app, category, baseline, settings, min_support) -> Result<AnalysisResponse, String>` and the testable `fn run_analysis(charts: &[SavedChart], category: &str, baseline: &BaselineSpec, settings: &AnalysisSettings, min_support: u32) -> Result<AnalysisResponse, String>`.

- [ ] **Step 1: Write the failing test**

Add to the crate's `#[cfg(test)] mod tests` block:

```rust
    fn saved(id: &str, name: &str, category: Option<&str>) -> SavedChart {
        SavedChart {
            id: id.into(),
            name: name.into(),
            place: "New Delhi".into(),
            date: "1990-03-15".into(),
            time: "14:30:00".into(),
            timezone: "Asia/Kolkata".into(),
            latitude: 28.6139,
            longitude: 77.209,
            category: category.map(|c| c.into()),
        }
    }

    #[test]
    fn run_analysis_counts_category_and_baseline() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let charts = vec![
            saved("1", "A", Some("Cat")),
            saved("2", "B", Some("Cat")),
            saved("3", "C", None), // baseline (outside the category)
        ];
        let settings = AnalysisSettings { ayanamsa: None, node: None, varga_methods: None };
        let baseline = BaselineSpec { mode: "allOthers".into(), category: None };
        let res = run_analysis(&charts, "Cat", &baseline, &settings, 3).unwrap();

        assert_eq!(res.n_category, 2);
        assert_eq!(res.n_baseline, 1);
        assert_eq!(res.vargas.len(), 16);
        assert_eq!(res.vargas[0].code, "D1");
        // Sign table has 10 bodies (9 grahas + Lagna); house has 9.
        assert_eq!(res.vargas[0].sign.len(), 10);
        assert_eq!(res.vargas[0].house.len(), 9);
        assert_eq!(res.vargas[0].conjunctions.len(), 36);
        // The two identical category charts place each graha's sign in exactly
        // one bucket with count 2.
        let sun = &res.vargas[0].sign[0];
        assert_eq!(sun.body, "Sun");
        assert_eq!(sun.cells.iter().map(|c| c.cat_count).sum::<u32>(), 2);
    }
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `cargo test -p desktop run_analysis_counts`
Expected: FAIL to compile — the structs/functions do not exist yet.

- [ ] **Step 3: Write the implementation**

Add near the other command structs (e.g. just above `#[tauri::command] fn analyze_category`). First the input + DTO structs:

```rust
/// Calculation settings for the analysis (same knobs as a birth cast).
#[derive(Debug, Deserialize)]
struct AnalysisSettings {
    #[serde(default)]
    ayanamsa: Option<String>,
    #[serde(default)]
    node: Option<String>,
    #[serde(default)]
    varga_methods: Option<BTreeMap<String, u8>>,
}

/// Which charts form the comparison baseline.
/// `mode`: `"allOthers"` (every chart not in the category), `"whole"` (all saved
/// charts), or `"category"` (another category named by `category`).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BaselineSpec {
    mode: String,
    #[serde(default)]
    category: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CellDto {
    bucket: String,
    cat_count: u32,
    cat_pct: f64,
    base_count: u32,
    base_pct: f64,
    /// `cat_pct / base_pct`; `None` when the baseline never shows this bucket.
    ratio: Option<f64>,
    score: f64,
    low_confidence: bool,
    only_in_group: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct BodyCellsDto {
    body: String,
    cells: Vec<CellDto>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ConjCellDto {
    a: String,
    b: String,
    #[serde(flatten)]
    cell: CellDto,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct VargaAnalysisDto {
    code: String,
    name: String,
    sign: Vec<BodyCellsDto>,
    house: Vec<BodyCellsDto>,
    nakshatra: Vec<BodyCellsDto>,
    conjunctions: Vec<ConjCellDto>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AnalysisResponse {
    category: String,
    n_category: usize,
    baseline_label: String,
    n_baseline: usize,
    min_support: u32,
    vargas: Vec<VargaAnalysisDto>,
}
```

Then the label helpers, cell mapping, and the two functions:

```rust
fn body_label(body: jyotish_core::Body) -> String {
    match body {
        jyotish_core::Body::Graha(g) => g.to_string(),
        jyotish_core::Body::Lagna => "Lagna".to_string(),
    }
}

fn cell_dto(c: &jyotish_core::Cell, label: String) -> CellDto {
    CellDto {
        bucket: label,
        cat_count: c.cat_count,
        cat_pct: c.cat_pct,
        base_count: c.base_count,
        base_pct: c.base_pct,
        ratio: c.ratio,
        score: c.score,
        low_confidence: c.low_confidence,
        only_in_group: c.only_in_group,
    }
}

/// Map a body's cells to DTOs, labelling each bucket via `label(bucket_index)`.
fn body_cells_dto(bc: &jyotish_core::BodyCells, label: impl Fn(usize) -> String) -> BodyCellsDto {
    BodyCellsDto {
        body: body_label(bc.body),
        cells: bc.cells.iter().map(|c| cell_dto(c, label(c.bucket))).collect(),
    }
}

fn sign_label(i: usize) -> String { Rashi::ALL[i].to_string() }
fn house_label(i: usize) -> String { format!("{}", i + 1) }
fn nak_label(i: usize) -> String { Nakshatra::ALL[i].name().to_string() }

/// Run the comparative analysis over an in-memory chart list. Split out from the
/// command so it is testable without an `AppHandle`.
fn run_analysis(
    charts: &[SavedChart],
    category: &str,
    baseline: &BaselineSpec,
    settings: &AnalysisSettings,
    min_support: u32,
) -> Result<AnalysisResponse, String> {
    let in_category = |c: &SavedChart| c.category.as_deref() == Some(category);
    let category_charts: Vec<&SavedChart> = charts.iter().filter(|c| in_category(c)).collect();
    if category_charts.is_empty() {
        return Err(format!("No charts in category \"{category}\"."));
    }
    let (baseline_charts, baseline_label): (Vec<&SavedChart>, String) = match baseline.mode.as_str() {
        "whole" => (charts.iter().collect(), "whole library".into()),
        "category" => {
            let name = baseline.category.clone().unwrap_or_default();
            (
                charts.iter().filter(|c| c.category.as_deref() == Some(name.as_str())).collect(),
                format!("category \"{name}\""),
            )
        }
        // "allOthers" (default)
        _ => (
            charts.iter().filter(|c| !in_category(c)).collect(),
            "all other charts".into(),
        ),
    };

    // Cast every needed chart once (guarding sweph's process-global sidereal mode).
    let cast = |c: &SavedChart| -> Result<Vec<VargaPlacements>, String> {
        let birth = saved_to_birth_input(c, settings);
        let bd = birthdata_from(&birth)?;
        check_jd_range(bd.julian_day_ut().map_err(|e| e.to_string())?)?;
        let chart = engine_cast(&bd, settings_for(&birth)).map_err(|e| e.to_string())?;
        Ok(chart_placements_for(&chart, &birth))
    };

    let cat_placements: Vec<Vec<VargaPlacements>> =
        category_charts.iter().map(|c| cast(c)).collect::<Result<_, _>>()?;
    let base_placements: Vec<Vec<VargaPlacements>> =
        baseline_charts.iter().map(|c| cast(c)).collect::<Result<_, _>>()?;

    let vargas = Varga::SHODASAVARGA
        .iter()
        .enumerate()
        .map(|(vi, v)| {
            let cat: Vec<VargaPlacements> = cat_placements.iter().map(|p| p[vi]).collect();
            let base: Vec<VargaPlacements> = base_placements.iter().map(|p| p[vi]).collect();
            let tables = jyotish_core::analyze_varga(&cat, &base, min_support);
            VargaAnalysisDto {
                code: v.code().to_string(),
                name: v.name().to_string(),
                sign: tables.sign.iter().map(|bc| body_cells_dto(bc, sign_label)).collect(),
                house: tables.house.iter().map(|bc| body_cells_dto(bc, house_label)).collect(),
                nakshatra: tables.nakshatra.iter().map(|bc| body_cells_dto(bc, nak_label)).collect(),
                conjunctions: tables
                    .conjunctions
                    .iter()
                    .map(|cc| ConjCellDto {
                        a: cc.a.to_string(),
                        b: cc.b.to_string(),
                        cell: cell_dto(&cc.cell, String::new()),
                    })
                    .collect(),
            }
        })
        .collect();

    Ok(AnalysisResponse {
        category: category.to_string(),
        n_category: category_charts.len(),
        baseline_label,
        n_baseline: baseline_charts.len(),
        min_support,
        vargas,
    })
}

/// Combine a saved chart's date/time/place with the app's analysis settings into
/// a `BirthInput` for casting.
fn saved_to_birth_input(c: &SavedChart, settings: &AnalysisSettings) -> BirthInput {
    // date "YYYY-MM-DD", time "HH:MM[:SS]".
    let d: Vec<i64> = c.date.split('-').filter_map(|x| x.parse().ok()).collect();
    let t: Vec<u32> = c.time.split(':').filter_map(|x| x.parse().ok()).collect();
    BirthInput {
        year: *d.first().unwrap_or(&2000) as i32,
        month: *d.get(1).unwrap_or(&1) as u32,
        day: *d.get(2).unwrap_or(&1) as u32,
        hour: *t.first().unwrap_or(&0),
        minute: *t.get(1).unwrap_or(&0),
        second: *t.get(2).unwrap_or(&0),
        timezone: c.timezone.clone(),
        latitude: c.latitude,
        longitude: c.longitude,
        ayanamsa: settings.ayanamsa.clone(),
        node: settings.node.clone(),
        varga_methods: settings.varga_methods.clone(),
    }
}

/// Comparative analysis over a category vs a baseline. Reads `charts.json`.
#[tauri::command]
fn analyze_category(
    app: AppHandle,
    category: String,
    baseline: BaselineSpec,
    settings: AnalysisSettings,
    min_support: u32,
) -> Result<AnalysisResponse, String> {
    let charts: Vec<SavedChart> = read_json(&config_dir(&app)?.join("charts.json"))?;
    run_analysis(&charts, &category, &baseline, &settings, min_support)
}
```

Register the command in the `tauri::generate_handler![…]` list (`lib.rs:1962`), adding `analyze_category,` after `delete_chart,`.

Note: `#[serde(flatten)]` on `ConjCellDto.cell` inlines the cell fields (`catCount`, `ratio`, …) alongside `a`/`b`, so a conjunction row has the same field names as any other cell.

- [ ] **Step 4: Run the test to verify it passes**

Run: `cargo test -p desktop run_analysis_counts`
Expected: PASS. Then `cargo test -p desktop` — the whole crate still passes.

- [ ] **Step 5: Commit**

```bash
git add desktop/src-tauri/src/lib.rs
git commit -m "feat(desktop): analyze_category command + run_analysis with camelCase DTO"
```

---

### Task 5: Frontend types + presentation helpers (Vitest)

**Files:**
- Modify: `desktop/src/lib/types.ts` — append analysis types
- Create: `desktop/src/compare/analysis.ts` — pure sort/label helpers
- Create: `desktop/src/compare/analysis.test.ts` — Vitest

**Interfaces:**
- Produces (types.ts): `AnalysisCell`, `AnalysisBodyCells`, `AnalysisConjCell`, `AnalysisVarga`, `AnalysisResponse`, `SortMode`, `AnalysisMetric`.
- Produces (analysis.ts): `sortCells(cells, mode)`, `ratioLabel(cell)`, `pct(fraction)`.

- [ ] **Step 1: Write the failing Vitest**

Create `desktop/src/compare/analysis.test.ts`:

```ts
import { describe, it, expect } from "vitest";
import { sortCells, ratioLabel, pct } from "./analysis";
import type { AnalysisCell } from "../lib/types";

const cell = (over: Partial<AnalysisCell>): AnalysisCell => ({
  bucket: "X",
  catCount: 5,
  catPct: 0.1,
  baseCount: 5,
  basePct: 0.1,
  ratio: 1,
  score: 1,
  lowConfidence: false,
  onlyInGroup: false,
  ...over,
});

describe("sortCells", () => {
  const a = cell({ bucket: "A", score: 3, catPct: 0.1 });
  const b = cell({ bucket: "B", score: 0.5, catPct: 0.3 });
  const c = cell({ bucket: "C", score: 1, catPct: 0.2 });

  it("over-represented sorts by score descending", () => {
    expect(sortCells([a, b, c], "over").map((x) => x.bucket)).toEqual(["A", "C", "B"]);
  });
  it("under-represented sorts by score ascending", () => {
    expect(sortCells([a, b, c], "under").map((x) => x.bucket)).toEqual(["B", "C", "A"]);
  });
  it("raw sorts by category percentage descending", () => {
    expect(sortCells([a, b, c], "raw").map((x) => x.bucket)).toEqual(["B", "C", "A"]);
  });
  it("does not mutate the input array", () => {
    const input = [a, b, c];
    sortCells(input, "over");
    expect(input.map((x) => x.bucket)).toEqual(["A", "B", "C"]);
  });
});

describe("ratioLabel", () => {
  it("labels only-in-group cells", () => {
    expect(ratioLabel(cell({ onlyInGroup: true, ratio: null }))).toBe("only in group");
  });
  it("formats a multiplier with one decimal and ×", () => {
    expect(ratioLabel(cell({ ratio: 2.73 }))).toBe("2.7×");
  });
  it("formats sub-1 ratios", () => {
    expect(ratioLabel(cell({ ratio: 0.34 }))).toBe("0.3×");
  });
});

describe("pct", () => {
  it("renders a fraction as a rounded percentage", () => {
    expect(pct(0.24)).toBe("24%");
    expect(pct(0.055)).toBe("6%");
  });
});
```

- [ ] **Step 2: Run it to verify it fails**

Run: `cd desktop && bun run test -- analysis` (Vitest)
Expected: FAIL — `./analysis` module not found.

- [ ] **Step 3: Write the types and helpers**

Append to `desktop/src/lib/types.ts`:

```ts
/** One bucket's frequency + enrichment from the comparative analysis. */
export type AnalysisCell = {
  bucket: string;
  catCount: number;
  catPct: number;
  baseCount: number;
  basePct: number;
  /** catPct / basePct; null when the baseline never shows this bucket. */
  ratio: number | null;
  score: number;
  lowConfidence: boolean;
  onlyInGroup: boolean;
};

export type AnalysisBodyCells = { body: string; cells: AnalysisCell[] };

/** A conjunction row: two grahas plus the shared cell fields (flattened). */
export type AnalysisConjCell = AnalysisCell & { a: string; b: string };

export type AnalysisVarga = {
  code: string;
  name: string;
  sign: AnalysisBodyCells[];
  house: AnalysisBodyCells[];
  nakshatra: AnalysisBodyCells[];
  conjunctions: AnalysisConjCell[];
};

export type AnalysisResponse = {
  category: string;
  nCategory: number;
  baselineLabel: string;
  nBaseline: number;
  minSupport: number;
  vargas: AnalysisVarga[];
};

export type SortMode = "over" | "under" | "raw";
export type AnalysisMetric = "sign" | "house" | "nakshatra" | "conjunctions";
```

Create `desktop/src/compare/analysis.ts`:

```ts
import type { AnalysisCell, SortMode } from "../lib/types";

/** Sort a copy of the cells for display; never mutates the input. */
export function sortCells<T extends AnalysisCell>(cells: T[], mode: SortMode): T[] {
  const copy = [...cells];
  if (mode === "raw") return copy.sort((a, b) => b.catPct - a.catPct);
  if (mode === "under") return copy.sort((a, b) => a.score - b.score);
  return copy.sort((a, b) => b.score - a.score); // "over"
}

/** The enrichment badge text for a cell. */
export function ratioLabel(cell: AnalysisCell): string {
  if (cell.onlyInGroup || cell.ratio === null) return "only in group";
  return `${cell.ratio.toFixed(1)}×`;
}

/** A fraction in [0,1] as a rounded whole-percent string. */
export function pct(fraction: number): string {
  return `${Math.round(fraction * 100)}%`;
}
```

- [ ] **Step 4: Run it to verify it passes**

Run: `cd desktop && bun run test -- analysis`
Expected: PASS — all `sortCells`, `ratioLabel`, `pct` tests.

- [ ] **Step 5: Commit**

```bash
git add desktop/src/lib/types.ts desktop/src/compare/analysis.ts desktop/src/compare/analysis.test.ts
git commit -m "feat(desktop): analysis types + presentation helpers with tests"
```

---

### Task 6: Frontend `CompareView` — controls, invocation, results

**Files:**
- Create: `desktop/src/compare/CompareView.tsx`
- Modify: `desktop/src/App.tsx` — add the "compare" tab and mount the view

**Interfaces:**
- Consumes: `invoke("analyze_category", …)`, `AnalysisResponse`, `sortCells`, `ratioLabel`, `pct`, and the app's `ayanamsa`/`node`/`vargaMethods`/`categories` accessors.
- Produces: `export function CompareView(props: { categories: string[]; settings: () => { ayanamsa: string; node: string; varga_methods: Record<string, number> } })`.

- [ ] **Step 1: Create `CompareView.tsx`**

```tsx
import { createSignal, For, Show } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import type {
  AnalysisResponse,
  AnalysisBodyCells,
  AnalysisCell,
  AnalysisMetric,
  SortMode,
} from "../lib/types";
import { sortCells, ratioLabel, pct } from "./analysis";
import { INPUT, SELECT, BTN_PRIMARY, FIELD_LABEL, PANEL } from "../lib/ui";

const METRICS: [AnalysisMetric, string][] = [
  ["sign", "Sign"],
  ["house", "House"],
  ["nakshatra", "Nakshatra"],
  ["conjunctions", "Conjunctions"],
];
const SORTS: [SortMode, string][] = [
  ["over", "Over-represented"],
  ["under", "Under-represented"],
  ["raw", "Most common"],
];

/** A ranked bar list for one body (or the conjunctions list). Top 5, expandable. */
function CellList(props: { cells: AnalysisCell[]; sort: SortMode; total: number }) {
  const [expanded, setExpanded] = createSignal(false);
  const ranked = () => sortCells(props.cells, props.sort);
  const shown = () => (expanded() ? ranked() : ranked().slice(0, 5));
  return (
    <>
      <ul class="flex flex-col gap-1">
        <For each={shown()}>
          {(c) => (
            <li
              class="grid grid-cols-[1fr_auto_auto] items-center gap-2 text-[0.8rem]"
              classList={{ "opacity-40": c.lowConfidence }}
            >
              <div class="flex items-center gap-2 min-w-0">
                <span class="w-24 shrink-0 truncate">{c.bucket}</span>
                <span class="relative h-2 flex-1 rounded bg-panel-2">
                  <span class="absolute inset-y-0 left-0 rounded bg-line-strong opacity-50" style={{ width: pct(c.basePct) }} />
                  <span class="absolute inset-y-0 left-0 rounded bg-accent" style={{ width: pct(c.catPct) }} />
                </span>
              </div>
              <span class="w-10 text-right tabular-nums">{pct(c.catPct)}</span>
              <span
                class="w-24 text-right text-[0.72rem] tabular-nums"
                classList={{ "text-accent": (c.ratio ?? 0) > 1 || c.onlyInGroup, "text-faint": (c.ratio ?? 1) <= 1 }}
                title={`${c.catCount}/${props.total} in group · baseline ${pct(c.basePct)}`}
              >
                {ratioLabel(c)} · {c.catCount}/{props.total}
              </span>
            </li>
          )}
        </For>
      </ul>
      <Show when={props.cells.length > 5}>
        <button class="mt-1 text-[0.72rem] text-faint hover:text-fg" onClick={() => setExpanded(!expanded())}>
          {expanded() ? "show fewer" : `show all ${props.cells.length}`}
        </button>
      </Show>
    </>
  );
}

export function CompareView(props: {
  categories: string[];
  settings: () => { ayanamsa: string; node: string; varga_methods: Record<string, number> };
}) {
  const [category, setCategory] = createSignal("");
  const [baselineMode, setBaselineMode] = createSignal<"allOthers" | "whole" | "category">("allOthers");
  const [baselineCategory, setBaselineCategory] = createSignal<string>("");
  const [minSupport, setMinSupport] = createSignal(3);
  const [varga, setVarga] = createSignal("D1");
  const [metric, setMetric] = createSignal<AnalysisMetric>("sign");
  const [sort, setSort] = createSignal<SortMode>("over");
  const [result, setResult] = createSignal<AnalysisResponse | null>(null);
  const [loading, setLoading] = createSignal(false);
  const [error, setError] = createSignal<string | null>(null);

  const activeVarga = () => result()?.vargas.find((v) => v.code === varga());

  async function analyze() {
    if (!category()) return;
    setLoading(true);
    setError(null);
    try {
      const res = await invoke<AnalysisResponse>("analyze_category", {
        category: category(),
        baseline: { mode: baselineMode(), category: baselineMode() === "category" ? baselineCategory() : null },
        settings: props.settings(),
        minSupport: minSupport(),
      });
      setResult(res);
    } catch (e) {
      setError(String(e));
      setResult(null);
    } finally {
      setLoading(false);
    }
  }

  return (
    <div class="flex flex-col gap-5">
      <div class={`flex flex-wrap items-end gap-3 p-[0.9rem] ${PANEL}`}>
        <label class="block">
          <span class={FIELD_LABEL}>Compare category</span>
          <select class={`w-56 ${SELECT}`} value={category()} onChange={(e) => setCategory(e.currentTarget.value)}>
            <option value="">Select a category…</option>
            <For each={props.categories}>{(c) => <option value={c}>{c}</option>}</For>
          </select>
        </label>
        <label class="block">
          <span class={FIELD_LABEL}>Against</span>
          <select class={`w-48 ${SELECT}`} value={baselineMode()} onChange={(e) => setBaselineMode(e.currentTarget.value as never)}>
            <option value="allOthers">All other charts</option>
            <option value="whole">Whole library</option>
            <option value="category">Another category…</option>
          </select>
        </label>
        <Show when={baselineMode() === "category"}>
          <label class="block">
            <span class={FIELD_LABEL}>Baseline category</span>
            <select class={`w-48 ${SELECT}`} value={baselineCategory()} onChange={(e) => setBaselineCategory(e.currentTarget.value)}>
              <option value="">Select…</option>
              <For each={props.categories.filter((c) => c !== category())}>{(c) => <option value={c}>{c}</option>}</For>
            </select>
          </label>
        </Show>
        <label class="block">
          <span class={FIELD_LABEL}>Min charts</span>
          <input class={`w-20 ${INPUT}`} type="number" min="1" value={minSupport()} onInput={(e) => setMinSupport(Number(e.currentTarget.value) || 1)} />
        </label>
        <button class={BTN_PRIMARY} disabled={!category() || loading()} onClick={analyze}>
          {loading() ? "Analyzing…" : "Analyze"}
        </button>
      </div>

      <Show when={error()}>
        <p class="px-2 text-[0.84rem] text-error">{error()}</p>
      </Show>

      <Show
        when={result()}
        fallback={<p class="p-4 text-[0.9rem] text-faint">Choose a category and press Analyze.</p>}
      >
        {(res) => (
          <>
            <div class="flex flex-wrap items-center gap-3 text-[0.85rem]">
              <span class="text-muted">
                <b class="text-fg">{res().category}</b> · {res().nCategory} charts vs {res().nBaseline} baseline ({res().baselineLabel})
              </span>
              <Show when={res().nCategory < 10}>
                <span class="rounded bg-accent-soft px-2 py-0.5 text-[0.72rem] text-accent">⚠ small sample — treat with caution</span>
              </Show>
            </div>

            <div class="flex flex-wrap items-center gap-3">
              <select class={SELECT} value={varga()} onChange={(e) => setVarga(e.currentTarget.value)}>
                <For each={res().vargas}>{(v) => <option value={v.code}>{v.code} · {v.name}</option>}</For>
              </select>
              <div class="flex gap-1">
                <For each={METRICS}>
                  {([id, label]) => (
                    <button
                      class="rounded-md border border-line px-3 py-1 text-[0.8rem]"
                      classList={{ "bg-accent text-white border-transparent": metric() === id, "text-muted": metric() !== id }}
                      onClick={() => setMetric(id)}
                    >
                      {label}
                    </button>
                  )}
                </For>
              </div>
              <select class={`ml-auto ${SELECT}`} value={sort()} onChange={(e) => setSort(e.currentTarget.value as SortMode)}>
                <For each={SORTS}>{([id, label]) => <option value={id}>{label}</option>}</For>
              </select>
            </div>

            <Show when={activeVarga()}>
              {(v) => (
                <Show
                  when={metric() !== "conjunctions"}
                  fallback={
                    <section class={`p-[1.1rem] ${PANEL}`}>
                      <h3 class="mb-2 text-[0.9rem] font-semibold">Conjunctions</h3>
                      <CellList
                        cells={v().conjunctions.map((c) => ({ ...c, bucket: `${c.a} + ${c.b}` }))}
                        sort={sort()}
                        total={res().nCategory}
                      />
                    </section>
                  }
                >
                  <div class="grid grid-cols-[repeat(auto-fill,minmax(300px,1fr))] gap-4">
                    <For each={(v()[metric()] as AnalysisBodyCells[])}>
                      {(bc) => (
                        <section class={`p-[0.9rem] ${PANEL}`}>
                          <h3 class="mb-2 text-[0.88rem] font-semibold">{bc.body}</h3>
                          <CellList cells={bc.cells} sort={sort()} total={res().nCategory} />
                        </section>
                      )}
                    </For>
                  </div>
                </Show>
              )}
            </Show>
          </>
        )}
      </Show>
    </div>
  );
}
```

- [ ] **Step 2: Mount the tab in `App.tsx`**

Change the tab signal type (`desktop/src/App.tsx:586`):

```tsx
  const [tab, setTab] = createSignal<"chart" | "tithi" | "compare">("chart");
```

Add the import near the other view imports (top of the file):

```tsx
import { CompareView } from "./compare/CompareView";
```

Add the tab button by extending the tab list (`App.tsx:942`):

```tsx
              <For each={[["chart", "Chart"], ["tithi", "Tithi Pravesha"], ["compare", "Compare"]] as const}>
```

Add the mounted panel after the `tithi` panel block (after `App.tsx:1015`, the closing `</div>` of the tithi panel):

```tsx
            <div classList={{ hidden: tab() !== "compare" }}>
              <CompareView
                categories={categories()}
                settings={() => ({ ayanamsa: ayanamsa(), node: node(), varga_methods: vargaMethods() })}
              />
            </div>
```

- [ ] **Step 3: Type-check and build the frontend**

Run: `cd desktop && bunx tsc --noEmit && bun run build`
Expected: no type errors; Vite build succeeds. (`ui.ts` exports `INPUT, SELECT, BTN_PRIMARY, FIELD_LABEL, PANEL`; confirm any token you referenced — `bg-panel-2`, `text-faint`, `bg-accent-soft`, `border-line`, `text-error` — already appears elsewhere in the app, which it does.)

- [ ] **Step 4: Manual smoke check**

Run: `cd desktop && bun run tauri dev`
Steps: create at least 3 saved charts, assign 2+ to a category (File → Save Chart, set category on the birth sheet), open the **Compare** tab, pick the category, press **Analyze**. Expected: N counts render, varga/metric/sort controls switch the display, bars and enrichment badges appear.

- [ ] **Step 5: Commit**

```bash
git add desktop/src/compare/CompareView.tsx desktop/src/App.tsx
git commit -m "feat(desktop): Compare tab — category-vs-baseline enrichment view"
```

---

### Task 7: Full verification pass

**Files:** none (verification only)

- [ ] **Step 1: Engine tests**

Run: `cargo test`
Expected: PASS (all `default-members`, including the new `compare` tests).

- [ ] **Step 2: Desktop backend tests**

Run: `cargo test -p desktop`
Expected: PASS (including `chart_placements_has_16_vargas_with_full_bodies` and `run_analysis_counts_category_and_baseline`).

- [ ] **Step 3: Frontend tests + type-check**

Run: `cd desktop && bun run test && bunx tsc --noEmit`
Expected: PASS.

- [ ] **Step 4: Update the README roadmap**

In `README.md`, under the roadmap, add a checked line documenting the shipped feature (place it after the workspace dashboard line):

```markdown
- [x] Comparative analysis — category-vs-baseline enrichment of sign / house /
      nakshatra / conjunction placements across all vargas
```

- [ ] **Step 5: Commit**

```bash
git add README.md
git commit -m "docs: note comparative analysis tab in the roadmap"
```

---

## Self-Review Notes

- **Spec coverage:** bodies (9 grahas + Lagna) → Task 2 `ANALYZED_BODIES`; four metrics → Task 2 `analyze_varga`; raw % + enrichment + smoothed sort + min-support + only-in-group → Task 1 `cell`; user-selectable baseline (all-others/whole/category) → Task 4 `BaselineSpec`/`run_analysis`; all-16-vargas one pass, one-at-a-time UI → Task 4 loop + Task 6 varga picker; both-ends via sort → Task 5 `sortCells`; recompute on Analyze, current settings → Task 6 invocation; testing across core/desktop/frontend → Tasks 1–5, 7.
- **Type consistency:** `chart_placements_for` (not `chart_placements`) is used in Tasks 3–4; `analyze_varga`, `MetricTables`, `ANALYZED_BODIES`, `Body`, `Cell`, `BodyCells`, `ConjCell`, `VargaPlacements`, `BodyPlacement` are the exact re-exports; DTO field names serialize camelCase and match `types.ts` (`catCount`, `basePct`, `onlyInGroup`, `minSupport`, `nCategory`, `baselineLabel`).
- **Conjunction DTO:** `#[serde(flatten)]` inlines the cell, so `AnalysisConjCell = AnalysisCell & { a; b }` on the TS side is correct.
