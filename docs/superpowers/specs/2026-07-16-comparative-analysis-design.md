# Comparative Analysis Tab — Design

**Date:** 2026-07-16
**Status:** Approved design, pre-implementation

## Purpose

Let the user scan every saved chart in a category and surface the astrological
placements that **characterize** that group. If a category collects charts of
people who share a field of work, personality, or behaviour, this feature
reveals which signs, houses, nakshatras, and conjunctions are distinctively
common (and distinctively rare) across the group — per divisional chart.

The guiding insight: a raw "most common Venus placement" is misleading, because
every body has an inherent distribution across all people. The value comes from
placements that are **over- or under-represented relative to a baseline** of
other charts. Raw frequencies are shown too, but enrichment vs a baseline is the
headline metric.

## Scope (v1)

- **Bodies:** the 9 grahas (Sun…Ketu) + Lagna.
- **Metrics:** body-in-sign, body-in-house, body-in-nakshatra, and conjunctions
  (graha pairs sharing a sign).
- **Divisional charts:** all 16 vargas (D1–D60) computed in one pass; the UI
  shows one varga at a time via a picker.
- **Comparison:** raw % within the category **and** enrichment vs a
  user-selectable baseline.

**Deferred (explicitly out of v1):** upagrahas / special lagnas and bhava
arudhas as bodies; sign-of-conjunction breakdown; aspect-pattern metrics;
formal significance testing (p-values); result caching; export.

## Architecture (Approach A — backend aggregator)

The heavy loop runs in Rust; the statistics live in the pure engine so they are
verifiable in isolation, matching the project's engine-first philosophy.

```
Compare tab
  │  analyze_category(category, baseline, settings)
  ▼
Tauri command (desktop/src-tauri)
  │  1. load birth data for the category + baseline charts (charts.json)
  │  2. cast each chart once via the existing engine → all 16 vargas
  │  3. reduce each cast chart to a slim ChartPlacements
  ▼
jyotish-core::compare  (pure, no I/O, no ephemeris)
  │  aggregate category vs baseline → frequency tables + enrichment
  ▼
AnalysisResponse DTO  →  Compare tab renders
```

### Core module — `jyotish-core::compare`

Consumes an ephemeris-free input so it can be unit-tested with synthetic
placements (no casting in tests):

```rust
struct BodyPlacement { sign: Rashi, nakshatra: Nakshatra }   // one per graha
struct VargaPlacements { lagna: Rashi, bodies: [BodyPlacement; 9] }
struct ChartPlacements { vargas: Vec<(VargaCode, VargaPlacements)> }

fn analyze(category: &[ChartPlacements], baseline: &[ChartPlacements]) -> Analysis
```

- **House** is derived inside the module: `(sign − lagna) mod 12 + 1`,
  whole-sign, matching the engine. So `BodyPlacement` stores only sign +
  nakshatra.
- For each `(varga, body)` it builds a distribution over buckets — 12 signs, 12
  houses, or 27 nakshatras — where each bucket value is the **number of charts**
  with the body there. A body's distribution sums to N (each chart places a body
  in exactly one bucket).
- **Conjunctions:** for each of the 36 unordered pairs of the 9 grahas
  (`C(9,2)`), count charts where the pair shares a sign in that varga.
