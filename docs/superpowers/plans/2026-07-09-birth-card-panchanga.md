# Birth Card Panchanga Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Show a rich, traditional birth-details block (Panchanga + Janma essentials + coordinates + sunrise/sunset/Julian Day) in the desktop birth card, computed in the Rust engine.

**Architecture:** Panchanga limbs (Tithi, Yoga, Karana, Vara) become pure functions in a new `jyotish-core::panchanga` module. Sunrise/sunset comes from a new raw-FFI `sun_rise_set` in `jyotish-ephemeris`. `jyotish-chart` assembles the full Panchanga (including the correct sunrise-based Vara). The Tauri layer surfaces it as a `panchanga` field on the existing `cast_chart` response, and the Solid.js `BirthCard` renders it as a dense grid.

**Tech Stack:** Rust (Cargo workspace, edition 2021), Swiss Ephemeris via `sweph` / raw `sweph-sys` FFI, chrono / chrono-tz, Tauri v2, Solid.js + Tailwind, vitest.

## Global Constraints

- Rust edition **2021**, `rust-version` **1.90** (workspace-wide).
- **`jyotish-core` must stay dependency-free** — do NOT add `chrono` (or any dep) to it. `Vara` takes a weekday **index** (`u8`, 0 = Sunday); callers with `chrono` map `Weekday` → index.
- All ecliptic longitudes are **sidereal**, degrees in `[0, 360)`. Panchanga uses sidereal (nirayana) Sun/Moon, consistent with the rest of the engine.
- The Swiss Ephemeris sidereal mode is **process-global**; Rust tests that cast charts must serialize via the existing `SIDEREAL_LOCK` / `serial()` mutex pattern already used in each crate's tests.
- Sunrise/sunset is **ayanamsa-independent** — do NOT set `SEFLG_SIDEREAL` for rise/set; use the plain ephemeris flag only.
- Follow existing naming: crates use romanized Sanskrit names via `Display`/`name()`; serde DTOs in the Tauri layer use `#[serde(rename_all = "camelCase")]`.
- Commit after every task with a `feat:` / `refactor:` message; end messages with the `Co-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>` trailer.
- Run engine tests from the repo root: `cargo test -p <crate>`. Run frontend tests from `desktop/`: `bun run test`.

---

## File Structure

- **Create** `crates/jyotish-core/src/panchanga.rs` — pure Tithi / Yoga / Karana / Vara types + functions.
- **Modify** `crates/jyotish-core/src/lib.rs` — `pub mod panchanga;` + re-exports.
- **Modify** `crates/jyotish-ephemeris/src/lib.rs` — add `RiseSet` + `sun_rise_set`.
- **Create** `crates/jyotish-chart/src/panchanga.rs` — `Panchanga` struct + assembly (governing sunrise + Vara).
- **Modify** `crates/jyotish-chart/src/lib.rs` — `mod panchanga;` + re-exports.
- **Modify** `desktop/src-tauri/src/lib.rs` — `PanchangaDto`, `ChartResponse.panchanga`, build wiring, delegate `tithi_name` to core.
- **Modify** `desktop/src/lib/types.ts` — `Panchanga` type + `ChartResponse.panchanga`.
- **Rewrite** `desktop/src/cards/BirthCard.tsx` — dense details grid.
- **Modify** `desktop/src/workspace/layout.ts` — bump `DEFAULT_SIZE.birth` / `MIN_SIZE.birth`, fix Chart 3 layout.

---

## Task 1: Core Panchanga module — Tithi

**Files:**
- Create: `crates/jyotish-core/src/panchanga.rs`
- Modify: `crates/jyotish-core/src/lib.rs`
- Test: inline `#[cfg(test)]` in `crates/jyotish-core/src/panchanga.rs`

**Interfaces:**
- Produces:
  - `pub enum Paksha { Shukla, Krishna }`
  - `pub struct Tithi { pub index: u8, pub paksha: Paksha }` with `impl fmt::Display`
  - `pub fn tithi(sun_longitude: f64, moon_longitude: f64) -> Tithi`
  - `Tithi::from_elongation(elongation_deg: f64) -> Tithi`
  - `pub(crate) fn elongation(sun: f64, moon: f64) -> f64` (shared by tithi + karana)

- [ ] **Step 1: Write the failing test**

Create `crates/jyotish-core/src/panchanga.rs` with:

