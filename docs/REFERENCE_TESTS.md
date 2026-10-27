# Reference-test coverage

These tests run offline against checked-in values. They have different degrees
of independence; passing them does not certify all chart calculations or all
traditional conventions.

| Reference | Scope and convention | Test | What it establishes |
| --- | --- | --- | --- |
| [NASA JPL Horizons](https://ssd.jpl.nasa.gov/horizons/manual.html#observer-table-quantities) | Sun through Saturn, geocentric, 1900, 1950, 2000 and 2024; observer quantity 31, DE441, IAU76/80 apparent ecliptic of date | `crates/jyotish-ephemeris/tests/horizons_reference.rs` | 28 external longitude sanity checks. The app uses geometric positions with Moshier, not Horizons' apparent convention; 90 arcseconds is a convention-aware tolerance, not an accuracy certificate. |
| [US Naval Observatory one-day API](https://aa.usno.navy.mil/data/api.html) | Rome, Washington, Sydney and Quito, 1990–2024; sunrise and sunset in UTC | `crates/jyotish-ephemeris/tests/usno_rise_set.rs` | Eight location/date checks. USNO's apparent upper-limb, refraction-based events intentionally differ from the app's geometric disc-center Hindu rising; the test checks the direction and a 1–8 minute range of the offset. |
| [PySwissEph](https://github.com/astrorigin/pyswisseph) 2.10.3.2 / Swiss Ephemeris 2.10.03 | London, Sydney, San Francisco and Delhi, 1900–2024; 11 house systems; tropical, Lahiri, True Pushya and KP | `crates/jyotish-ephemeris/tests/house_reference.rs` and its `fixtures/` | 176 cases, each with 12 cusps and four angles, plus Placidus/Koch polar error checks. This is a cross-language wrapper comparison using the **same Swiss Ephemeris engine**, not an independent astronomical reference. |
| [PyJHora PVR worked examples](https://github.com/naturalstupid/PyJHora/blob/main/src/jhora/tests/pvr_tests.py) | Charts 6, 11 and 12: BAV, SAV, trikona reduction and pindas, alternate Virgo weight | `crates/jyotish-core/tests/pvr_ashtakavarga_reference.rs` | Published sign-level examples; the source transcribes PVR examples and is not a separate critical edition. |
| PyJHora PVR worked examples | Vimshottari examples 52, 53 and 55, births 1954, 1963 and 1972, Lahiri, Moon starting point | `crates/jyotish-chart/tests/pvr_vimshottari_reference.rs` | Birth lords and balances within 10 days. Printed balances are rounded and year/month conventions differ. |
| PyJHora PVR worked examples | 1996 Chennai, Lahiri, KN Rao Chara dasha | `crates/jyotish-chart/tests/pvr_chara_reference.rs` | The 12 sign rulers and durations; timestamps and alternative Chara variants are not checked. |
| PyJHora's transcribed JHora tables | 1996 Chennai, 36 sahamas under both True Pushya and Lahiri | `crates/jyotish-chart/src/sahama.rs` | 72 values checked to 0.02 degrees. Both tables describe one day birth; they do not independently validate all nighttime branches. |

For Horizons, the API request uses `CENTER='500@399'`, `EPHEM_TYPE='OBSERVER'`,
`QUANTITIES='31'`, `TLIST_TYPE='JD'`, and the four Julian Days shown in the
test. Its target identifiers are 10, 301, 499, 199, 599, 299 and 699, in
Sun-to-Saturn order. The USNO fixture values were retrieved for UTC time zone
zero and the precise geographic coordinates shown in the test.

The PySwissEph fixture includes its [generation script](../crates/jyotish-ephemeris/tests/fixtures/generate_house_reference.py).
Install the pinned optional Python dependency in an isolated environment to
regenerate it; Python and network access are not required to run the Rust tests.

Additional coverage still needed includes independent published cusp tables for
more systems and hemispheres, more historical and polar cases, night-birth
sahama examples, alternative ayanamsas and nodes, varga-method variants, and
boundary-sensitive dasha timing examples.
