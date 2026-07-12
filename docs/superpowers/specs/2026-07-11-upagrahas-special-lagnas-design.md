# Upagrahas & special lagnas

**Date:** 2026-07-11
**Status:** Draft for review

## Goal

Add the 18 upagrahas (sub-planets / shadow points) and special lagnas (special
ascendants) that JHora shows, computed to match JHora, and append them to the
existing Positions table. Values verified against a real JHora chart.

## The 18 points

**Solar upagrahas** (pure functions of the Sun's sidereal longitude):
- Dhooma = Sun + 133°20′
- Vyatipata = 360° − Dhooma
- Parivesha = Vyatipata + 180°
- Indra Chapa (Indrachaapa) = 360° − Parivesha
- Upaketu = Sun − 30°  *(PyJHora's convention; some texts differ — we match JHora/PyJHora)*

**Kaala-vela upagrahas** (the ascendant at a fraction of the ruling planet's
day/night part): Gulika, Maandi, Kaala, Mrityu.
- The day (Hindu sunrise → sunset) and night (sunset → next sunrise) are each
  split into 8 equal parts. The parts are ruled by planets per weekday
  (`day_rulers` / `night_rulers` tables, ported from PyJHora `const.py:230–231`).
- The upagraha "rises" (take the ascendant) at the **begin** or **middle** of
  its ruling planet's part:
  - Gulika = **begin** of Saturn's part (planet index 6)
  - Maandi = **middle** of Saturn's part
  - Kaala = **middle** of the Sun's part (index 0)
  - Mrityu = **middle** of Mars's part (index 2)
- A birth before sunrise uses the previous day's sunset and the night rulers.
- Ref: PyJHora `drik.py:1946 upagraha_longitude` + the lambdas at 1910–1944.

**Special lagnas** — time-since-sunrise progressions of the Sun:
`special_lagna = (Sun_longitude_at_sunrise + minutes_since_sunrise × rate) mod 360`
(Ref: PyJHora `drik.py:2049 special_ascendant`; uses the Sun's position **at
Hindu sunrise**, not at birth.)
- Bhava Lagna — rate 0.25
- Hora Lagna — rate 0.5
- Ghati Lagna — rate 1.25
- Vighati Lagna — rate 15.0

**Other special lagnas / points** (ported verbatim from PyJHora `drik.py`):
- Pranapada Lagna — `pranapada_lagna` (2164)
- Indu Lagna — `indu_lagna` (2213)
- Sree Lagna — `sree_lagna` / `sree_lagna_from_moon_asc_longitudes` (2316/2338)
- Bhrigu Bindu — `bhrigu_bindhu_lagna` (2282) — midpoint of Moon and Rahu
- Varnada Lagna — `varnada_lagna` (charts.py:1747). Has 4 method variants
  (BV Raman, Sharma, Sanjay Rath, Jha-Pandey); **match JHora's default** and
  confirm against the fixture.

## Ephemeris parity — the one real divergence

Planets already match JHora: same Swiss Ephemeris, bundled `.se1` files, same
ayanamsa. The only divergence is the **sunrise convention**.

- PyJHora/JHora use **Hindu rising**: `BIT_HINDU_RISING` = disc-centre, no
  refraction, no ecliptic-latitude correction.
- The current `jyotish_ephemeris::sun_rise_set` uses standard *visible* sunrise
  (upper limb + refraction), ~1–2 min later.

That gap shifts every kaala-vela upagraha and special lagna. Fix: add a
Hindu-rising option to `sun_rise_set` and use it for these calcs. For
consistency in a Vedic app, also switch the birth-card sunrise/sunset + Vara to
Hindu rising. `SE_BIT_HINDU_RISING`'s exact value is confirmed from the vendored
`swephexp.h` at implementation time (composed from
`SE_BIT_DISC_CENTER | SE_BIT_NO_REFRACTION | SE_BIT_GEOCTR_NO_ECL_LAT`).

## Architecture

- **`jyotish-core`** — solar-upagraha formulas (pure, from Sun longitude);
  the day-ruler tables and the Sun-based special-lagna arithmetic where they are
  pure. No I/O.
- **`jyotish-ephemeris`** — Hindu-rising option on `sun_rise_set`; `lagna`
  (ascendant at any jd) already exists.
- **`jyotish-chart`** — a `special_points` module assembling all 18 for a cast
  chart: needs sunrise, weekday, the Sun/Moon/Rahu longitudes, and the
  ascendant at arbitrary instants. Returns each point's D1 sidereal longitude.
- **`tauri`** — map the 18 base longitudes through each divisional chart (the
  same `varga_position` path as grahas) and attach a `specialPoints` list to
  each `VargaChartDto`, so they follow the Positions card's varga selector.
- **frontend** — the Positions card appends a "Special Points" section after the
  grahas: rows of Name · Rashi · Degree · Nakshatra · Pada, read from the
  selected varga's `specialPoints`.

## UI

Append to the existing Positions card (no new card). A subtle section separator
after the grahas, then the 18 points in the same column layout (no retrograde
column — it doesn't apply). They map through the card's varga selector like the
grahas.

## Verification fixture

JHora "Natal Chart", **Pushya-Paksha ayanamsa**:
- 2000-09-23, 01:15:10, time zone **+1:00 fixed** (East of GMT)
- Oxford, UK — 51°45′00″ N, 1°15′00″ W (lat +51.75, lon −1.25)

Assert each computed point against the JHora values (Rashi + degrees; tolerance
a few arc-seconds for the sunrise-dependent ones):

| Point | JHora | | Point | JHora |
|---|---|---|---|---|
| Maandi | Cn 12°26′21″ | | Pranapada | Ar 9°35′27″ |
| Gulika | Cn 4°18′49″ | | Indu | Aq 3°15′02″ |
| Bhava L | Ge 12°09′25″ | | Bhrigu Bindu | Cn 1°22′46″ |
| Hora L | Pi 16°45′31″ | | Dhooma | Cp 20°53′18″ |
| Ghati L | Cn 0°33′50″ | | Vyatipata | Ge 9°06′42″ |
| Vighati L | Sg 9°35′27″ | | Parivesha | Sg 9°06′42″ |
| Varnada L | Ge 7°27′09″ | | Indra Chapa | Cn 20°53′18″ |
| Sree L | Cn 5°13′16″ | | Upaketu | Le 7°33′18″ |
| | | | Kaala | Le 14°01′02″ |
| | | | Mrityu | Ar 3°38′59″ |

Cross-check already confirmed from the values: Upaketu = Sun − 30° and Dhooma =
Sun + 133°20′ both place the Sun at **Virgo 7°33′18″** (Pushya-Paksha), and
Dhooma/Indra Chapa are exactly 180° apart — so the solar formulas + ayanamsa are
right before implementation.

## Open detail

- Varnada method: confirm which of PyJHora's 4 matches JHora's default against
  the fixture's Varnada L = Ge 7°27′09″.