- **Lagna** participates in sign and nakshatra metrics, but is excluded from the
  house metric (it is always the 1st) and from conjunctions (a graha conjunct
  the Lagna is already captured by that graha's 1st-house count).

The desktop crate builds `ChartPlacements` from each cast chart's existing
`VargaGrahaRow`s and calls `analyze`. The Tauri command is glue only.

## Statistics & enrichment

For every cell (a bucket for a body+metric, or a conjunction pair):

- **cat%** = catCount / N_category
- **base%** = baseCount / N_baseline
- **enrichment ratio** = cat% / base% ("2.7× more common here than baseline")
- **difference** = cat% − base% (stable secondary sort)

### Baseline (user-selectable)

- **All other charts** (default) — the category vs everyone not in it. Cleanest
  "what makes this group distinctive" signal (case-vs-control).
- **Whole library** — the category vs all saved charts, including itself.
- **Another category** — e.g. Sex Workers vs Nuns.

### Honesty about small samples

Thousands of cells (10 bodies × 12 signs × 16 vargas, etc.) mean some will look
enriched by chance at small N. Three cheap guards:

1. **Raw counts always visible** — every % shows the "12 of 50" behind it;
   N_category and N_baseline are shown at the top.
2. **Minimum support filter** — a cell is not ranked as enriched unless
   catCount ≥ a threshold (default **3 charts**, adjustable). Below it, the cell
   renders greyed as low-confidence.
3. **Smoothed ranking** — sorting uses enrichment computed with add-one
   (Laplace) smoothing so tiny counts do not dominate. Displayed numbers stay
   raw; only the sort is shrunk.

### Both ends & sort modes

Sorting by enrichment yields over-representation at the top and
under-representation at the bottom (placements the group avoids). Sort toggle:

- **Over-represented** (default)
- **Under-represented**
- **Most common (raw %)**

**Novelty edge case:** a placement present in the category but never in the
baseline (base% = 0) is flagged **"only in group"** rather than showing ∞.

### Settings & recompute

Analysis recasts using the current app ayanamsa / node / varga-methods
(identical to `cast_chart`), so results always match what the charts show.
Changing a setting, the category, or the baseline requires pressing **Analyze**
again — no silent stale results. No caching in v1; ~500 casts is well under a
second in Rust.

## Frontend — the Compare tab

A new top-level tab **Compare**, beside Chart | Tithi Pravesha. Self-contained
view with its own state (same pattern as `TithiPraveshaView`), not a workspace
card.

**Control bar:**

```
Compare: [Sex Workers ▾]   against  [All other charts ▾]   [Analyze]
         Sex Workers · 50 charts  vs  430 baseline          min charts: [3]
         ⚠ small sample — treat with caution        (shown only when N < 10)
```

**Selection levels:**

- **Varga picker** — `D1 · Rasi … D60` (same style as other tabs).
- **Metric tabs** — `Sign · House · Nakshatra · Conjunctions`.
- **Sort toggle** — `Over-represented ▸ Under-represented ▸ Most common`.

**Body cards (Sign / House / Nakshatra).** Responsive grid, one card per body
(Sun…Ketu, + Lagna for Sign & Nakshatra). Each card is a ranked bar list:

```
┌ Venus ─────────────────────────────────┐
│ Leo      ████████░░  24%  2.7×  12/50   │
│ Cancer   █████░░░░░  16%  1.5×   8/50   │
│ Gemini   ████░░░░░░  14%  1.1×   7/50   │
│ Pisces   ░░░░░░░░░░   4%  0.3×   2/50   │  ← greyed (below min-support)
│ … show all 12 ▾                          │
└──────────────────────────────────────────┘
```

Each row: **bucket label · cat% bar with base% drawn as a faint ghost overlay ·
enrichment badge (▲ accent if >1, ▼ muted if <1) · raw count**. Top 5 buckets
shown; "show all" expands to the full 12 (signs/houses) or 27 (nakshatras).
Low-confidence cells greyed; "only in group" flag where base% = 0.

**Conjunctions tab** — a single ranked list of graha-pairs (no per-body split):
`Venus + Rahu  ███░ 18%  2.1×  9/50`, same row anatomy.

**States:** no category selected → prompt; category with very few charts →
caution banner but still renders; "Analyzing…" while casts run. Styling reuses
the existing `PANEL`, accent, and Tailwind tokens.

## DTO shape (`AnalysisResponse`)

Computed for all vargas in one response; the frontend displays the selected
varga. Per-body buckets are returned pre-sorted with all fields the UI needs:

```
AnalysisResponse {
  category: string, nCategory: number,
  baselineLabel: string, nBaseline: number,
  vargas: [{
    code, name,
    sign:      { body -> [Cell] },   // Cell per bucket
    house:     { body -> [Cell] },
    nakshatra: { body -> [Cell] },
    conjunctions: [ConjCell],
  }]
}
Cell     = { bucket, catCount, catPct, baseCount, basePct, ratio, lowConfidence, onlyInGroup }
ConjCell = { pair: [bodyA, bodyB], catCount, catPct, baseCount, basePct, ratio, lowConfidence, onlyInGroup }
```

Payload is a few thousand small numeric rows — a few hundred KB at most, sent
once per Analyze.

## Files

- `crates/jyotish-core/src/compare.rs` (+ `lib.rs` export) — pure aggregator
- `desktop/src-tauri/src/lib.rs` — `analyze_category` command, DTO structs,
  `ChartPlacements` builder from a cast chart
- `desktop/src/lib/types.ts` — `AnalysisResponse` and related types
- `desktop/src/compare/CompareView.tsx` (+ small subcomponents) — the tab
- `desktop/src/App.tsx` — register the tab

## Testing

- **Core unit tests** (`compare.rs`): hand-built `ChartPlacements` → assert exact
  frequency tables, enrichment ratios, whole-sign house derivation, conjunction
  pair counting, min-support flagging, smoothed sort order, and the base%=0
  "only in group" flag. Deterministic, no I/O.
- **Desktop reducer test**: a cast `Chart` reduces to the correct
  `ChartPlacements` (glue between engine output and aggregator).
- **Frontend** (Vitest, matching `desktop/src/lib/*.test.ts`): presentation
  helpers — bar widths, badge direction, sort toggle.

## Future extensions (post-v1)

Upagrahas/arudhas as bodies; sign-of-conjunction breakdown; aspect metrics;
significance scoring; result caching; export/copy of findings.
