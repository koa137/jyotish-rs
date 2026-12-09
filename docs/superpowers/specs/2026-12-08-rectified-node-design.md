# Custom rectified node: design

Approved 2026-12-08. A small change.

## Why

The mean and true lunar nodes disagree by up to about 1.8°, enough to put Rahu and Ketu in
different signs (the user's own Ketu: Sagittarius 28°54′ mean, Capricorn 0°40′ true). The
user wants to rectify the node: slide it between the two and watch every divisional chart
move at once, to find the position that fits.

## Goals and non-goals

- Goal: a third node option, **Custom (rectified)**, placing Rahu/Ketu anywhere between
  Mean (0) and True (1), with a slider that recasts live.
- Goal: everything that reads the nodes follows the blend: every varga and varga method,
  nakshatras, karakas, node-based dashas, Tithi Pravesha / Tajaka / Progressions, Compare,
  the ephemeris search.
- Non-goal: a per-chart node. The setting is app-wide, like Mean/True today.
- Non-goal: positions outside the Mean–True span.
- Anti-goal: charts and cards disagreeing about where the nodes are.

## Approaches

- **A. Blend in the engine (chosen).** `calc_graha` computes both nodes and interpolates.
  Every slider position is an ordinary cast, so everything stays consistent.
- B. Shift Rahu/Ketu in the frontend only: instant, but needs every varga method rewritten
  in TypeScript, and cards (karakas, dashas, arudhas) would disagree with the charts.
- C. Frontend preview while dragging, recast on release: smoother drag, but still needs
  B's duplicate varga code.

## Design

- **Engine** (`crates/jyotish-ephemeris`): `NodeModel` gains a custom variant carrying the
  blend. Rahu = mean + blend × (signed shortest arc mean → true), normalised to 0–360°;
  speed = mean speed + blend × (true − mean). Ketu stays exactly opposite, sharing the
  speed.
- **Backend** (`desktop/src-tauri`): `node_from_name` accepts `"Custom"` plus the blend
  value; settings save `nodeBlend`. Presets keep setting `"Mean"` / `"True"` and leave the
  saved blend untouched.
- **Menu:** Node → Mean / True / **Custom (rectified)**.
- **Node card** (card palette, any workspace tab): a slider Mean ↔ True with the
  percentage, the current Rahu/Ketu, and both end positions. Dragging recasts live like
  the birth-time nudges. Moving the slider while on Mean or True switches to Custom.

## Calls made (the builder's)

- The blend is held in steps of 0.1% (an integer per-mille), about 6″ a step, so
  `NodeModel` can stay `Copy + Eq`.
- The card shows both end positions so the whole span is visible.

## Tests

- Blend 0 equals Mean and blend 1 equals True, exactly.
- Ketu stays opposite Rahu at every blend.
- The blend takes the short way across 0° Aries (e.g. mean 359.5°, true 0.8°).