```rust
//! Panchanga — the five limbs of the Vedic day (tithi, vara, nakshatra, yoga,
//! karana). Pure functions of the sidereal Sun and Moon longitudes; no I/O.

use crate::graha::Graha;
use std::fmt;

/// Fortnight (waxing/waning).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paksha {
    Shukla,
    Krishna,
}

/// The 15 tithi names within a paksha (index 14 = the full/new-moon tithi).
const TITHI_NAMES: [&str; 15] = [
    "Pratipada", "Dwitiya", "Tritiya", "Chaturthi", "Panchami", "Shashthi", "Saptami", "Ashtami",
    "Navami", "Dashami", "Ekadashi", "Dwadashi", "Trayodashi", "Chaturdashi", "Purnima",
];

/// A tithi (lunar day): 0..30 over the synodic month.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tithi {
    /// 0..=29 (0 = first tithi of Shukla paksha).
    pub index: u8,
    pub paksha: Paksha,
}

/// Signed-free elongation Moon−Sun, wrapped to `[0, 360)`.
pub(crate) fn elongation(sun: f64, moon: f64) -> f64 {
    (moon - sun).rem_euclid(360.0)
}

impl Tithi {
    /// The tithi for a Moon−Sun elongation (degrees). Elongation is
    /// ayanamsa-independent, so this holds for sidereal or tropical inputs.
    pub fn from_elongation(elongation_deg: f64) -> Tithi {
        let idx = ((elongation_deg.rem_euclid(360.0) / 12.0).floor() as i64).rem_euclid(30) as u8;
        let paksha = if idx < 15 { Paksha::Shukla } else { Paksha::Krishna };
        Tithi { index: idx, paksha }
    }
}

impl fmt::Display for Tithi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let idx = self.index as usize;
        // Preserves the historical labels: index 14 -> "Shukla Purnima",
        // index 29 -> "Krishna Amavasya".
        if idx < 15 {
            write!(f, "Shukla {}", TITHI_NAMES[idx])
        } else if idx == 29 {
            f.write_str("Krishna Amavasya")
        } else {
            write!(f, "Krishna {}", TITHI_NAMES[idx - 15])
        }
    }
}

/// The tithi from sidereal Sun and Moon longitudes.
pub fn tithi(sun_longitude: f64, moon_longitude: f64) -> Tithi {
    Tithi::from_elongation(elongation(sun_longitude, moon_longitude))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tithi_names_and_paksha() {
        // Elongation 54° -> Shukla Panchami (5th).
        let t = tithi(0.0, 54.0);
        assert_eq!(t.index, 4);
        assert_eq!(t.paksha, Paksha::Shukla);
        assert_eq!(t.to_string(), "Shukla Panchami");
        // New moon -> Shukla Pratipada.
        assert_eq!(tithi(100.0, 100.0).to_string(), "Shukla Pratipada");
        // Elongation 180° -> Krishna Pratipada.
        assert_eq!(tithi(0.0, 180.0).to_string(), "Krishna Pratipada");
        // Just short of new moon -> Krishna Amavasya (30th).
        let a = tithi(0.0, 354.0);
        assert_eq!(a.index, 29);
        assert_eq!(a.paksha, Paksha::Krishna);
        assert_eq!(a.to_string(), "Krishna Amavasya");
        // Full moon -> Shukla Purnima.
        assert_eq!(tithi(0.0, 174.0).to_string(), "Shukla Purnima");
    }
}
```

- [ ] **Step 2: Wire the module**

In `crates/jyotish-core/src/lib.rs`, add `pub mod panchanga;` next to the other
`pub mod` lines (after `pub mod nakshatra;`), and add to the re-export block:

```rust
pub use panchanga::{tithi, Paksha, Tithi};
```

- [ ] **Step 3: Run the test to verify it passes**

Run: `cargo test -p jyotish-core panchanga`
Expected: PASS (the `tithi_names_and_paksha` test and existing tests green).

- [ ] **Step 4: Commit**

```bash
git add crates/jyotish-core/src/panchanga.rs crates/jyotish-core/src/lib.rs
git commit -m "feat(core): add Panchanga tithi computation

Co-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>"
```

---

## Task 2: Core Panchanga — Yoga

**Files:**
- Modify: `crates/jyotish-core/src/panchanga.rs`
- Modify: `crates/jyotish-core/src/lib.rs`
- Test: inline `#[cfg(test)]` in `crates/jyotish-core/src/panchanga.rs`

**Interfaces:**
- Produces:
  - `pub struct Yoga { pub index: u8 }` with `impl fmt::Display` + `name()`
  - `pub fn yoga(sun_longitude: f64, moon_longitude: f64) -> Yoga`

- [ ] **Step 1: Write the failing test**

Append to `crates/jyotish-core/src/panchanga.rs` (before the final `#[cfg(test)]`
block is fine — add the test cases into the existing `tests` module and the
code above it):

```rust
/// The 27 nitya-yogas, from `(Sun + Moon)` sidereal longitude / 13°20′.
const YOGA_NAMES: [&str; 27] = [
    "Vishkambha", "Priti", "Ayushman", "Saubhagya", "Shobhana", "Atiganda", "Sukarma", "Dhriti",
    "Shula", "Ganda", "Vriddhi", "Dhruva", "Vyaghata", "Harshana", "Vajra", "Siddhi", "Vyatipata",
    "Variyana", "Parigha", "Shiva", "Siddha", "Sadhya", "Shubha", "Shukla", "Brahma", "Indra",
    "Vaidhriti",
];

/// A nitya-yoga: 0..27.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Yoga {
    pub index: u8,
}

impl Yoga {
    pub fn name(self) -> &'static str {
        YOGA_NAMES[self.index as usize]
    }
}

impl fmt::Display for Yoga {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The nitya-yoga from sidereal Sun and Moon longitudes.
pub fn yoga(sun_longitude: f64, moon_longitude: f64) -> Yoga {
    let sum = (sun_longitude + moon_longitude).rem_euclid(360.0);
    // 27 divisions of 13°20′ each.
    let index = ((sum / (360.0 / 27.0)).floor() as usize).min(26) as u8;
    Yoga { index }
}
```

Add this test into the `tests` module:

```rust
    #[test]
    fn yoga_from_sum() {
        assert_eq!(yoga(0.0, 0.0).to_string(), "Vishkambha");
        assert_eq!(yoga(10.0, 10.0).to_string(), "Priti"); // sum 20° -> index 1
        // Sum just under 360° stays in the last yoga.
        assert_eq!(yoga(359.0, 0.9).to_string(), "Vaidhriti");
    }
```

- [ ] **Step 2: Add re-export**

In `crates/jyotish-core/src/lib.rs`, extend the panchanga re-export line:

```rust
pub use panchanga::{tithi, yoga, Paksha, Tithi, Yoga};
```

- [ ] **Step 3: Run the test to verify it passes**

Run: `cargo test -p jyotish-core panchanga`
Expected: PASS (`yoga_from_sum` plus prior tests).

- [ ] **Step 4: Commit**

```bash
git add crates/jyotish-core/src/panchanga.rs crates/jyotish-core/src/lib.rs
git commit -m "feat(core): add Panchanga nitya-yoga

Co-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>"
```

---

## Task 3: Core Panchanga — Karana

**Files:**
- Modify: `crates/jyotish-core/src/panchanga.rs`
- Modify: `crates/jyotish-core/src/lib.rs`
- Test: inline `#[cfg(test)]` in `crates/jyotish-core/src/panchanga.rs`

**Interfaces:**
- Produces:
  - `pub struct Karana { pub name: &'static str }` with `impl fmt::Display`
  - `pub fn karana(sun_longitude: f64, moon_longitude: f64) -> Karana`

