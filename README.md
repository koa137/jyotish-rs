# jyotish-rs

A modern, native Vedic astrology (jyotish) application written in Rust.

Existing jyotish software (Jagannatha Hora, Parashara's Light and others) is
capable but aging and closed-source. **jyotish-rs** aims to be an accurate,
fast, open and cross-platform alternative — a native desktop app for macOS and
Windows — built on a rigorously tested calculation engine whose results
are matched to **Jagannatha Hora (JHora)**, option for option.

## Status

🚧 **Working alpha.** The engine covers most of what JHora computes for a natal
chart, its annual charts and its progressions, and the desktop app exposes it
through a customizable card workspace. Calculations are verified against
JHora reference charts, PyJHora and P.V.R. Narasimha Rao's *Vedic Astrology:
An Integrated Approach* (VAIA). Where JHora and PyJHora disagree, the project
follows JHora.

## Features

### Positions and the zodiac

- Grahas Sun–Ketu (mean or true nodes), with speed and retrograde state;
  optionally **Uranus, Neptune and Pluto** for display (Calculation menu).
- **24 ayanamsas** — Lahiri, True Chitra, Pushya-Paksha, True Revati, True
  Mula, Raman, KP, KP-Senthil, Fagan–Bradley, Usha–Shashi, Yukteshwar, Surya
  Siddhanta and Aryabhata (true and mean Sun), SS Citra, SS Revati, J.N.
  Bhasin, De Luce, Djwhal Khul, Aldebaran 15° Tau, Galactic Centre 0° Sag,
  Hipparchos and Sassanian — plus the **tropical** zodiac, optionally with the
  nakshatras kept sidereal.
- JHora's planet calculation options: geocentric or topocentric, true or
  apparent positions, annual aberration, gravitational deflection, nutation
  and atmospheric refraction.
- The lagna as JHora computes it (tropical ascendant less the planets'
  ayanamsa, with nutation), or the Swiss Ephemeris sidereal ascendant.
- Nakshatras and padas, the 28-nakshatra scheme (with Abhijit), and the
  panchanga (tithi, vara, nakshatra, yoga, karana).
- Sunrise/sunset by any of JHora's definitions; upagrahas (Gulika, Maandi,
  Dhooma, Vyatipata, Parivesha, Indra Chapa, Upaketu, Kaala, Mrityu, …) and
  special lagnas (Bhava, Hora, Ghati, Varnada, Sree, Pranapada, Indu, Bhrigu
  Bindu); the 36 Tajaka sahamas.

### Divisional charts

- **Every varga JHora offers** — D1–D12, D16, D20, D24, D27, D30, D40, D45,
  D60, D81, D108, D144 and D150 — with each of JHora's calculation variants
  (Parasara, parivritti, Somanatha, Jagannatha, Uma-Shambhu, Krishna Mishra,
  Kalachakra, Raman and more).
- **Mixed (sub-divisional) charts**, e.g. the D10 of the D9.
- The **bhava / chalit chakra** with JHora's house systems (equal, each rasi a
  house, nakshatra-pada equal, Porphyry/Sripathi, Placidus, Koch,
  Regiomontanus, Campanus, axial rotation, Polich/Page, Alcabitus), lagna in
  the middle or at the start of the first house, any planet as reference, and
  in any divisional chart. The conditional-dasha assessment and the Compare
  view reckon chalit houses the same way.
- Divisional-lagna transit windows (when each varga's lagna changes sign).

### Dashas

All with unlimited drill-down and JHora's actual-solar-motion years.

- **Nakshatra dashas** — Vimshottari, Ashtottari, Yogini, Shodasottari,
  Dwadasottari, Panchottari, Shatabdika, Chaturashiti Sama, Dwisaptati Sama,
  Shashtihayani and Shattrimsa Sama, with JHora's options: 19 starting points
  (the Janma, Utpanna, Kshema and Aadhaana taras, lagna, Maandi, Gulika,
  Sookshma Trisphuta, any graha, Bhrigu Bindu, Indu Lagna, Pranapada), any
  divisional chart, seed-nakshatra shift, six antardasa orders and
  antizodiacal Vimshottari.
- **Conditional-dasha assessment** — which of Parasara's conditional dashas
  apply, with K. N. Rao's controller strengths and the dasha seed, by sign,
  chalit or either.
- **Rasi dashas** — Narayana, Chara (Parasara, K. N. Rao, Iranganti),
  Lagnamsaka, Padanathamsa, Sudasa, Drig, Lagna and AK Kendradi, Paryaya,
  Trikona, Yogardha, Kalachakra, Sudarsana Chakra, Shoola, Niryana Shoola,
  Navamsa, Varnada, Brahma, Sthira and Mandooka — on any divisional chart,
  with JHora's rasi dasa options (Aquarius/Scorpio co-lords, start sign, the
  stronger of each sign pair and its Saturn/Ketu exception, Chara's tripod
  seed).
