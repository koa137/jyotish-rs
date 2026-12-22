<p align="center">
  <img src="assets/logo/logo.svg" alt="jyotish-rs logo" width="128" height="128">
</p>

<h1 align="center">jyotish-rs</h1>

<p align="center">
  <b>Vedic astrology, matched to Jagannatha Hora. Native, fast and open source.</b><br>
  <sub>Working alpha · macOS and Windows</sub>
</p>

<p align="center">
  <a href="https://github.com/koa137/jyotish-rs-releases/releases/latest"><b>Download for macOS</b></a> ·
  <a href="https://github.com/koa137/jyotish-rs-releases/releases/latest"><b>Download for Windows</b></a> ·
  <a href="https://jyotish-rs.org/">Website</a>
</p>

<p align="center">
  <img src="assets/screenshots/workspace.jpg" alt="The jyotish-rs chart workspace: D1, D9 and D10 charts with birth details and the rectification card" width="900">
</p>

## Why jyotish-rs

Jagannatha Hora, Parashara's Light and the other established jyotish programs are capable but
aging and closed-source. jyotish-rs is a modern alternative built on a tested engine:

- **Matched to JHora, option for option.** Results are checked against JHora reference charts,
  PyJHora and the worked examples in P.V.R. Narasimha Rao's *Vedic Astrology: An Integrated
  Approach*. Where JHora and PyJHora disagree, it follows JHora.
- **Every divisional chart JHora offers,** D1 to D150, with each calculation variant, plus mixed
  charts such as the D10 of the D9.
- **More than 40 dashas.** These include nakshatra, rasi, graha and tithi dashas with unlimited
  drill-down, and the conditional-dasha assessment from Rao's worked examples.
- **Jaimini, done properly:** chara karakas, sign and planet strengths, arudhas (including
  Rao's varga method), and Narayana, Chara and other rasi dashas.
- **Strengths and analysis:** shadbala, ashtakavarga, about 160 of JHora's yogas plus B.V.
  Raman's 300 combinations (in any divisional chart), and eight chakras.
- **Annual charts and timing:** Tithi Pravesha, Tajaka, transits, progressions and an
  ephemeris search.
- **A workspace you arrange.** Draggable chart, dasha and table cards, a rectification card
  that re-casts everything as you nudge the birth time, and research across your saved charts.
- **Native and open:** a Rust engine in a small desktop app, with offline city search, in-app
  updates and an AGPL license.

## Features at a glance

| Area | Highlights |
| --- | --- |
| Zodiac | 24 ayanamsas or tropical; JHora's planet options; panchanga, upagrahas, special lagnas, sahamas |
| Divisional charts | D1–D150 with every variant; mixed charts; bhava chalit with JHora's house systems |
| Dashas | Vimshottari and 10 other nakshatra dashas; 20 rasi dashas; graha and tithi dashas; conditional assessment |
| Jaimini and strengths | Chara karakas, arudhas, drishti, shadbala, bhava bala, vimsopaka, ashtakavarga |
| Yogas and chakras | About 160 yogas in JHora's groups and Raman's 300, in any varga; Sarvatobhadra, Kota, Kalachakra and five more |
| Annual and transits | Tithi Pravesha, Tajaka annual and monthly charts, gochara, progressions |
| Research | Compare categories of saved charts by placement, against a baseline |

The full list is in **[docs/FEATURES.md](docs/FEATURES.md)**.

The same calculations are available as a JSON web API you can run yourself; see
**[docs/API.md](docs/API.md)**.

## Build from source

You need a recent stable Rust toolchain (1.90+) and [Bun](https://bun.sh).

```sh
cargo test                 # the engine crates: unit, doc and integration tests
cd desktop && bun install
bun run tauri dev          # the app, with live reload
bun run test               # frontend tests (vitest)
```

`cargo test --workspace` also runs the desktop backend's command tests. Releases are cut from
tags; see [docs/RELEASING.md](docs/RELEASING.md).

## Architecture

The project is a Cargo workspace. Computation is separated from presentation so
the astrology can be verified in isolation against reference charts.

```
jyotish-rs/
├── crates/
│   ├── jyotish-core/       # Domain + calculation engine (no UI, no I/O): zodiac, nakshatras,
│   │                       #   vargas, dashas (nakshatra, rasi, graha), Jaimini, strengths,
│   │                       #   ashtakavarga, yogas, chakras, bhavas, Tajaka, panchanga
│   ├── jyotish-ephemeris/  # Swiss Ephemeris wrapper: positions, lagna, house cusps, outer
│   │                       #   planets, refraction, sunrise/sunset, ayanamsas, solar-motion dashas
│   ├── jyotish-chart/      # Birth data (local time + time zone → UT) → chart; upagrahas,
│   │                       #   special lagnas, sahamas, Tajaka charts
│   └── jyotish-geo/        # Offline city search → coordinates + IANA time zone
├── desktop/                # Tauri v2 + Solid.js + Tailwind desktop app (macOS, Windows)
│   └── src-tauri/          # Tauri backend: commands exposing the engine, menus, preferences
└── ephe/                   # Swiss Ephemeris data files bundled with the app
```

- **`jyotish-core`** is pure Rust with no I/O and is the source of truth for
  every rule.
- **`jyotish-ephemeris`** uses the [Swiss Ephemeris](https://www.astro.com/swisseph/)
  through the `sweph` crate, with raw `sweph-sys` FFI for what the safe
  wrapper doesn't expose (sidereal modes, house systems, horizontal
  coordinates). A built-in Moshier ephemeris is used until the `.se1` data
  files are available; the desktop app bundles them.
- **`jyotish-chart`** handles historical time zones and DST via `chrono-tz`.
- **`jyotish-geo`** searches an embedded, gzip-compressed GeoNames extract.

## Contributing

Issues and pull requests are welcome. A change to a calculation should cite its source (JHora's
behaviour, PyJHora, BPHS or a published worked example) and come with a test. Correctness is
checked against JHora reference charts in `crates/jyotish-chart/tests/jhora_reference.rs`,
PyJHora's tables and VAIA's worked examples, and `cargo test` must pass.

## Data attribution

Planetary positions come from the [Swiss Ephemeris](https://www.astro.com/swisseph/)
© Astrodienst AG, used under the AGPL.

City search uses data from [GeoNames](https://www.geonames.org/)
(`cities500`, ~235k populated places), licensed under
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The embedded dataset
(`crates/jyotish-geo/data/cities.tsv.gz`) is a reduced, reformatted extract
(city, region, country, coordinates, IANA time zone, population) of that
source, stored gzip-compressed and decompressed once at startup.

## License

This project is licensed under **AGPL-3.0-only**. That choice is deliberate:
the Swiss Ephemeris is offered under a dual license — **AGPL** for open-source
use, or a **paid commercial license**. Linking it under the free option
requires the combined work to be AGPL. If a commercial Swiss Ephemeris license
is obtained later, this project's license can be revisited.

See [LICENSE](./LICENSE).