- [ ] **Step 1: Write the failing test**

Append to `crates/jyotish-core/src/panchanga.rs`:

```rust
/// The 7 movable (chara) karanas, cycling through the month.
const MOVABLE_KARANAS: [&str; 7] =
    ["Bava", "Balava", "Kaulava", "Taitila", "Gara", "Vanija", "Vishti"];

/// A karana (half-tithi). The four fixed karanas bookend the month; the seven
/// movable karanas repeat eight times between them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Karana {
    pub name: &'static str,
}

impl fmt::Display for Karana {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name)
    }
}

/// The karana from sidereal Sun and Moon longitudes. There are 60 half-tithis
/// (6° of elongation each) in a synodic month; the fixed karanas fall at
/// half-tithi 0 (Kimstughna) and 57–59 (Shakuni, Chatushpada, Naga).
pub fn karana(sun_longitude: f64, moon_longitude: f64) -> Karana {
    let half = ((elongation(sun_longitude, moon_longitude) / 6.0).floor() as i64).rem_euclid(60);
    let name = match half {
        0 => "Kimstughna",
        57 => "Shakuni",
        58 => "Chatushpada",
        59 => "Naga",
        n => MOVABLE_KARANAS[((n - 1).rem_euclid(7)) as usize],
    };
    Karana { name }
}
```

Add this test into the `tests` module:

```rust
    #[test]
    fn karana_fixed_and_movable() {
        assert_eq!(karana(0.0, 0.0).to_string(), "Kimstughna"); // half 0
        assert_eq!(karana(0.0, 6.0).to_string(), "Bava"); // half 1
        assert_eq!(karana(0.0, 12.0).to_string(), "Balava"); // half 2
        assert_eq!(karana(0.0, 342.0).to_string(), "Shakuni"); // half 57
        assert_eq!(karana(0.0, 348.0).to_string(), "Chatushpada"); // half 58
        assert_eq!(karana(0.0, 354.0).to_string(), "Naga"); // half 59
    }
```

- [ ] **Step 2: Add re-export**

In `crates/jyotish-core/src/lib.rs`:

```rust
pub use panchanga::{karana, tithi, yoga, Karana, Paksha, Tithi, Yoga};
```

- [ ] **Step 3: Run the test to verify it passes**

Run: `cargo test -p jyotish-core panchanga`
Expected: PASS.

- [ ] **Step 4: Commit**

```bash
git add crates/jyotish-core/src/panchanga.rs crates/jyotish-core/src/lib.rs
git commit -m "feat(core): add Panchanga karana

Co-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>"
```

---

## Task 4: Core Panchanga — Vara

**Files:**
- Modify: `crates/jyotish-core/src/panchanga.rs`
- Modify: `crates/jyotish-core/src/lib.rs`
- Test: inline `#[cfg(test)]` in `crates/jyotish-core/src/panchanga.rs`

**Interfaces:**
- Produces:
  - `pub enum Vara { Sunday, Monday, Tuesday, Wednesday, Thursday, Friday, Saturday }`
  - `Vara::from_index(index: u8) -> Vara` (0 = Sunday … 6 = Saturday)
  - `Vara::name(self) -> &'static str`, `Vara::lord(self) -> Graha`, `impl fmt::Display`

- [ ] **Step 1: Write the failing test**

Append to `crates/jyotish-core/src/panchanga.rs`:

```rust
/// The seven weekday-lords. Constructed from a weekday index (0 = Sunday) so
/// this crate stays free of a date library; callers with `chrono` pass
/// `weekday.num_days_from_sunday() as u8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vara {
    Sunday,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

impl Vara {
    pub const ALL: [Vara; 7] = [
        Vara::Sunday,
        Vara::Monday,
        Vara::Tuesday,
        Vara::Wednesday,
        Vara::Thursday,
        Vara::Friday,
        Vara::Saturday,
    ];

    /// From a weekday index, 0 = Sunday … 6 = Saturday (wraps modulo 7).
    pub fn from_index(index: u8) -> Vara {
        Vara::ALL[(index % 7) as usize]
    }

    pub fn name(self) -> &'static str {
        match self {
            Vara::Sunday => "Sunday",
            Vara::Monday => "Monday",
            Vara::Tuesday => "Tuesday",
            Vara::Wednesday => "Wednesday",
            Vara::Thursday => "Thursday",
            Vara::Friday => "Friday",
            Vara::Saturday => "Saturday",
        }
    }

    /// The graha ruling this weekday.
    pub fn lord(self) -> Graha {
        match self {
            Vara::Sunday => Graha::Sun,
            Vara::Monday => Graha::Moon,
            Vara::Tuesday => Graha::Mars,
            Vara::Wednesday => Graha::Mercury,
            Vara::Thursday => Graha::Jupiter,
            Vara::Friday => Graha::Venus,
            Vara::Saturday => Graha::Saturn,
        }
    }
}

impl fmt::Display for Vara {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}
```

Add this test into the `tests` module:

```rust
    #[test]
    fn vara_index_and_lord() {
        assert_eq!(Vara::from_index(0), Vara::Sunday);
        assert_eq!(Vara::from_index(0).lord(), Graha::Sun);
        assert_eq!(Vara::from_index(4), Vara::Thursday);
        assert_eq!(Vara::from_index(4).lord(), Graha::Jupiter);
        assert_eq!(Vara::from_index(6).lord(), Graha::Saturn);
        assert_eq!(Vara::from_index(7), Vara::Sunday); // wraps
    }
```

- [ ] **Step 2: Add re-export**

In `crates/jyotish-core/src/lib.rs`:

```rust
pub use panchanga::{karana, tithi, yoga, Karana, Paksha, Tithi, Vara, Yoga};
```

- [ ] **Step 3: Run the test to verify it passes**

Run: `cargo test -p jyotish-core`
Expected: PASS (all core tests, including doc tests).

- [ ] **Step 4: Commit**

```bash
git add crates/jyotish-core/src/panchanga.rs crates/jyotish-core/src/lib.rs
git commit -m "feat(core): add Panchanga vara (weekday lord)

