//! Tajika sahamas — sensitive points found by longitude arithmetic on two
//! bodies and the lagna, in the manner of the Hellenistic lots they descend
//! from (Punya is the Lot of Fortune, Vidya the Lot of Spirit).
//!
//! Each resolves to a D1 sidereal longitude `[0, 360)`, so higher layers map
//! them into divisional charts like any other body — the same treatment the
//! upagrahas get in [`crate::special_points`], and they share its
//! [`SpecialPoint`] shape so they ride the same path to the UI.
//!
//! The 36 PyJHora/JHora-style sahamas are calculated using the classical
//! sign lords and the correction convention identified for each formula.
//! Reference: <https://github.com/naturalstupid/PyJHora/blob/main/src/jhora/horoscope/transit/saham.py>.
//! Variants exist; the Chennai JHora comparison below tests one convention and
//! is not a universal validation of every day/night rule.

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
}

/// Punya and Vidya use reversed operand order, including at night.
const SAHAMAS: [Sahama; 2] = [
    Sahama {
        name: "Punya Sahama",
        a: Graha::Moon,
        b: Graha::Sun,
        reverse_at_night: true,
    },
    Sahama {
        name: "Vidya Sahama",
        a: Graha::Sun,
        b: Graha::Moon,
        reverse_at_night: true,
    },
];

/// Was the chart cast between sunrise and sunset? Tajika reckons day and night
/// from the horizon, not the civil clock.
///
/// Uses the same convention as the kaala-vela upagrahas: the governing sunrise
/// (the previous day's for a pre-dawn birth) and the sunset that follows it. A
/// Return `None` when the horizon events needed for the convention are absent.
fn is_day_birth(chart: &Chart, latitude: f64, longitude: f64) -> Result<Option<bool>, ChartError> {
    let s = chart.settings;
    let jd = chart.jd_ut;
    let Some(sunrise) = governing_sunrise(jd, latitude, longitude, s)? else {
        return Ok(None);
    };
    Ok(match sun_rise_set(sunrise, latitude, longitude, s)?.sunset {
        Some(sunset) if sunset - sunrise <= 1.5 => Some(jd <= sunset),
        _ => None,
    })
}

/// Resolve one sahama to a longitude.
fn compute(def: &Sahama, a: f64, b: f64, lagna: f64, day: bool) -> f64 {
    corrected(a, b, lagna, day || !def.reverse_at_night)
}

fn corrected(a: f64, b: f64, anchor: f64, forward: bool) -> f64 {
    corrected_with_reference(a, b, anchor, anchor, forward)
}

fn corrected_with_reference(a: f64, b: f64, anchor: f64, reference: f64, forward: bool) -> f64 {
    let (a, b) = if forward { (a, b) } else { (b, a) };
    let raw = norm(a - b + anchor);
    // PyJHora/JHora convention: add 30 degrees unless lagna lies on the
    // zodiacal arc from B to A. Compare wrapped distances so the rule works
    // across Aries; a comparison of result and lagna is not equivalent.
    if norm(reference - b) > norm(a - b) {
        norm(raw + 30.0)
    } else {
        raw
    }
}

