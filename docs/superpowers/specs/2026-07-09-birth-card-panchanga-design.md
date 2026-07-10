# Birth card: expanded birth details (Panchanga + Janma essentials)

**Date:** 2026-07-09
**Status:** Approved, ready for planning

## Problem

The birth card (`desktop/src/cards/BirthCard.tsx`) currently shows only two
lines: a summary button (name · place · date · time · timezone) and a sidereal
line (`Sidereal · Lahiri 23.xxxx° · Swiss Ephemeris`). It omits the coordinates
and all of the classic jyotish birth attributes a reader expects at a glance.

## Goal

Show a richer, traditional set of birth details in the card, computed in the
Rust engine (the project's source of truth), so the data is correct and
unit-testable rather than derived ad hoc in the UI.

## What the card shows

A dense two-column key/value grid. The existing edit-summary button stays on
top; the sidereal/ephemeris line stays at the bottom.

- **Panchanga** — Tithi · Vara (weekday + ruling lord) · Nakshatra (+ pada) ·
  Yoga · Karana
- **Janma** — Janma Rashi (Moon sign) · Lagna (sign + degree)
- **Place** — Latitude · Longitude
- **Time** — Sunrise · Sunset · Julian Day (UT)

The Panchanga *Nakshatra* is the Moon's nakshatra (= Janma Nakshatra), shown
once under Panchanga, not duplicated under Janma.

**Explicitly out of scope (YAGNI):** Local Sidereal Time. Rarely consulted;
would add a separate ephemeris path for little value.

## Architecture

The work splits across the existing crates, following the project's
compute/presentation separation.

### `jyotish-core::panchanga` (new module, pure — no I/O)

Types and pure functions computing the tithi-based limbs from the sidereal Sun
and Moon longitudes:

- `Tithi` — 30 tithis (Shukla/Krishna paksha + name; Amavasya/Purnima).
  Derived from the Moon−Sun elongation (ayanamsa-independent).
- `Yoga` — the 27 Nitya yogas, from `(sun_lon + moon_lon)` in sidereal
  (nirayana) longitude / 13°20′. Correct for jyotish because our longitudes are
  already sidereal.
- `Karana` — the 11 karanas over 60 half-tithis, from the elongation.
- `Vara` — enum of the 7 weekday lords (Sun→Surya … Saturn→Shani), with a
  constructor from a `chrono::Weekday` and a `lord()` accessor.

This module absorbs the `tithi_name` logic currently duplicated inside the
Tauri layer (`desktop/src-tauri/src/lib.rs`), so there is one source of truth;
the Tauri Tithi Pravesha path is updated to call into it.

Each type has a `Display` producing its conventional English/Sanskrit name.

### `jyotish-ephemeris` (new function)

- `sun_rise_set(jd_ut, latitude, longitude, settings) -> RiseSet` where
  `RiseSet { sunrise: Option<f64>, sunset: Option<f64> }` (Julian Days, UT).
  Implemented via raw `sweph_sys::swe_rise_trans` (the same raw-FFI pattern
  already used for `swe_set_sid_mode`), with `SE_CALC_RISE` / `SE_CALC_SET`.
  Works under both the Swiss and Moshier sources. `Option` covers polar
  day/night where no rise/set occurs in the search window.

### `jyotish-chart::panchanga` (new — assembly)

Assembles the full Panchanga for a cast chart. This crate already depends on
`jyotish-core`, `jyotish-ephemeris`, and `chrono-tz`, so it owns the pieces:

- Tithi / Yoga / Karana from the chart's Sun and Moon (`core::panchanga`).
- Sunrise / sunset from `ephemeris::sun_rise_set`.
- **Vara** computed from the *governing sunrise*: the last sunrise at or before
  the birth instant. That sunrise's local calendar date (in the birth
  timezone) gives the weekday, so a birth before sunrise correctly belongs to
  the previous weekday. Falls back to the civil local weekday when no sunrise
  exists (polar case).

Exposed as e.g. `Panchanga::for_chart(&chart, latitude, longitude, zone)`
returning a `Panchanga` struct (tithi, vara, nakshatra position, yoga, karana,
sunrise/sunset as `Option<f64>` UT JDs). Independently unit-testable.

### Tauri (`desktop/src-tauri/src/lib.rs`)

Extend `ChartResponse` with a `panchanga` field — a serialized DTO carrying:
tithi name, vara (weekday name + lord), nakshatra name + pada, yoga name,
karana name, and sunrise/sunset formatted as local `HH:MM` strings (using the
birth timezone, `None` → absent/`"—"`). Built inside `build_chart_response`,
so both the natal chart and Tithi Pravesha annual charts get it with no new
command. Coordinates and `jdUt` already flow through the response.

### Frontend

- Add the `Panchanga` type to `desktop/src/lib/types.ts` and the field to
  `ChartResponse`.
- Rewrite `BirthCard.tsx` as the dense two-column grid: edit-summary button on
  top, then Panchanga / Janma / Place / Time sections, sidereal line at the
  bottom. Pull Janma Rashi and Lagna from `vargas[0]` (D1), coordinates from
  `castBirth()`, Julian Day from `chart().jdUt`.
- Bump `DEFAULT_SIZE.birth` in `desktop/src/workspace/layout.ts` so the default
  card fits the new content without manual resizing. The card stays
  draggable/resizable and scrolls if the user shrinks it. `MIN_SIZE.birth` may
  be raised modestly. Persisted layouts keep their saved sizes; the default
  dashboard (which spreads `DEFAULT_SIZE.birth`) picks up the new size.

## Testing

- **core** — Tithi/Yoga/Karana at known Sun/Moon longitudes (boundary cases:
  new-moon → Amavasya/Pratipada, and a mid-cycle value); Vara mapping from
  weekday.
- **ephemeris** — `sun_rise_set` sanity for a known date/place: sunrise before
  sunset and both at plausible local hours; ideally within a minute or two of a
  published almanac value for the Delhi-1990 anchor.
- **chart** — full Panchanga incl. Vara for the existing Delhi-1990 anchor
  (birth 14:30 IST, after sunrise → Thursday / Guru), asserting the governing
  sunrise logic.
- **tauri** — `cast_chart` response includes a populated `panchanga`.

## Edge cases

- **Polar latitudes** — no sunrise/sunset in the window: fields show `—`, and
  Vara falls back to the civil local weekday.
- **Ephemeris source** — `swe_rise_trans` works with both Swiss and Moshier, so
  sunrise does not depend on the `.se1` data files being present.
- **Yoga longitude convention** — uses sidereal (nirayana) Sun+Moon, matching
  jyotish practice; consistent with the rest of the engine.