- **Other dashas** — the graha dashas (Naisargika, Moola, Tara by Rath or
  Parasara, AK Kendradi Graha, Karaka, Kaala, Chakra) with JHora's Moola,
  Naisargika and Tara options, and the tithi/yoga/karana dashas (Tithi
  Ashtottari, Tithi Yogini, Yoga Vimsottari, Karana Chaturaseeti).
- Annual-chart compression of every dasha into the year (Tithi Pravesha,
  Tajaka), Mudda dasha and Patyayini.

### Jaimini, strengths and analysis

- Chara karakas (8, 7, 7 with PK merged into MK, and JHora's mixed scheme),
  Jaimini sign and planet strength, co-lords of Scorpio and Aquarius.
- Bhava arudhas A1–A12 by sign or by degree (PVR), with JHora's exceptions and
  node options.
- Degree-based Parasari **graha drishti**, dignity, compound friendship,
  combustion and planetary war.
- **Shadbala** and **Bhava bala**, rashmis (uchcha, cheshta, subha/asubha,
  ishta/kashta), **Vimsopaka** and **Vaiseshikamsa**.
- **Ashtakavarga** — BAV for the seven grahas and the lagna and the SAV, in
  every varga, with JHora's ashtakavarga options.
- Graha details: pushkara bhagas and navamsas, mrityu bhagas, drekkana
  natures, baladi avasthas and taras.
- **Yogas** — about 160 of JHora's yogas in its ten groups (Pancha
  Mahapurusha, solar, lunar, Nabhasa, raja, raja sambandha, dhana, daridra,
  pravrajya and others), each with its definition and results.
- **Chakras** — Sarvatobhadra, Kota, Kalachakra, Sudarsana, Shoola, Surya and
  Chandra Kalanala, and Tripataki, with natal planets and current transits.
- Varga presiding deities (BPHS).

### Annual charts, transits and progressions

- **Tithi Pravesha** — the annual chart when the natal tithi recurs.
- **Tajaka** — annual and monthly charts (mean or exact, tropical or sidereal
  year), Muntha, the five office-bearers and year lord, Tajaka strengths,
  sahamas, and Mudda dasha.
- **Gochara** — transits at any moment and place: house from the Moon and
  lagna, the favourable/vedha verdict and ashtakavarga support.
- **Progressions** — solar, nakshatra/Yogini dasha, Sudarsana Chakra dasha and
  Bhrigu progressions.
- **Ephemeris search** — when a planet enters a sign or nakshatra.

### Calculation preferences

JHora's preferences live in the **Calculation** menu: planet positions,
sunrise, upagrahas, arudhas, bhagas, ashtakavarga, divisional-chart variants,
houses, chara karakas, ayanamsa and nodes. *Restore Default* and *Recommended
by JHora's author* apply JHora's two presets, including the dasha options on
every dasha card.

## The desktop app

```sh
cd desktop
bun install
bun run tauri dev      # the native window with live reload
bun run test           # frontend tests (vitest)
bun run release        # build the .app and install it to /Applications
```

Birth data is entered with an offline city search (coordinates and IANA time
zone, DMS entry, historical DST warnings) and a Rodden rating. Charts can be
saved, categorized, searched, renamed and moved.

### Tabs

- **Chart** — named workspaces of draggable, resizable cards.
- **Tithi Pravesha** and **Tajaka** — the annual (and Tajaka monthly) charts,
  with a year bar, the Tajaka calculation options and office-bearers, and
  their own card workspaces.
- **Progressions** — the progressed chart for a chosen date.
- **Compare** — over- and under-represented placements in a category of saved
  charts versus a baseline (all other charts, the whole library or another
  category), per divisional chart: sign, element, house (whole-sign or
  chalit), nakshatra, sign shift from D1 (vargottama), conjunctions and
  retrogression.
- **Ephemeris** — sign and nakshatra ingress search.

### Cards

