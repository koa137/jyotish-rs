//! Tajika sahamas — sensitive points found by longitude arithmetic on two
//! bodies and the lagna, in the manner of the Hellenistic lots they descend
//! from (Punya is the Lot of Fortune, Vidya the Lot of Spirit).
//!
//! Each resolves to a D1 sidereal longitude `[0, 360)`, so higher layers map
//! them into divisional charts like any other body — the same treatment the
//! upagrahas get in [`crate::special_points`], and they share its
//! [`SpecialPoint`] shape so they ride the same path to the UI.
//!
//! Only Punya and Vidya are implemented; the classical set runs to ~36, and
//! [`Sahama`] is shaped to take the rest without changing the machinery.

use jyotish_core::Graha;
use jyotish_ephemeris::sun_rise_set;

use crate::panchanga::governing_sunrise;
use crate::special_points::{graha_long, norm};
use crate::{Chart, ChartError, SpecialPoint};

/// One sahama's definition: `a - b + lagna` by day, with the two bodies
/// swapped by night when `reverse_at_night` is set.
struct Sahama {
    name: &'static str,
    /// The body added by day.
    a: Graha,
    /// The body subtracted by day.
    b: Graha,
    /// Swap `a` and `b` for a night birth. True for most sahamas, but a few
    /// classical ones are reckoned the same way around the clock.
    reverse_at_night: bool,
    /// Apply the Tajika correction: if the result falls short of the lagna,
    /// add one rasi. Punya is the standard exception — see [`sahamas`].
    correct_below_lagna: bool,
}

/// The two implemented sahamas. Punya and Vidya are exact mirrors, so Punya by
/// day equals Vidya by night and vice versa.
const SAHAMAS: [Sahama; 2] = [
    Sahama {
        name: "Punya Sahama",
        a: Graha::Moon,
        b: Graha::Sun,
        reverse_at_night: true,
        // The classical exemption from the "add a rasi" rule.
        correct_below_lagna: false,
    },
    Sahama {
        name: "Vidya Sahama",
        a: Graha::Sun,
        b: Graha::Moon,
        reverse_at_night: true,
        correct_below_lagna: true,
    },
];

/// Was the chart cast between sunrise and sunset? Tajika reckons day and night
/// from the horizon, not the civil clock.
///
/// Uses the same convention as the kaala-vela upagrahas: the governing sunrise
/// (the previous day's for a pre-dawn birth) and the sunset that follows it. A
/// circumpolar day with no sunrise or sunset falls back to day reckoning, which
/// keeps the function total at the cost of being arbitrary above the Arctic
/// circle — the same trade the upagrahas already make.
fn is_day_birth(chart: &Chart, latitude: f64, longitude: f64) -> Result<bool, ChartError> {
    let s = chart.settings;
    let jd = chart.jd_ut;
    let Some(sunrise) = governing_sunrise(jd, latitude, longitude, s)? else {
        return Ok(true);
    };
    Ok(match sun_rise_set(sunrise, latitude, longitude, s)?.sunset {
        Some(sunset) => jd <= sunset,
        None => true,
    })
}

/// Resolve one sahama to a longitude.
fn compute(def: &Sahama, a: f64, b: f64, lagna: f64, day: bool) -> f64 {
    let (a, b) = if day || !def.reverse_at_night { (a, b) } else { (b, a) };
    let raw = norm(a - b + lagna);
    // The Tajika correction is a comparison of raw longitudes, so both sides
    // must be normalized the same way before it is applied.
    if def.correct_below_lagna && raw < norm(lagna) {
        norm(raw + 30.0)
    } else {
        raw
    }
}