/// Compute the sahamas for a cast chart, as D1 sidereal longitudes.
///
/// Punya (merit, fortune) is `Moon - Sun + Lagna` by day and the reverse by
/// night; Vidya (learning) is the mirror of it. Both use the PyJHora/JHora
/// arc-based Tajika correction; other conventions may differ.
pub fn sahamas(
    chart: &Chart,
    latitude: f64,
    longitude: f64,
) -> Result<Vec<SpecialPoint>, ChartError> {
    let Some(day) = is_day_birth(chart, latitude, longitude)? else { return Ok(Vec::new()); };
    let lagna = chart.lagna.longitude;
    let mut points: Vec<SpecialPoint> = SAHAMAS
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
        .collect();
    let punya = points[0].longitude;
    let sun = graha_long(chart, Graha::Sun);
    let moon = graha_long(chart, Graha::Moon);
    let mars = graha_long(chart, Graha::Mars);
    let mercury = graha_long(chart, Graha::Mercury);
    let jupiter = graha_long(chart, Graha::Jupiter);
    let venus = graha_long(chart, Graha::Venus);
    let saturn = graha_long(chart, Graha::Saturn);
    // PyJHora's Mitra formula uses Venus as both the third operand and
    // correction reference. The others below use the ascendant.
    let others = [
        ("Yasas Sahama", jupiter, punya, lagna, day),
        ("Mitra Sahama", jupiter, punya, venus, day),
        ("Mahatmaya Sahama", punya, mars, lagna, day),
        ("Asha Sahama", saturn, mars, lagna, day),
        ("Bhratri Sahama", jupiter, saturn, lagna, true),
        ("Matri Sahama", moon, venus, lagna, day),
        ("Putra Sahama", jupiter, moon, lagna, day),
        ("Jiva Sahama", saturn, jupiter, lagna, day),
        ("Karma Sahama", mars, mercury, lagna, day),
    ];
    points.extend(others.into_iter().map(|(name, a, b, anchor, forward)| SpecialPoint {
        name, longitude: corrected(a, b, anchor, forward),
    }));
    let lord_of = |longitude: f64| graha_long(chart, jyotish_core::Rashi::from_longitude(longitude).lord());
    let asc_lord = chart.lagna.rashi.lord();
    let (sam_a, sam_b, sam_forward) = if asc_lord == Graha::Mars {
        (mars, jupiter, !day)
    } else { (mars, graha_long(chart, asc_lord), day) };
    let sastra = corrected_with_reference(jupiter, saturn, mercury, lagna, day);
    let luminary = if day { sun } else { moon };
    let extras = [
        ("Samartha Sahama", corrected(sam_a, sam_b, lagna, sam_forward)),
        ("Gaurava Sahama", corrected(sun, moon, jupiter, day)),
        ("Pitri Sahama", corrected(saturn, sun, lagna, day)),
        ("Rajya Sahama", corrected(saturn, sun, lagna, day)),
        ("Roga Sahama", norm(2.0 * lagna - moon)),
        ("Kali Sahama", corrected(jupiter, mars, lagna, day)),
        ("Sastra Sahama", sastra),
        ("Bandhu Sahama", corrected(mercury, moon, lagna, day)),
        ("Mrityu Sahama", corrected(lagna + 210.0, moon, lagna, true)),
        ("Paradesa Sahama", corrected(lagna + 240.0, lord_of(lagna + 240.0), lagna, true)),
        ("Artha Sahama", corrected(lagna + 30.0, lord_of(lagna + 30.0), lagna, true)),
        ("Paradara Sahama", corrected(venus, sun, lagna, day)),
        ("Vanika Sahama", corrected(moon, mercury, lagna, day)),
        ("Karyasiddhi Sahama", corrected_with_reference(saturn, luminary, lord_of(luminary), lagna, true)),
        ("Vivaha Sahama", corrected(venus, saturn, lagna, day)),
        ("Santapa Sahama", corrected_with_reference(saturn, moon, lagna + 150.0, lagna, day)),
        ("Sraddha Sahama", corrected(venus, mars, lagna, day)),
        ("Preethi Sahama", corrected(sastra, punya, lagna, day)),
        ("Jadya Sahama", corrected(mars, saturn, mercury, day)),
        ("Vyapara Sahama", corrected(mars, saturn, lagna, true)),
        ("Satru Sahama", corrected(mars, saturn, lagna, day)),
        ("Jalapatana Sahama", corrected(105.0, saturn, lagna, day)),
        ("Bandhana Sahama", corrected(punya, saturn, lagna, day)),
        ("Apamrityu Sahama", corrected(lagna + 210.0, mars, lagna, day)),
        ("Labha Sahama", corrected(lagna + 300.0, lord_of(lagna + 300.0), lagna, true)),
    ];
    points.extend(extras.into_iter().map(|(name, longitude)| SpecialPoint { name, longitude }));
    Ok(points)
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

    #[test]
    fn matches_jhora_chennai_sahamas() {
        let _g = SIDEREAL_TEST_LOCK.lock().unwrap();
        let bd = BirthData { year: 1996, month: 12, day: 7, hour: 10, minute: 34, second: 0,
            zone: Zone::FixedMinutes(330), latitude: 13.03862, longitude: 80.261818 };
        let chart = cast_chart(&bd, jhora_settings()).unwrap();
        let points = sahamas(&chart, bd.latitude, bd.longitude).unwrap();
        // JHora values transcribed in PyJHora pvr_tests.saham_new_tests:
        // Punya 8°58'23.54" Sagittarius, Vidya 8°11'05.24" Aries.
        let deg = |sign: f64, d: f64, m: f64, s: f64| sign * 30.0 + d + m / 60.0 + s / 3600.0;
        let expected = [
            ("Punya Sahama", deg(8., 8., 58., 23.54)), ("Vidya Sahama", deg(0., 8., 11., 5.24)),
            ("Yasas Sahama", deg(11., 11., 34., 8.31)), ("Mitra Sahama", deg(8., 12., 50., 32.07)),
            ("Mahatmaya Sahama", deg(2., 5., 52., 38.36)), ("Asha Sahama", deg(4., 4., 50., 47.49)),
            ("Bhratri Sahama", deg(8., 12., 35., 59.18)), ("Matri Sahama", deg(9., 6., 49., 16.87)),
            ("Putra Sahama", deg(1., 12., 26., 51.21)), ("Jiva Sahama", deg(0., 4., 33., 29.60)),
            ("Karma Sahama", deg(6., 9., 10., 56.26)),
            ("Samartha Sahama", deg(4., 12., 18., 41.28)), ("Gaurava Sahama", deg(11., 11., 34., 8.31)),
            ("Pitri Sahama", deg(1., 8., 49., 15.57)), ("Rajya Sahama", deg(1., 8., 49., 15.57)),
            ("Roga Sahama", deg(1., 9., 3., 48.14)), ("Kali Sahama", deg(2., 23., 52., 2.28)),
            ("Sastra Sahama", deg(7., 0., 5., 32.48)), ("Bandhu Sahama", deg(0., 26., 33., 21.44)),
            ("Mrityu Sahama", deg(8., 9., 3., 48.14)), ("Paradesa Sahama", deg(7., 6., 5., 11.09)),
            ("Artha Sahama", deg(9., 9., 12., 56.11)), ("Paradara Sahama", deg(8., 25., 43., 51.05)),
            ("Vanika Sahama", deg(7., 20., 36., 7.33)), ("Karyasiddhi Sahama", deg(8., 11., 55., 0.74)),
            ("Vivaha Sahama", deg(6., 10., 29., 19.87)), ("Santapa Sahama", deg(7., 23., 25., 36.42)),
            ("Sraddha Sahama", deg(0., 21., 45., 22.98)), ("Preethi Sahama", deg(8., 14., 41., 53.33)),
            ("Jadya Sahama", deg(2., 29., 48., 14.58)), ("Vyapara Sahama", deg(4., 12., 18., 41.28)),
            ("Satru Sahama", deg(4., 12., 18., 41.28)), ("Jalapatana Sahama", deg(3., 0., 38., 11.72)),
            ("Bandhana Sahama", deg(7., 24., 36., 35.26)), ("Apamrityu Sahama", deg(9., 20., 28., 59.21)),
            ("Labha Sahama", deg(1., 20., 28., 59.21)),
        ];
        for (name, want) in expected {
            let point = points.iter().find(|p| p.name == name).unwrap();
            let delta = (point.longitude - want + 180.0).rem_euclid(360.0) - 180.0;
            assert!(delta.abs() < 0.02, "{}: got {}, expected {}", point.name, point.longitude, want);
        }
    }

    #[test]
    fn matches_jhora_chennai_sahamas_with_lahiri() {
        // Separate JHora Lahiri reference from PyJHora pvr_tests.saham_new_tests;
        // this exercises the zodiac convention independently of the Pushya set.
        let _g = SIDEREAL_TEST_LOCK.lock().unwrap();
        let bd = BirthData { year: 1996, month: 12, day: 7, hour: 10, minute: 34, second: 0,
            zone: Zone::FixedMinutes(330), latitude: 13.03862, longitude: 80.261818 };
        let mut settings = jhora_settings();
        settings.ayanamsa = Ayanamsa::Lahiri;
        let chart = cast_chart(&bd, settings).unwrap();
        let points = sahamas(&chart, bd.latitude, bd.longitude).unwrap();
        let deg = |sign: f64, d: f64, m: f64, s: f64| sign * 30.0 + d + m / 60.0 + s / 3600.0;
        let expected = [
            ("Punya Sahama", deg(8., 7., 50., 17.20)), ("Vidya Sahama", deg(0., 7., 2., 58.91)),
            ("Yasas Sahama", deg(11., 10., 26., 1.98)), ("Mitra Sahama", deg(8., 11., 42., 25.74)),
            ("Mahatmaya Sahama", deg(2., 4., 44., 32.03)), ("Asha Sahama", deg(4., 3., 42., 41.16)),
            ("Samartha Sahama", deg(4., 11., 10., 34.95)), ("Bhratri Sahama", deg(8., 11., 27., 52.85)),
            ("Gaurava Sahama", deg(11., 10., 26., 1.98)), ("Pitri Sahama", deg(1., 7., 41., 9.23)),
            ("Rajya Sahama", deg(1., 7., 41., 9.23)), ("Matri Sahama", deg(9., 5., 41., 10.54)),
            ("Putra Sahama", deg(1., 11., 18., 44.88)), ("Jiva Sahama", deg(0., 3., 25., 23.26)),
            ("Karma Sahama", deg(6., 8., 2., 49.93)), ("Roga Sahama", deg(1., 7., 55., 41.81)),
            ("Kali Sahama", deg(2., 22., 43., 55.95)), ("Sastra Sahama", deg(6., 28., 57., 26.15)),
            ("Bandhu Sahama", deg(0., 25., 25., 15.11)), ("Mrityu Sahama", deg(8., 7., 55., 41.81)),
            ("Paradesa Sahama", deg(7., 4., 57., 4.75)), ("Artha Sahama", deg(9., 8., 4., 49.78)),
            ("Paradara Sahama", deg(8., 24., 35., 44.72)), ("Vanika Sahama", deg(7., 19., 28., 1.00)),
            ("Karyasiddhi Sahama", deg(8., 10., 46., 54.41)), ("Vivaha Sahama", deg(6., 9., 21., 13.54)),
            ("Santapa Sahama", deg(7., 22., 17., 30.09)), ("Sraddha Sahama", deg(0., 20., 37., 16.64)),
            ("Preethi Sahama", deg(8., 13., 33., 47.00)), ("Jadya Sahama", deg(2., 28., 40., 8.25)),
            ("Vyapara Sahama", deg(4., 11., 10., 34.95)), ("Satru Sahama", deg(4., 11., 10., 34.95)),
            ("Jalapatana Sahama", deg(3., 0., 38., 11.72)), ("Bandhana Sahama", deg(7., 23., 28., 28.92)),
            ("Apamrityu Sahama", deg(9., 19., 20., 52.88)), ("Labha Sahama", deg(1., 19., 20., 52.88)),
        ];
        assert_eq!(points.len(), expected.len());
        for (name, want) in expected {
            let point = points.iter().find(|p| p.name == name).unwrap();
            let delta = (point.longitude - want + 180.0).rem_euclid(360.0) - 180.0;
            assert!(delta.abs() < 0.02, "{}: got {}, expected {}", point.name, point.longitude, want);
        }
    }

    #[test]
    fn matches_pvr_chart_66_night_birth_examples() {
        // The first three worked results in PyJHora pvr_tests.saham_tests,
        // Exercise 121 / Chart 66; expected values are rounded to degrees.
        let _g = SIDEREAL_TEST_LOCK.lock().unwrap();
        let bd = BirthData { year: 2000, month: 3, day: 8, hour: 4, minute: 41, second: 0,
            zone: Zone::FixedMinutes(330), latitude: 26.3, longitude: 73.0 + 4.0/60.0 };
        let mut settings = jhora_settings();
        settings.ayanamsa = Ayanamsa::Lahiri;
        let chart = cast_chart(&bd, settings).unwrap();
        assert_eq!(is_day_birth(&chart, bd.latitude, bd.longitude).unwrap(), Some(false));
        let points = sahamas(&chart, bd.latitude, bd.longitude).unwrap();
        for (name, expected) in [("Artha Sahama", 212.0), ("Samartha Sahama", 335.0), ("Vanika Sahama", 247.0)] {
            let actual = points.iter().find(|p| p.name == name).unwrap().longitude;
            let delta = (actual - expected + 180.0).rem_euclid(360.0) - 180.0;
            assert!(delta.abs() < 1.5, "{name}: got {actual}, expected about {expected}");
        }
    }

    /// Test an arc crossing with Sun 95°30′, Moon 145°12′ and Lagna 15°30′.
    #[test]
    fn worked_example_by_day() {
        let (sun, moon, asc) = (95.5, 145.2, 15.5);
        assert!((compute(punya(), moon, sun, asc, true) - 95.2).abs() < 1e-9);
        assert!((compute(vidya(), sun, moon, asc, true) - 325.8).abs() < 1e-9);
    }

    /// Night reverses the two bodies, so Punya by night is Vidya's day value
    /// and vice versa — before Vidya's correction is applied.
    #[test]
    fn night_mirrors_day() {
        let (sun, moon, asc) = (95.5, 145.2, 15.5);
        assert!((compute(punya(), moon, sun, asc, false) - 325.8).abs() < 1e-9);
        // Vidya by night uses the same operands and correction as Punya by day.
        assert!((compute(vidya(), sun, moon, asc, false) - 95.2).abs() < 1e-9);
    }

    /// Punya + Vidya == 2 x Lagna (mod 360) whenever the correction does not
    /// fire — a property that catches a flipped subtraction or a swapped
    /// day/night branch.
    #[test]
    fn correction_respects_arc_wraparound() {
        assert_eq!(compute(punya(), 10.0, 350.0, 0.0, true), 20.0);
        assert_eq!(compute(punya(), 10.0, 350.0, 180.0, true), 230.0);
    }

    /// The correction applies to both sahamas when the ascendant is outside
    /// the zodiacal arc between the two operands.
    #[test]
    fn correction_applies_to_both_sahamas() {
        // The ascendant is outside the short Sun-to-Moon arc, but inside
        // the complementary Moon-to-Sun arc.
        let (sun, moon, asc) = (100.0, 101.0, 200.0);
        assert!((compute(punya(), moon, sun, asc, true) - 231.0).abs() < 1e-9);
        assert!((compute(vidya(), sun, moon, asc, true) - 199.0).abs() < 1e-9);
        assert!((compute(punya(), sun, moon, asc, true) - 199.0).abs() < 1e-9);
    }

    /// Assert the day/night branch against the chart's own Sun, Moon and lagna,
    /// so the formula is checked end to end through the real ephemeris.
    fn check(bd: &BirthData, lat: f64, lon: f64, expect_day: bool) {
        let _g = SIDEREAL_TEST_LOCK.lock().unwrap();
        let chart = cast_chart(bd, jhora_settings()).unwrap();
        assert_eq!(
            is_day_birth(&chart, lat, lon).unwrap(),
            Some(expect_day),
            "day/night reckoning"
        );

        let sun = graha_long(&chart, Graha::Sun);
        let moon = graha_long(&chart, Graha::Moon);
        let asc = chart.lagna.longitude;
        let pts = sahamas(&chart, lat, lon).unwrap();
        assert_eq!(pts.len(), 36);

        // By day Punya is Moon - Sun + Lagna; by night the bodies swap.
        let reference = |a: f64, b: f64| norm(a - b + asc + if norm(asc - b) > norm(a - b) { 30.0 } else { 0.0 });
        let want_punya = if expect_day { reference(moon, sun) } else { reference(sun, moon) };
        assert!((pts[0].longitude - want_punya).abs() < 1e-9, "Punya Sahama");

        let want_vidya = if expect_day { reference(sun, moon) } else { reference(moon, sun) };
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