| Card | Shows |
| --- | --- |
| Chart | A divisional or mixed chart (North or South Indian), the chalit view, arudha markers, rotation to any lagna, lagna-change timing |
| Positions | Lagna, grahas (and optionally the outer planets): sign, degree, nakshatra, pada, retrogression, chara karaka; badhaka; upagrahas, special lagnas and sahamas |
| Dasha | Nakshatra · Rasi · Other tabs, each with its options, divisional chart and drill-down; the conditional-dasha panel |
| Aspects | Graha drishti strengths with dignity and friendship |
| Deities | Presiding deities of a divisional chart |
| Ashtakavarga | BAV and SAV tables |
| Shadbala | Shadbala, Bhava bala, rashmis, Vimsopaka, Vaiseshikamsa |
| Graha details | Combustion, war, pushkara, mrityu bhaga, drekkana, baladi, tara |
| Yogas | The yogas present, by group |
| Chakras | The eight chakras |
| Transit table / Transit chart | Gochara for a chosen moment and place |
| Birth details | Panchanga, janma essentials, sunrise/sunset, ayanamsa |
| Rectify time | Nudge the birth time and watch every card re-cast |

Display options (chart style, chart text size, chart labels) are in the **View**
menu; the outer planets are under **Calculation**. Settings, saved charts, categories and workspace layouts are
kept as `settings.json`, `charts.json` and `categories.json` in the app config
directory.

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
├── desktop/                # Tauri v2 + Solid.js + Tailwind desktop app (macOS)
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

## Building and testing

Requires a recent stable Rust toolchain (1.90+) and, for the desktop app,
[Bun](https://bun.sh).

```sh
cargo test                  # the engine crates: unit, doc and integration tests
cargo test --workspace      # also the desktop backend's command tests
cargo build
```

Plain `cargo build`/`test` target the four engine crates (`default-members`
in `Cargo.toml`) to keep the loop fast; the desktop app builds through
`tauri dev`.

Correctness is checked against JHora reference charts
(`crates/jyotish-chart/tests/jhora_reference.rs`), PyJHora's tables and VAIA's
worked examples.

## Releasing

Installers for macOS (universal `.dmg`) and Windows (NSIS `.exe` and `.msi`) are built by
`.github/workflows/release.yml` and published, with the updater manifest `latest.json`, to the
public [koa137/jyotish-rs-releases](https://github.com/koa137/jyotish-rs-releases) repo.
Installed apps check that manifest at launch and from **Check for Updates…** in the app menu,
and only install updates signed with the project's updater key.

To cut a release:

```sh
cd desktop
bun scripts/bump-version.mjs 0.2.0   # tauri.conf.json, package.json, Cargo.toml
# add a "## [0.2.0] - YYYY-MM-DD" section to CHANGELOG.md (required)
# commit on a branch, open a PR and merge it, then tag main:
git checkout main && git pull
git tag v0.2.0 && git push origin v0.2.0
```

The tag starts the workflow: it takes the version's section of `CHANGELOG.md` as the release
notes (and the in-app update's notes), refusing to release without one, creates a draft release, builds both platforms, uploads the
installers and `latest.json`, then publishes the release. It can also be re-run for an existing
tag from the Actions tab.

One-time setup (repo secrets):

| Secret | Value |
| --- | --- |
| `TAURI_SIGNING_PRIVATE_KEY` | the updater private key, `~/.tauri/jyotish-rs.key` |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | its password, `~/.tauri/jyotish-rs.key.password` |
| `RELEASES_TOKEN` | a fine-grained token with *Contents: read and write* on `jyotish-rs-releases` |

Keep a backup of the updater key: without it, installed apps can't receive further updates.
The installers aren't yet signed with Apple or Microsoft certificates, so macOS and Windows each
ask once before the first launch (see the releases repo's README).

## Data attribution

City search uses data from [GeoNames](https://www.geonames.org/)
(`cities500`, ~235k populated places), licensed under
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The embedded dataset
(`crates/jyotish-geo/data/cities.tsv.gz`) is a reduced, reformatted extract
(city, region, country, coordinates, IANA time zone, population) of that
source, stored gzip-compressed and decompressed once at startup.

## Licensing note ⚠️

This project is licensed under **AGPL-3.0-only**. That choice is deliberate:
the Swiss Ephemeris is offered under a dual license — **AGPL** for open-source
use, or a **paid commercial license**. Linking it under the free option
requires the combined work to be AGPL. If a commercial Swiss Ephemeris license
is obtained later, this project's license can be revisited.

See [LICENSE](./LICENSE).