/// Compute the sahamas for a cast chart, as D1 sidereal longitudes.
///
/// Punya (merit, fortune) is `Moon - Sun + Lagna` by day and the reverse by
/// night; Vidya (learning) is the mirror of it. Vidya takes the Tajika
/// correction — add one rasi when the result falls short of the lagna — and
/// Punya, by the classical exemption, does not.
///
/// The correction and its exemption are the part of this worth checking against
/// a reference: sources state the rule inconsistently, and JHora/PyJHora are
/// the arbiter this codebase uses elsewhere. The formulas themselves are not in
/// doubt — they agree with the Hellenistic Lots of Fortune and Spirit.
pub fn sahamas(
    chart: &Chart,
    latitude: f64,
    longitude: f64,
) -> Result<Vec<SpecialPoint>, ChartError> {
    let day = is_day_birth(chart, latitude, longitude)?;
    let lagna = chart.lagna.longitude;
    Ok(SAHAMAS
        .iter()
        .map(|def| SpecialPoint {
            name: def.name,
            longitude: compute(
                def,
                graha_long(chart, def.a),
                graha_long(chart, def.b),
                lagna,
                day,
            ),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{cast_chart, BirthData, Zone, SIDEREAL_TEST_LOCK};
    use jyotish_core::Ayanamsa;
    use jyotish_ephemeris::{NodeModel, Settings, Source};

    /// Match the settings the special-points reference charts use.
    fn jhora_settings() -> Settings {
        Settings {
            ayanamsa: Ayanamsa::PushyaPaksha,
            nakshatra_ayanamsa: None,
            node: NodeModel::True,
            source: Source::Moshier,
        }
    }

    fn punya() -> &'static Sahama {
        &SAHAMAS[0]
    }

    fn vidya() -> &'static Sahama {
        &SAHAMAS[1]
    }

    /// The worked example: Sun 95°30′, Moon 145°12′, Lagna 15°30′ (Aries), by
    /// day. Punya lands in Gemini, Vidya in Aquarius.
    #[test]
    fn worked_example_by_day() {
        let (sun, moon, asc) = (95.5, 145.2, 15.5);
        assert!((compute(punya(), moon, sun, asc, true) - 65.2).abs() < 1e-9);
        assert!((compute(vidya(), sun, moon, asc, true) - 325.8).abs() < 1e-9);
    }

    /// Night reverses the two bodies, so Punya by night is Vidya's day value
    /// and vice versa — before Vidya's correction is applied.
    #[test]
    fn night_mirrors_day() {
        let (sun, moon, asc) = (95.5, 145.2, 15.5);
        assert!((compute(punya(), moon, sun, asc, false) - 325.8).abs() < 1e-9);
        // Vidya by night computes Punya's 65.2°, but 65.2 > 15.5 so the
        // correction leaves it alone.
        assert!((compute(vidya(), sun, moon, asc, false) - 65.2).abs() < 1e-9);
    }

    /// Punya + Vidya == 2 x Lagna (mod 360) whenever the correction does not
    /// fire — a property that catches a flipped subtraction or a swapped
    /// day/night branch.
    #[test]
    fn uncorrected_pair_sums_to_twice_the_lagna() {
        let (sun, moon, asc) = (95.5, 145.2, 15.5);
        for day in [true, false] {
            let p = compute(punya(), moon, sun, asc, day);
            let v = compute(vidya(), sun, moon, asc, day);
            assert!(((p + v).rem_euclid(360.0) - (2.0 * asc).rem_euclid(360.0)).abs() < 1e-9);
        }
    }

    /// The correction fires only for Vidya, and only below the lagna.
    #[test]
    fn correction_applies_to_vidya_only() {
        // Sun == Moon puts both sahamas exactly on the lagna; nudge the Moon
        // ahead so Vidya lands just under it and Punya just over.
        let (sun, moon, asc) = (100.0, 101.0, 200.0);
        assert!((compute(punya(), moon, sun, asc, true) - 201.0).abs() < 1e-9);
        // Vidya's raw value is 199°, one degree short of the lagna, so it
        // gains a rasi; Punya in the same position would not.
        assert!((compute(vidya(), sun, moon, asc, true) - 229.0).abs() < 1e-9);
        assert!((compute(punya(), sun, moon, asc, true) - 199.0).abs() < 1e-9);
    }

    /// Assert the day/night branch against the chart's own Sun, Moon and lagna,
    /// so the formula is checked end to end through the real ephemeris.
    fn check(bd: &BirthData, lat: f64, lon: f64, expect_day: bool) {
        let _g = SIDEREAL_TEST_LOCK.lock().unwrap();
        let chart = cast_chart(bd, jhora_settings()).unwrap();
        assert_eq!(
            is_day_birth(&chart, lat, lon).unwrap(),
            expect_day,
            "day/night reckoning"
        );

        let sun = graha_long(&chart, Graha::Sun);
        let moon = graha_long(&chart, Graha::Moon);
        let asc = chart.lagna.longitude;
        let pts = sahamas(&chart, lat, lon).unwrap();
        assert_eq!(pts.len(), 2);

        // By day Punya is Moon - Sun + Lagna; by night the bodies swap.
        let want_punya = if expect_day {
            norm(moon - sun + asc)
        } else {
            norm(sun - moon + asc)
        };
        assert!((pts[0].longitude - want_punya).abs() < 1e-9, "Punya Sahama");

        let raw_vidya = if expect_day {
            norm(sun - moon + asc)
        } else {
            norm(moon - sun + asc)
        };
        let want_vidya = if raw_vidya < norm(asc) { norm(raw_vidya + 30.0) } else { raw_vidya };
        assert!((pts[1].longitude - want_vidya).abs() < 1e-9, "Vidya Sahama");
    }

    /// Oxford, 2000-09-23 01:15:10 +1:00 — a pre-dawn birth, so night.
    #[test]
    fn oxford_is_a_night_birth() {
        let bd = BirthData {
            year: 2000, month: 9, day: 23, hour: 1, minute: 15, second: 10,
            zone: Zone::FixedMinutes(60), latitude: 51.75, longitude: -1.25,
        };
        check(&bd, 51.75, -1.25, false);
    }

    /// Swindon, 2000-09-10 15:25:28 +1:00 — mid-afternoon, so day.
    #[test]
    fn swindon_is_a_day_birth() {
        let bd = BirthData {
            year: 2000, month: 9, day: 10, hour: 15, minute: 25, second: 28,
            zone: Zone::FixedMinutes(60), latitude: 51.5167, longitude: -1.7833,
        };
        check(&bd, 51.5167, -1.7833, true);
    }
}