Co-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>"
```

---

## Task 5: Ephemeris sunrise/sunset (`sun_rise_set`)

**Files:**
- Modify: `crates/jyotish-ephemeris/src/lib.rs`
- Test: inline `#[cfg(test)]` in `crates/jyotish-ephemeris/src/lib.rs`

**Interfaces:**
- Consumes: `Settings`, `Source`, `ephemeris_available()`, `julian_day_ut` (existing).
- Produces:
  - `pub struct RiseSet { pub sunrise: Option<f64>, pub sunset: Option<f64> }`
  - `pub fn sun_rise_set(jd_ut: f64, latitude: f64, longitude: f64, settings: Settings) -> Result<RiseSet>` — the next sunrise and next sunset strictly after `jd_ut` (both `Option`, `None` when the Sun is circumpolar for that event). Julian Days in UT.

- [ ] **Step 1: Write the failing test**

Add to the `#[cfg(test)] mod tests` block in `crates/jyotish-ephemeris/src/lib.rs`
(it already has a `serial()` / `SIDEREAL_LOCK` helper — reuse it):

```rust
    #[test]
    fn sunrise_before_sunset_at_delhi() {
        let _g = serial();
        // Local midnight of 1990-03-15 IST is 1990-03-14 18:30 UT.
        let jd_mid = julian_day_ut(1990, 3, 14, 18, 30, 0.0);
        let rs = sun_rise_set(jd_mid, 28.6139, 77.2090, Settings::default()).unwrap();
        let sunrise = rs.sunrise.expect("sunrise exists at Delhi");
        let sunset = rs.sunset.expect("sunset exists at Delhi");
        // Both events are on the following civil day, sunrise before sunset,
        // with a plausible day length (roughly 11–13 h near the equinox).
        assert!(sunrise > jd_mid && sunrise < jd_mid + 1.0, "sunrise {sunrise}");
        assert!(sunset > sunrise, "sunset {sunset} after sunrise {sunrise}");
        let day_hours = (sunset - sunrise) * 24.0;
        assert!((10.0..14.0).contains(&day_hours), "day length {day_hours}h");
    }
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `cargo test -p jyotish-ephemeris sunrise_before_sunset_at_delhi`
Expected: FAIL — `cannot find function sun_rise_set` / `cannot find type RiseSet`.

- [ ] **Step 3: Implement `sun_rise_set`**

Add to `crates/jyotish-ephemeris/src/lib.rs`, in the `// --- public API` section
(after `pub fn lagna(...)` is a good home):

```rust
/// The next sunrise / sunset after a moment, as Julian Days (UT).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RiseSet {
    /// Next sunrise strictly after the query instant, or `None` if the Sun is
    /// circumpolar (no rise in the search window — polar day/night).
    pub sunrise: Option<f64>,
    /// Next sunset strictly after the query instant, or `None` if circumpolar.
    pub sunset: Option<f64>,
}

/// The raw ephemeris flag for rise/set. Sunrise is ayanamsa-independent, so this
/// is the plain Swiss/Moshier flag with NO sidereal bit.
fn rise_ephe_flag(source: Source) -> i32 {
    let use_swiss = matches!(source, Source::SwissWithFallback)
        && EPHE_AVAILABLE.load(std::sync::atomic::Ordering::Relaxed);
    let flag = if use_swiss {
        sweph_sys::SEFLG_SWIEPH
    } else {
        sweph_sys::SEFLG_MOSEPH
    };
    flag as i32
}

/// One `swe_rise_trans` call. `rsmi` selects rise vs set (`SE_CALC_RISE` /
/// `SE_CALC_SET`). Returns `Ok(None)` when the event does not occur
/// (circumpolar), `Ok(Some(jd))` otherwise.
fn rise_trans(jd_ut: f64, latitude: f64, longitude: f64, rsmi: i32, epheflag: i32) -> Result<Option<f64>> {
    let mut geopos = [longitude, latitude, 0.0f64];
    let mut tret = [0.0f64; 3];
    let mut serr = [0 as std::os::raw::c_char; 256];
    // Swiss Ephemeris: OK(0) on success, -2 if the event does not occur
    // (circumpolar), ERR(-1) on error.
    let ret = unsafe {
        sweph_sys::swe_rise_trans(
            jd_ut,
            sweph_sys::SE_SUN as i32,
            std::ptr::null_mut(),
            epheflag,
            rsmi,
            geopos.as_mut_ptr(),
            0.0,
            0.0,
            tret.as_mut_ptr(),
            serr.as_mut_ptr(),
        )
    };
    if ret == -2 {
        Ok(None)
    } else if ret < 0 {
        Err(EphemerisError::Backend("failed to compute sunrise/sunset".into()))
    } else {
        Ok(Some(tret[0]))
    }
}

/// The next sunrise and next sunset strictly after `jd_ut` at a location
/// (degrees; north and east positive). Works with both the Swiss and Moshier
/// sources, so it does not require the `.se1` data files.
pub fn sun_rise_set(jd_ut: f64, latitude: f64, longitude: f64, settings: Settings) -> Result<RiseSet> {
    let epheflag = rise_ephe_flag(settings.source);
    let sunrise = rise_trans(jd_ut, latitude, longitude, sweph_sys::SE_CALC_RISE as i32, epheflag)?;
    let sunset = rise_trans(jd_ut, latitude, longitude, sweph_sys::SE_CALC_SET as i32, epheflag)?;
    Ok(RiseSet { sunrise, sunset })
}
```

Note: `EphemerisError::Backend(String)` is the existing variant used elsewhere in
this file (see `ayanamsa_value`). `sweph_sys` is already a dependency and in
scope. If a constant name mismatches at compile time, confirm against
`sweph-sys` — the vendored header defines `SE_SUN` (0), `SE_CALC_RISE` (1),
`SE_CALC_SET` (2), `SEFLG_SWIEPH` (2), `SEFLG_MOSEPH` (4).

