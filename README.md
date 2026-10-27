# jyotish-rs

A modern, native Vedic astrology (jyotish) application written in Rust.

Existing jyotish software (Jagannatha Hora, Parashara's Light, and others) is
capable but aging and closed-source. **jyotish-rs** aims to provide an
accurate, fast, open, and cross-platform alternative — starting with a native
macOS desktop app — built on a rigorously tested calculation engine.

## Status

🚧 **Working alpha.** The calculation engine is broad and extensively tested,
including verification suites against the VAIA handbook and Jagannatha Hora /
PyJHora reference tables. It covers:

- Grahas, rashis (with lords), nakshatras and padas, and seventeen ayanamsas —
  plus the **tropical** zodiac, optionally with nakshatras kept sidereal
  (anchored to Spica, True Chitra Paksha) so they don't follow the tropical signs.
- The full Shodasavarga (D1–D60) with JHora-style per-varga method variants and
  sub-divisional ("mixed", e.g. D10-of-D9) charts.
- Eleven nakshatra dashas (Vimshottari plus conditional schemes) with unlimited
  drill-down.
- Degree-based Parasari **graha drishti** (aspect strength), planetary
  **dignity** (exaltation, moolatrikona, own/friend/enemy, debilitation,
  combustion), and compound **friendship**.
- **Bhava arudhas** A1–A12 by both the sign-level (Jaimini) and degree-precise
  (PVR reflection) methods.
- **Jaimini chara karakas** (7- and 8-karaka schemes) and **rasi dashas**
  (Narayana and Chara), on Jaimini planetary- and sign-strength primitives.
- The **panchanga** (tithi, vara, nakshatra, yoga, karana) and 17 **upagrahas /
  special lagnas** (Gulika, Maandi, and the solar upagrahas and special lagnas).
- **Tithi Pravesha** annual charts and divisional-lagna transit windows.
- **Ashtakavarga** — Bhinnashtakavarga for the seven grahas and the lagna, and
  the Sarvashtakavarga, in every varga (verified against PyJHora).
- **Gochara** (transits) — planet positions at any moment, related to the natal
  chart: house from the Moon and lagna, the classical favorable/vedha verdict,
  and the natal ashtakavarga support of each transited sign.

A native macOS desktop app renders charts, positions (with chara karakas),
nakshatra and Jaimini rasi dashas, aspects, varga presiding deities,
ashtakavarga tables and reductions, a gochara (transit) view, an ephemeris
search, a category-vs-baseline comparative-analysis view, and a customizable
workspace dashboard. A natal house-cusps card offers several house systems;
its selection also controls D1 chart and comparative house placement. A broader
reference-chart verification suite remains a next milestone.

## Architecture

The project is a Cargo workspace. Computation is deliberately separated from
presentation so the astrology can be verified in isolation against known
reference charts.

```
jyotish-rs/
├── crates/
│   ├── jyotish-core/       # Domain + calculation engine (no UI, no I/O) — source of truth
│   │                       #   grahas · rashis (+lords) · nakshatras/padas · ayanamsas
│   │                       #   vargas D1–D60 · 11 dashas · panchanga · graha drishti
│   │                       #   dignity · friendship · bhava arudhas · Jaimini strength
│   ├── jyotish-ephemeris/  # Swiss Ephemeris (sweph) wrapper — sidereal positions, lagna,
│   │                       #   nodes, sunrise/sunset, ayanamsa value (UT in); Moshier fallback
│   ├── jyotish-chart/      # Birth data (local time + tz → UT) → chart assembly,
│   │                       #   panchanga, bhava arudhas, upagrahas & special lagnas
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

The UI takes birth data (name, date, time, IANA time zone, and place via an
offline city autocomplete with DMS coordinate entry) and renders North or South
Indian charts via the [`vedic-astrology-chart-solid`](https://github.com/koa137/vedic-astrology-chart-solid)
component.

Charts live on a customizable **workspace canvas** of draggable, resizable
cards, with multiple named workspaces and a palette for adding cards. Card
types:

- **Chart** — a divisional-chart wheel with a varga picker, Rasi/Bhava-Chalit
  toggle, bhava-arudha (A1–A12) markers, per-card lagna rotation, sub-divisional
  ("mixed") overlay, and lagna-transit info.
- **Positions** — Lagna and each graha's rashi, degree (DMS), nakshatra, pada,
  retrograde state, and Jaimini chara karaka (AK/AmK/…) for a chosen varga.
- **Dasha** — a Nakshatra ↔ Rasi toggle: nakshatra dashas (system selector with
  JHora-style options — starting point, divisional chart, seed nakshatra,
  antizodiacal) or Jaimini **rasi dashas** (Narayana / Chara), each with an
  unlimited drill-down tree.
- **Aspects** — a graha-drishti strength table with dignity symbols
  (exalted / debilitated / moolatrikona / own / combust) and friendship
  coloring.
- **Deities** — BPHS presiding deities of a chosen divisional chart, per body.
- **Birth** — the panchanga, janma essentials, coordinates, sunrise / sunset /
  Julian Day, and the ayanamsa line.
- **House cusps and angles** — natal D1 cusps, ascendant, midheaven, vertex and
  ARMC for a selected Swiss Ephemeris house system. The selection also changes
  D1 chart placement and can be used in D1 comparisons after pressing Analyze.
  Planets are assigned by ecliptic-longitude intervals between cusps; this is
  not a three-dimensional mundane house position. Polar systems that fail or
  return non-zodiacal cusp order are reported as unavailable.
- **Transit table / transit chart** — the shared transit moment and location,
  gochara verdicts, ashtakavarga support, and a transit chart.
- **Ashtakavarga** — raw BAV/SAV, trikona and ekadhipatya reductions, and
  rasi, graha and shodhya pindas. Both published Virgo rasi weights are offered.

Saved charts can be organized into categories, searched, renamed, and moved.
Chart style, ayanamsa, node model, per-varga calculation methods, the arudha
method (sign vs degree/PVR), the chara-karaka scheme (7/8), and chart text size
are chosen from the native menu bar and persisted between sessions (as
`settings.json`, `charts.json`, and `categories.json` in the app config
directory), along with the workspace layout.

The **Tithi Pravesha** tab casts the annual chart (the moment the natal tithi
recurs), with divisional panels, sub-divisional (mixed) charts, a positions
table, and the Vimshottari dasha computed from the annual moment.

The **Compare** tab scans every saved chart in a category and surfaces the sign,
element, house, nakshatra, sign-shift, and conjunction placements that are over- and
under-represented versus a chosen baseline (all other charts, the whole library,
or another category), per divisional chart — with a whole-sign / bhava-chalit
toggle for the house metric. **Element** regroups the same placements into the
four tattvas (fire / earth / air / water). **Shift** counts how far each body moved from its
rasi (D1) sign into the divisional chart, reckoned classically from the D1 sign,
so the 1st is the same sign (vargottama) and the 7th is the opposite one —
hovering a vargottama row breaks it down by the signs it happened in.

Geographic cusps apply only to D1, not synthetic divisional charts. Divisional
charts keep the whole-sign and equal-chalit choices. The **Ephemeris** tab searches
UTC date ranges up to 100 years for planets in a sign, nakshatra, nakshatra
pada (1–4), or degree range in any supported divisional chart (D1 through D60),
using the selected zodiac, node and varga method. Up to six placements (any
planet, any varga) form one search and are matched together (AND — e.g. Moon
in D9 Taurus while Jupiter in D1 Meena) or joined (OR). Degree ranges apply
within a chosen sign or any sign,
include their starting degree, exclude their ending degree, and must be at least
0.01° wide. Search results are clipped to the requested dates and can be
exported as a CSV file that opens in the platform file manager.

Positions include 36 Tajika sahamas using the PyJHora/JHora-style convention
and classical sign lords. Their rules can vary across traditions. At polar
locations, when a required sunrise or sunset cannot be determined, affected
time-based points and sahamas are omitted instead of assigned a fabricated
event; the birth card warns that the civil weekday is used if sunrise is absent.

### Engine notes

- **Engine (`jyotish-core`)** — pure Rust with no I/O: sidereal zodiac math,
  seventeen ayanamsas (Lahiri, True Chitra, Pushya-Paksha/True Pushya, True
  Revati, True Mula, Raman, KP and KP-Senthil, Fagan–Bradley, Usha–Shashi,
  Yukteshwar, Surya Siddhanta and Aryabhata with mean-Sun variants, SS Citra
  and SS Revati), nakshatras/padas, the full Shodasavarga
  (D1–D60) with JHora-style per-varga method variants, eleven nakshatra dashas
  (with the actual-solar-motion method matching Jagannatha Hora), degree-based
  Parasari graha drishti, dignity, compound friendship, bhava arudhas, the
  panchanga, Jaimini chara karakas and rasi dashas (Narayana and Chara) with
  planetary- and sign-strength, and category-vs-baseline comparative analysis.
- **Ephemeris (`jyotish-ephemeris`)** — sidereal planetary positions, the lagna
  (whole-sign houses), Rahu/Ketu (mean node by default, matching JHora; true
  node optional), sunrise/sunset, and ayanamsa values from the
  [Swiss Ephemeris](https://www.astro.com/swisseph/) via the `sweph` crate (with
  raw `sweph-sys` FFI for the sidereal-mode selection). A transparent built-in
  Moshier fallback is used until Swiss Ephemeris `.se1` data files are provided;
  the desktop app bundles the full data set.
- **Chart (`jyotish-chart`)** — turns birth data (local civil time + IANA/fixed
  time zone, with historical DST handled via `chrono_tz`) into a cast chart, and
  assembles the panchanga, bhava arudhas, and upagrahas / special lagnas.
- **Geo (`jyotish-geo`)** — fully offline city search over an embedded,
  gzip-compressed GeoNames extract (see Data attribution).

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
- [x] Panchanga (tithi, vara, nakshatra, yoga, karana)
- [x] Graha drishti (degree-based Parasari aspect strength), with dignity and
      compound friendship
- [x] Bhava arudhas — A1–A12, sign-level and degree-precise (PVR) methods
- [x] Upagrahas & special lagnas (Gulika, Maandi, and others)
- [x] Varga presiding deities (BPHS)
- [x] Tithi Pravesha annual charts and divisional-lagna transit windows
- [x] Customizable workspace dashboard (draggable/resizable cards) with
      persisted settings and saved charts (categories + search)
- [x] Comparative analysis — category-vs-baseline enrichment of sign / element /
      house / nakshatra / sign-shift / conjunction placements across all vargas
- [x] Jaimini chara karakas (7 & 8 schemes) and rasi dashas (Narayana, Chara),
      built on a Jaimini sign-strength primitive
- [x] Ashtakavarga — BAV (7 grahas + lagna) and SAV per varga, on a dashboard
      card (verified against PyJHora)
- [x] Gochara (transits) — classical favorable/vedha from the Moon, house from
      the lagna, and ashtakavarga transit support, on a dashboard card
- [x] Natal house cusps and chart angles in a separate selectable-system card
- [x] Ashtakavarga reductions — trikona/ekadhipatya shodhana, shodhya pindas
- [x] Apply selectable geographic cusp systems to D1 charts and comparisons
- [ ] Broader verification suite against published reference charts

## Building

Requires a recent stable Rust toolchain.

Birth dates use the proleptic Gregorian calendar and astronomical year
numbering: `0000` means 1 BCE, `-0043` means 44 BCE. BCE entries require a
fixed UTC offset; historical Julian-calendar records must be converted first.

```sh
cargo test        # run the engine's unit, doc, and integration tests
cargo build       # build the workspace
```

Engine correctness is checked against two external references: **VAIA** (P.V.R.
Narasimha Rao's *Vedic Astrology: An Integrated Approach*) for ephemeris, varga,
and dasha results, and **Jagannatha Hora / PyJHora** for aspects, dignity,
friendship, Jaimini strength, arudhas, chara karakas, rasi dashas, and special
points.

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
