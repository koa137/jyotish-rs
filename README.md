# jyotish-rs

A modern, native Vedic astrology (jyotish) application written in Rust.

Existing jyotish software (Jagannatha Hora, Parashara's Light, and others) is
capable but aging and closed-source. **jyotish-rs** aims to provide an
accurate, fast, open, and cross-platform alternative — starting with a native
macOS desktop app — built on a rigorously tested calculation engine.

## Status

🚧 **Early scaffolding.** The core domain model (grahas, rashis, nakshatras,
ayanamsa) is in place and unit-tested. Ephemeris integration and the desktop
UI are the next milestones.

## Architecture

The project is a Cargo workspace. Computation is deliberately separated from
presentation so the astrology can be verified in isolation against known
reference charts.

```
jyotish-rs/
├── crates/
│   ├── jyotish-core/       # Domain + calculation engine (no UI, no I/O) — source of truth
│   ├── jyotish-ephemeris/  # Swiss Ephemeris wrapper — sidereal positions (UT in)
│   ├── jyotish-chart/      # Birth data (local time + tz → UT) and chart assembly
│   └── jyotish-geo/        # Offline city search → coordinates + IANA time zone
└── desktop/                # Tauri v2 + Solid.js desktop app (macOS)
    └── src-tauri/          # Tauri backend crate (exposes cast_chart to the UI)
```

## Running the desktop app

```sh
cd desktop
bun install
bun run tauri dev     # launches the native window with live reload
```

The UI takes birth data (date, time, IANA time zone, place) and renders a North
or South Indian chart via the [`vedic-astrology-chart-solid`](https://github.com/koa137/vedic-astrology-chart-solid)
component, plus a details table of grahas, rashis, nakshatras, and padas.

- **Engine (`jyotish-core`)** — pure Rust: sidereal zodiac math, ayanamsa
  handling, nakshatras/padas, and (planned) planetary positions, divisional
  charts (vargas), dashas, and ashtakavarga.
- **Ephemeris** — planetary positions will come from the
  [Swiss Ephemeris](https://www.astro.com/swisseph/) via FFI.
- **Desktop app** — [Tauri](https://tauri.app/) (Rust backend + web UI) for a
  small, native macOS binary.

## Roadmap

- [x] Workspace + core domain primitives (grahas, rashis, nakshatras, ayanamsa)
- [x] Swiss Ephemeris binding + sidereal pipeline (via `sweph`, Moshier fallback)
- [x] Graha positions (D1 / Rashi): rashi, nakshatra/pada, speed, retrograde
- [x] Ascendant (lagna) via sidereal whole-sign houses
- [x] Local-time + timezone → UT birth-data handling (IANA + fixed offset, DST)
- [x] Chart assembly from birth data (`jyotish-chart`: grahas + lagna)
- [ ] Full house cusps + chart angles surfaced through the engine
- [x] Tauri v2 + Solid.js desktop shell: birth-data form → chart + details table
- [x] Offline city search: place name → coordinates + IANA time zone
- [x] Divisional charts — full Shodasavarga (D1–D60), verified against VAIA
- [x] Vimshottari dasha with unlimited drill-down (Maha → Antar → … → Deha),
      actual-solar-motion method matching Jagannatha Hora
- [ ] Vimshottari dasha
- [ ] Tauri desktop shell + chart rendering
- [ ] Verification suite against published reference charts

## Building

Requires a recent stable Rust toolchain.

```sh
cargo test        # run the engine's unit and doc tests
cargo build       # build the workspace
```

## Data attribution

City search uses data from [GeoNames](https://www.geonames.org/)
(`cities500`, ~235k populated places), licensed under
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The embedded dataset
(`crates/jyotish-geo/data/cities.tsv.gz`) is a reduced, reformatted extract
(city, region, country, coordinates, IANA time zone, population) of that source,
stored gzip-compressed and decompressed once at startup.

## Licensing note ⚠️

This project is licensed under **AGPL-3.0-only**. That choice is deliberate:
the Swiss Ephemeris is offered under a dual license — **AGPL** for open-source
use, or a **paid commercial license**. Linking it under the free option
requires the combined work to be AGPL. If a commercial Swiss Ephemeris license
is obtained later, this project's license can be revisited.

See [LICENSE](./LICENSE).