- [ ] **Step 4: Run the test to verify it passes**

Run: `cargo test -p jyotish-ephemeris sunrise_before_sunset_at_delhi`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/jyotish-ephemeris/src/lib.rs
git commit -m "feat(ephemeris): add sun_rise_set via swe_rise_trans

Co-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>"
```

---

## Task 6: Chart-layer Panchanga assembly (with sunrise-based Vara)

**Files:**
- Create: `crates/jyotish-chart/src/panchanga.rs`
- Modify: `crates/jyotish-chart/src/lib.rs`
- Test: inline `#[cfg(test)]` in `crates/jyotish-chart/src/panchanga.rs`

**Interfaces:**
- Consumes: `jyotish_core::{tithi, yoga, karana, Vara, Tithi, Yoga, Karana, NakshatraPosition}`, `jyotish_ephemeris::{sun_rise_set, Settings}`, `crate::Zone`.
- Produces:
  - `pub struct Panchanga { pub tithi: Tithi, pub vara: Vara, pub nakshatra: NakshatraPosition, pub yoga: Yoga, pub karana: Karana, pub sunrise: Option<f64>, pub sunset: Option<f64> }`
  - `pub fn panchanga(jd_ut: f64, latitude: f64, longitude: f64, zone: Zone, sun_longitude: f64, moon_longitude: f64, settings: Settings) -> Result<Panchanga, ChartError>`

- [ ] **Step 1: Write the failing test**

Create `crates/jyotish-chart/src/panchanga.rs`:

```rust
//! Panchanga assembly: combines the pure tithi/yoga/karana math with the
//! ephemeris sunrise to produce the full five limbs, including the correct
//! sunrise-based Vara (the jyotish day runs sunrise to sunrise).

use chrono::{Datelike, FixedOffset, TimeZone, Utc, Weekday};
use jyotish_core::{karana, tithi, yoga, Karana, NakshatraPosition, Tithi, Vara, Yoga};
use jyotish_ephemeris::{sun_rise_set, Settings};

use crate::{ChartError, Zone};

/// The five limbs (plus sunrise/sunset) for a moment and place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Panchanga {
    pub tithi: Tithi,
    pub vara: Vara,
    /// The Moon's nakshatra position (the Janma Nakshatra).
    pub nakshatra: NakshatraPosition,
    pub yoga: Yoga,
    pub karana: Karana,
    /// Governing sunrise (the last sunrise at or before the moment), JD UT.
    pub sunrise: Option<f64>,
    /// The sunset following the governing sunrise, JD UT.
    pub sunset: Option<f64>,
}

/// Julian Day (UT) to the local civil weekday in `zone`.
fn local_weekday(jd_ut: f64, zone: Zone) -> Weekday {
    let unix = (jd_ut - 2_440_587.5) * 86_400.0;
    let utc = Utc.timestamp_opt(unix.round() as i64, 0).single().unwrap_or_default();
    match zone {
        Zone::Iana(tz) => utc.with_timezone(&tz).weekday(),
        Zone::FixedMinutes(mins) => {
            let off = FixedOffset::east_opt(mins * 60).unwrap_or_else(|| FixedOffset::east_opt(0).unwrap());
            utc.with_timezone(&off).weekday()
        }
    }
}

/// The last sunrise at or before `jd_ut` (the sunrise that began the jyotish
/// day containing the moment), or `None` if the Sun is circumpolar.
fn governing_sunrise(jd_ut: f64, latitude: f64, longitude: f64, settings: Settings) -> Result<Option<f64>, ChartError> {
    // `sun_rise_set` returns the next sunrise strictly after its argument.
    // Start ~1.5 days back so at least one sunrise precedes the moment, then
    // walk forward to the last sunrise still <= jd_ut (bounded; sunrises are
    // ~1 day apart).
    let mut gov: Option<f64> = None;
    let mut probe = jd_ut - 1.5;
    for _ in 0..4 {
        match sun_rise_set(probe, latitude, longitude, settings)?.sunrise {
            Some(sr) if sr <= jd_ut => {
                gov = Some(sr);
                probe = sr + 0.01;
            }
            _ => break,
        }
    }
    Ok(gov)
}

/// Assemble the Panchanga. Sun/Moon are sidereal longitudes (from a cast
/// chart); `zone` and place drive the sunrise-based Vara.
pub fn panchanga(
    jd_ut: f64,
    latitude: f64,
    longitude: f64,
    zone: Zone,
    sun_longitude: f64,
    moon_longitude: f64,
    settings: Settings,
) -> Result<Panchanga, ChartError> {
    let sunrise = governing_sunrise(jd_ut, latitude, longitude, settings)?;
    // Sunset following the governing sunrise (for display).
    let sunset = match sunrise {
        Some(sr) => sun_rise_set(sr, latitude, longitude, settings)?.sunset,
        None => None,
    };
    // Vara from the governing sunrise's local date; fall back to the moment's
    // civil weekday when there is no sunrise (polar case).
    let weekday = local_weekday(sunrise.unwrap_or(jd_ut), zone);
    let vara = Vara::from_index(weekday.num_days_from_sunday() as u8);

    Ok(Panchanga {
        tithi: tithi(sun_longitude, moon_longitude),
        vara,
        nakshatra: NakshatraPosition::from_longitude(moon_longitude),
        yoga: yoga(sun_longitude, moon_longitude),
        karana: karana(sun_longitude, moon_longitude),
        sunrise,
        sunset,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{cast_chart, BirthData};
    use chrono_tz::Asia::Kolkata;
    use jyotish_core::Graha;
    use std::sync::Mutex;

    static SIDEREAL_LOCK: Mutex<()> = Mutex::new(());

    fn delhi_1990() -> BirthData {
        BirthData {
            year: 1990, month: 3, day: 15, hour: 14, minute: 30, second: 0,
            zone: Zone::Iana(Kolkata),
            latitude: 28.6139, longitude: 77.2090,
        }
    }

    #[test]
    fn panchanga_for_delhi_1990() {
        let _g = SIDEREAL_LOCK.lock().unwrap();
        let chart = cast_chart(&delhi_1990(), Settings::default()).unwrap();
        let sun = chart.grahas.iter().find(|p| p.graha == Graha::Sun).unwrap().longitude;
        let moon = chart.grahas.iter().find(|p| p.graha == Graha::Moon).unwrap().longitude;
        let p = panchanga(
            chart.jd_ut, 28.6139, 77.2090, Zone::Iana(Kolkata), sun, moon, Settings::default(),
        )
        .unwrap();
        // 1990-03-15 was a Thursday; birth 14:30 IST is after sunrise, so the
        // governing sunrise is that morning -> Thursday / Guru.
        assert_eq!(p.vara, Vara::Thursday);
        assert_eq!(p.vara.lord(), Graha::Jupiter);
        // Sunrise resolved and precedes the birth instant.
        let sr = p.sunrise.expect("sunrise");
        assert!(sr <= chart.jd_ut && sr > chart.jd_ut - 1.0);
        // Panchanga Nakshatra is the Moon's nakshatra.
        assert_eq!(p.nakshatra.nakshatra, NakshatraPosition::from_longitude(moon).nakshatra);
        // Limbs render to non-empty labels.
        assert!(!p.tithi.to_string().is_empty());
        assert!(!p.yoga.to_string().is_empty());
        assert!(!p.karana.to_string().is_empty());
    }
}
```

