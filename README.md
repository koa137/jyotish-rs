# jyotish-rs

A modern, native Vedic astrology (jyotish) application written in Rust.

Existing jyotish software (Jagannatha Hora, Parashara's Light, and others) is
capable but aging and closed-source. **jyotish-rs** aims to provide an
accurate, fast, open, and cross-platform alternative — starting with a native
macOS desktop app — built on a rigorously tested calculation engine.

## Status

🚧 **Working alpha.** The calculation engine (grahas, lagna, sidereal math,
full Shodasavarga D1–D60, and eleven nakshatra dashas) is in place and
extensively tested, including a verification suite against the VAIA handbook.
A native macOS desktop app renders charts, positions, dashas, Tithi Pravesha
annual charts, and a customizable workspace dashboard. Full house cusps /
bhava angles surfaced through the engine and a broader reference-chart
verification suite are the next milestones.

## Architecture

The project is a Cargo workspace. Computation is deliberately separated from
presentation so the astrology can be verified in isolation against known
reference charts.

```
jyotish-rs/
├── crates/
│   ├── jyotish-core/       # Domain + calculation engine (no UI, no I/O) — source of truth
│   │                       #   grahas, rashis, nakshatras, ayanamsa, vargas, dashas
│   ├── jyotish-ephemeris/  # Swiss Ephemeris wrapper — sidereal positions (UT in)
│   ├── jyotish-chart/      # Birth data (local time + tz → UT) and chart assembly
│   └── jyotish-geo/        # Offline city search → coordinates + IANA time zone
└── desktop/                # Tauri v2 + Solid.js + Tailwind desktop app (macOS)
    └── src-tauri/          # Tauri backend crate (exposes the engine to the UI)
```

The engine crates build and test without the heavy Tauri crate: `cargo test`
and `cargo build` target the four `crates/` members (see `default-members` in
`Cargo.toml`), while the desktop app builds via `tauri dev`.

## Running the desktop app

```sh
cd desktop
bun install
bun run tauri dev     # launches the native window with live reload
```

The UI takes birth data (date, time, IANA time zone, place) and renders North
or South Indian charts via the [`vedic-astrology-chart-solid`](https://github.com/koa137/vedic-astrology-chart-solid)
component, plus details tables of grahas, rashis, nakshatras, and padas. Charts
live on a customizable workspace canvas of draggable, resizable cards (chart /
positions / dasha / birth), with multiple named workspaces. Ayanamsa, node
model, chart style, and per-varga calculation methods are chosen from the
native menu bar and persisted between sessions, along with saved charts.

- **Engine (`jyotish-core`)** — pure Rust: sidereal zodiac math, ayanamsa
  handling, nakshatras/padas, the full Shodasavarga (D1–D60) with JHora-style
  per-varga method variants, and eleven nakshatra dashas (Vimshottari plus
  conditional schemes) with unlimited drill-down.
- **Ephemeris (`jyotish-ephemeris`)** — sidereal planetary positions and the
  lagna from the [Swiss Ephemeris](https://www.astro.com/swisseph/) via the
  `sweph` crate, with a transparent built-in Moshier fallback when no `.se1`
  data files are present.
- **Desktop app** — [Tauri](https://tauri.app/) v2 (Rust backend + Solid.js /
  Tailwind web UI) for a small, native macOS binary. Also computes Tithi
  Pravesha annual charts, sub-divisional ("mixed", e.g. D10-of-D9) charts, and
  divisional-lagna transit windows.

## Roadmap

- [x] Workspace + core domain primitives (grahas, rashis, nakshatras, ayanamsa)
- [x] Swiss Ephemeris binding + sidereal pipeline (via `sweph`, Moshier fallback)
- [x] Graha positions (D1 / Rashi): rashi, nakshatra/pada, speed, retrograde
- [x] Ascendant (lagna) via sidereal whole-sign houses
- [x] Local-time + timezone → UT birth-data handling (IANA + fixed offset, DST)
- [x] Chart assembly from birth data (`jyotish-chart`: grahas + lagna)
- [x] Tauri v2 + Solid.js desktop shell: birth-data form → chart + details table
- [x] Offline city search: place name → coordinates + IANA time zone
- [x] Divisional charts — full Shodasavarga (D1–D60), verified against VAIA,
      with JHora-style per-varga method variants and sub-divisional charts
- [x] Nakshatra dashas — Vimshottari plus ten conditional schemes, with
      unlimited drill-down (Maha → Antar → …) and the actual-solar-motion
      method matching Jagannatha Hora
- [x] Tithi Pravesha annual charts and divisional-lagna transit windows
- [x] Customizable workspace dashboard (draggable/resizable cards) with
      persisted settings and saved charts
- [ ] Full house cusps + chart angles surfaced through the engine
- [ ] Ashtakavarga
- [ ] Broader verification suite against published reference charts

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