- [ ] **Step 2: Wire the module**

In `crates/jyotish-chart/src/lib.rs`, add near the top module declarations
(after `mod birth;`):

```rust
mod panchanga;
```

and add to the re-export block (near `pub use birth::{...}`):

```rust
pub use panchanga::{panchanga, Panchanga};
```

- [ ] **Step 3: Run the test to verify it passes**

Run: `cargo test -p jyotish-chart panchanga`
Expected: PASS (`panchanga_for_delhi_1990`).

- [ ] **Step 4: Commit**

```bash
git add crates/jyotish-chart/src/panchanga.rs crates/jyotish-chart/src/lib.rs
git commit -m "feat(chart): assemble Panchanga with sunrise-based Vara

Co-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>"
```

---

## Task 7: Tauri — surface `panchanga` on the chart response

**Files:**
- Modify: `desktop/src-tauri/src/lib.rs`
- Test: `#[cfg(test)] mod tests` in `desktop/src-tauri/src/lib.rs`

**Interfaces:**
- Consumes: `jyotish_chart::{panchanga, Panchanga, Zone}`, `jyotish_core::panchanga::Tithi` (via delegation), the existing `build_chart_response(chart, birth)`.
- Produces: `PanchangaDto` (serde camelCase) + `ChartResponse.panchanga`.

- [ ] **Step 1: Write the failing test**

In the `tests` module of `desktop/src-tauri/src/lib.rs`, add:

```rust
    #[test]
    fn cast_chart_includes_panchanga() {
        let _guard = SIDEREAL_LOCK.lock().unwrap();
        let r = cast_chart(delhi_1990()).unwrap();
        // 1990-03-15 14:30 IST -> Thursday / Jupiter, with a resolved sunrise.
        assert_eq!(r.panchanga.vara, "Thursday");
        assert_eq!(r.panchanga.vara_lord, "Jupiter");
        assert!(r.panchanga.sunrise.is_some());
        assert!(!r.panchanga.tithi.is_empty());
        assert!(!r.panchanga.nakshatra.is_empty());
        assert!(r.panchanga.pada >= 1 && r.panchanga.pada <= 4);
    }
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `cd desktop/src-tauri && cargo test cast_chart_includes_panchanga`
Expected: FAIL — no field `panchanga` on `ChartResponse`.

- [ ] **Step 3: Add the DTO, delegate `tithi_name`, and wire the build**

3a. Update imports at the top of `desktop/src-tauri/src/lib.rs`. Extend the
`jyotish_chart` use to include the panchanga items:

```rust
use jyotish_chart::{cast_chart as engine_cast, panchanga as compute_panchanga, BirthData, Chart, Panchanga, Tz, Zone};
```

3b. Add the DTO (place it near `DashaSpanDto`):

```rust
/// The Panchanga (five limbs) for the chart's moment, for the birth card.
/// `sunrise`/`sunset` are local `HH:MM` strings (absent at polar latitudes).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PanchangaDto {
    tithi: String,
    vara: String,
    vara_lord: String,
    nakshatra: String,
    pada: u8,
    yoga: String,
    karana: String,
    sunrise: Option<String>,
    sunset: Option<String>,
}
```

3c. Add a `panchanga: PanchangaDto` field to `struct ChartResponse` (append it
after `jd_ut: f64,`), updating its doc comment's field list if you like.

3d. Add two small helpers (near `tithi_name`, which is defined lower in the
file). First, format a JD as local time; second, delegate `tithi_name` to the
core `Tithi` so there is a single source:

```rust
/// A Julian Day (UT) as a local `HH:MM` string in `tz`.
fn jd_to_local_hm(jd: f64, tz: Tz) -> Option<String> {
    let unix = (jd - 2_440_587.5) * 86_400.0;
    chrono::DateTime::from_timestamp(unix.round() as i64, 0)
        .map(|dt| dt.with_timezone(&tz).format("%H:%M").to_string())
}
```

Then replace the body of the existing `fn tithi_name(elongation: f64) -> String`
(currently a self-contained NAMES table) with a delegation:

```rust
/// The tithi name for a Moon−Sun elongation, e.g. 54° → "Shukla Panchami".
fn tithi_name(elongation: f64) -> String {
    jyotish_core::Tithi::from_elongation(elongation).to_string()
}
```

(Delete the now-unused `NAMES` array inside the old `tithi_name`.) This keeps
`tithi_pravesha`'s `natal_tithi` output byte-for-byte identical.

3e. In `build_chart_response(chart, birth)`, after the `dashas` are computed and
before the final `Ok(ChartResponse { ... })`, assemble the panchanga. The Sun
and Moon longitudes come from `chart.grahas`:

```rust
    // Panchanga (five limbs) for the chart moment.
    let tz: Tz = birth
        .timezone
        .parse()
        .map_err(|_| format!("Unknown time zone: {}", birth.timezone))?;
    let sun_lon = chart.grahas.iter().find(|p| p.graha == Graha::Sun).map(|p| p.longitude)
        .expect("chart always contains the Sun");
    let moon_lon = chart.grahas.iter().find(|p| p.graha == Graha::Moon).map(|p| p.longitude)
        .expect("chart always contains the Moon");
    let pan: Panchanga = compute_panchanga(
        chart.jd_ut,
        birth.latitude,
        birth.longitude,
        Zone::Iana(tz),
        sun_lon,
        moon_lon,
        chart.settings,
    )
    .map_err(|e| e.to_string())?;
    let panchanga = PanchangaDto {
        tithi: pan.tithi.to_string(),
        vara: pan.vara.to_string(),
        vara_lord: pan.vara.lord().to_string(),
        nakshatra: pan.nakshatra.nakshatra.to_string(),
        pada: pan.nakshatra.pada,
        yoga: pan.yoga.to_string(),
        karana: pan.karana.to_string(),
        sunrise: pan.sunrise.and_then(|jd| jd_to_local_hm(jd, tz)),
        sunset: pan.sunset.and_then(|jd| jd_to_local_hm(jd, tz)),
    };
```

Then add `panchanga,` to the returned `ChartResponse { ... }` literal.

Note: `Graha` is already imported at the top of the file. `birth` here is
`&BirthInput`, which has `timezone: String`, `latitude`, `longitude`.

- [ ] **Step 4: Run the tests to verify they pass**

Run: `cd desktop/src-tauri && cargo test`
Expected: PASS — `cast_chart_includes_panchanga` passes AND the existing
`tithi_pravesha_recurs_natal_tithi` test still passes (delegation preserved the
strings).

- [ ] **Step 5: Commit**

```bash
git add desktop/src-tauri/src/lib.rs
git commit -m "feat(tauri): surface Panchanga on the chart response

Co-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>"
```

---

## Task 8: Frontend — Panchanga type, BirthCard grid, layout sizing

**Files:**
- Modify: `desktop/src/lib/types.ts`
- Rewrite: `desktop/src/cards/BirthCard.tsx`
- Modify: `desktop/src/workspace/layout.ts`
- Test: `desktop/src/workspace/layout.test.ts` (existing; must stay green)

**Interfaces:**
- Consumes: `ChartResponse.panchanga` (Task 7), `useChart()` context (`chart`, `castBirth`, `editBirth`, `birthSummary`), `vargas[0]` (D1) for Moon sign + Lagna, `dms` / `dmsParts` from `lib/format`.

- [ ] **Step 1: Add the `Panchanga` type**

In `desktop/src/lib/types.ts`, add:

```typescript
export type Panchanga = {
  tithi: string;
  vara: string;
  varaLord: string;
  nakshatra: string;
  pada: number;
  yoga: string;
  karana: string;
  sunrise: string | null;
  sunset: string | null;
};
```

and add `panchanga: Panchanga;` to the `ChartResponse` type (after `jdUt: number;`).

- [ ] **Step 2: Rewrite `BirthCard.tsx`**

Replace the entire contents of `desktop/src/cards/BirthCard.tsx` with:

```tsx
import { Show, For, type JSX } from "solid-js";
import { useChart } from "../chart/ChartContext";
import { dms, dmsParts } from "../lib/format";

/** A labeled key/value cell in the details grid. */
function Field(p: { label: string; value: JSX.Element }): JSX.Element {
  return (
    <div class="flex flex-col gap-[0.1rem]">
      <span class="text-[0.62rem] font-semibold uppercase tracking-[0.04em] text-faint">
        {p.label}
      </span>
      <span class="text-[0.82rem] text-fg tabular-nums">{p.value}</span>
    </div>
  );
}

/** The birth card: the edit-summary button, then a dense grid of birth details
 * — Panchanga (tithi/vara/nakshatra/yoga/karana), Janma essentials (Moon sign +
 * lagna), coordinates, and sunrise/sunset/Julian Day — plus the sidereal line.
 * All values come from the shared cast chart. Takes no per-card settings. */
export function BirthCard(p: { config: Record<string, never> }): JSX.Element {
  void p;
  const ctx = useChart();

  const d1 = () => ctx.chart()?.vargas?.[0];
  const moonSign = () => d1()?.grahas.find((g) => g.graha === "Moon")?.rashi ?? "—";
  const lagna = () => d1()?.lagna;

  const latLabel = () => {
    const b = ctx.castBirth();
    if (!b) return "—";
    const g = dmsParts(b.latitude, "lat");
    return `${g.deg}°${String(g.min).padStart(2, "0")}′ ${g.hemi}`;
  };
  const lonLabel = () => {
    const b = ctx.castBirth();
    if (!b) return "—";
    const g = dmsParts(b.longitude, "lon");
    return `${g.deg}°${String(g.min).padStart(2, "0")}′ ${g.hemi}`;
  };

  return (
    <Show when={ctx.chart()}>
      {(c) => (
        <div class="flex h-full w-full flex-col overflow-auto">
          <button
            class="group -mx-2 -mt-[0.35rem] mb-[0.7rem] flex w-full items-center justify-between gap-3 rounded-md border border-line px-2 py-[0.4rem] text-left text-[0.86rem] text-muted hover:border-accent hover:bg-panel-2 hover:text-fg"
            onClick={() => ctx.editBirth()}
            title="Edit birth data"
          >
            <span class="truncate">{ctx.birthSummary()}</span>
            <span class="shrink-0 text-[0.72rem] font-semibold text-accent">✎ Edit</span>
          </button>

          <div class="grid grid-cols-2 gap-x-4 gap-y-[0.55rem] sm:grid-cols-3">
            <Field label="Tithi" value={c().panchanga.tithi} />
            <Field label="Vara" value={`${c().panchanga.vara} · ${c().panchanga.varaLord}`} />
            <Field
              label="Nakshatra"
              value={`${c().panchanga.nakshatra} (${c().panchanga.pada})`}
            />
            <Field label="Yoga" value={c().panchanga.yoga} />
            <Field label="Karana" value={c().panchanga.karana} />
            <Field label="Janma Rashi" value={moonSign()} />
            <Show when={lagna()}>
              {(l) => <Field label="Lagna" value={`${l().rashi} ${dms(l().degreeInSign)}`} />}
            </Show>
            <Field label="Latitude" value={latLabel()} />
            <Field label="Longitude" value={lonLabel()} />
            <Field label="Sunrise" value={c().panchanga.sunrise ?? "—"} />
            <Field label="Sunset" value={c().panchanga.sunset ?? "—"} />
            <Field label="Julian Day" value={c().jdUt.toFixed(4)} />
          </div>

          <p class="mt-auto pt-[0.7rem] text-[0.72rem] text-faint tabular-nums">
            Sidereal · {c().ayanamsaName} {c().ayanamsa.toFixed(4)}° · {c().ephemeris}
          </p>
        </div>
      )}
    </Show>
  );
}
```

Note: `VargaChart.grahas[].rashi`, `VargaLagna.rashi` / `.degreeInSign` come from
the existing `types.ts`; `jdUt` and `panchanga` were added in Steps 1 / Task 7.

- [ ] **Step 3: Grow the default birth card and fix Chart 3 layout**

In `desktop/src/workspace/layout.ts`:

3a. Update the two size records:

```typescript
export const MIN_SIZE: Record<CardType, { w: number; h: number }> = {
  chart: { w: 4, h: 5 },
  dasha: { w: 3, h: 5 },
  positions: { w: 4, h: 4 },
  birth: { w: 3, h: 3 },
};
export const DEFAULT_SIZE: Record<CardType, { w: number; h: number }> = {
  chart: { w: 4, h: 6 },
  dasha: { w: 4, h: 8 },
  positions: { w: 6, h: 6 },
  birth: { w: 4, h: 4 },
};
```

3b. In `defaultDashboard()`, the `chart3` workspace now has a taller birth card
(h4) at `(0,0)`, so move the cards below it down from `y: 2` to `y: 4` to avoid
overlap:

```typescript
    {
      id: "chart3",
      name: "Chart 3",
      cards: [
        { id: "w3-birth", type: "birth", x: 0, y: 0, ...DEFAULT_SIZE.birth, config: {} },
        chart("w3-d1", 0, 4, "D1"),
        { id: "w3-pos", type: "positions", x: 4, y: 4, ...DEFAULT_SIZE.positions, config: { varga: "D1" } },
      ],
    },
```

- [ ] **Step 4: Run the frontend tests**

Run: `cd desktop && bun run test`
Expected: PASS — `layout.test.ts` (ids still `["chart1","chart2","chart3"]`,
round-trip and fallback intact) and `format.test.ts` stay green.

- [ ] **Step 5: Type-check the build**

Run: `cd desktop && bunx tsc --noEmit -p tsconfig.json`
Expected: no type errors (the new `panchanga` field and `Panchanga` type resolve).

- [ ] **Step 6: Commit**

```bash
git add desktop/src/lib/types.ts desktop/src/cards/BirthCard.tsx desktop/src/workspace/layout.ts
git commit -m "feat(desktop): show full birth details in the birth card

Co-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>"
```

- [ ] **Step 7: Visual verification (manual)**

Run: `cd desktop && bun run tauri dev`
Confirm the birth card shows the Panchanga row (Tithi, Vara + lord, Nakshatra +
pada, Yoga, Karana), Janma Rashi + Lagna, coordinates, sunrise/sunset, and
Julian Day, and that the default Chart 3 layout has no overlapping cards. Use
the `verify` skill / project run skill if available.

---

## Self-Review

**Spec coverage:**
- Panchanga (Tithi/Vara/Yoga/Karana) — Tasks 1–4 (core), 6 (assembly), 7 (DTO), 8 (UI). ✓
- Nakshatra shown once under Panchanga — `Panchanga.nakshatra` (Moon), rendered under Panchanga only. ✓
- Janma Rashi (Moon sign) + Lagna — Task 8 from `vargas[0]`. ✓
- Coordinates — Task 8 via `castBirth()` + `dmsParts`. ✓
- Sunrise/sunset — Tasks 5 (ephemeris), 6 (governing), 7 (local HH:MM). ✓
- Julian Day — Task 8 from `jdUt`. ✓
- LST explicitly dropped — no task. ✓
- Engine-computed, unit-tested — core/ephemeris/chart tests in Tasks 1–6. ✓
- Correct sunrise-based Vara + polar fallback — Task 6 `governing_sunrise` / fallback. ✓
- Single tithi source (absorb Tauri duplicate) — Task 7 Step 3d delegation. ✓
- Added to existing `cast_chart` response (TP gets it free) — Task 7 in `build_chart_response`, shared by natal + TP. ✓
- Default card grows, stays resizable/scrolls, persisted layouts unaffected — Task 8 Step 3 (`overflow-auto` in card; `DEFAULT_SIZE` only affects new/default cards). ✓

**Placeholder scan:** No TBD/TODO; every code step shows complete code. ✓

**Type consistency:** `Tithi::from_elongation` (Tasks 1, 7); `Vara::from_index` + `lord()` (Tasks 4, 6, 7); `sun_rise_set` → `RiseSet { sunrise, sunset }` (Tasks 5, 6); `panchanga(...)` seven-arg signature identical in Tasks 6 and 7; `PanchangaDto` fields (`varaLord` via `vara_lord`) match the TS `Panchanga` type and the BirthCard reads (`varaLord`, `pada`, `sunrise`). ✓
