//! Tajika sahamas — sensitive points found by longitude arithmetic, in the
//! manner of the Hellenistic lots they descend from (Punya is the Lot of
//! Fortune, Vidya the Lot of Spirit): `A − B + C`.
//!
//! Each resolves to a D1 sidereal longitude `[0, 360)`, so higher layers map
//! them into divisional charts like any other body — the same treatment the
//! upagrahas get in [`crate::special_points`], and they share its
//! [`SpecialPoint`] shape so they ride the same path to the UI.
//!
//! The 36 sahamas, their terms, which of them reverse by night, the special
//! cases (Samartha, Karyasiddhi) and the correction all follow JHora's own
//! routine, read from its binary.

use jyotish_core::{Graha, Rashi};
use jyotish_ephemeris::sun_rise_set;

use crate::panchanga::governing_sunrise;
use crate::special_points::{graha_long, norm};
use crate::{Chart, ChartError, SpecialPoint};

/// One term of a sahama formula.
#[derive(Clone, Copy)]
enum Term {
    Body(Graha),
    Lagna,
    /// An equal-house cusp: the lagna plus this many degrees.
    Cusp(f64),
    /// A fixed longitude.
    Fixed(f64),
    /// The lord of the nth house (1–12) from the lagna sign.
    HouseLord(usize),
    /// An earlier sahama, by index.
    Sahama(usize),
}

/// One sahama: `a − b + c`; `a` and `b` swap for a night chart when
/// `reverse_at_night`.
struct Sahama {
    name: &'static str,
    a: Term,
    b: Term,
    c: Term,
    reverse_at_night: bool,
}

const fn s(name: &'static str, a: Term, b: Term, c: Term, reverse_at_night: bool) -> Sahama {
    Sahama { name, a, b, c, reverse_at_night }
}

use Graha::*;
use Term::{Body as B, Cusp, Fixed, HouseLord, Lagna as L, Sahama as Sh};

/// JHora's 36 sahamas, in its order. Samartha (6) and Karyasiddhi (24) have
/// special cases in [`sahamas`].
const SAHAMAS: [Sahama; 36] = [
    s("Punya Sahama", B(Moon), B(Sun), L, true),
    s("Vidya Sahama", B(Sun), B(Moon), L, true),
    s("Yasas Sahama", B(Jupiter), Sh(0), L, true),
    s("Mitra Sahama", B(Jupiter), Sh(0), B(Venus), true),
    s("Mahatmya Sahama", Sh(0), B(Mars), L, true),
    s("Asha Sahama", B(Saturn), B(Mars), L, true),
    s("Samartha Sahama", B(Mars), HouseLord(1), L, true),
    s("Bhratru Sahama", B(Jupiter), B(Saturn), L, false),
    s("Gaurava Sahama", B(Jupiter), B(Moon), B(Sun), true),
    s("Pitru Sahama", B(Saturn), B(Sun), L, true),
    s("Rajya Sahama", B(Saturn), B(Sun), L, true),
    s("Matru Sahama", B(Moon), B(Venus), L, true),
    s("Putra Sahama", B(Jupiter), B(Moon), L, true),
    s("Jeeva Sahama", B(Saturn), B(Jupiter), L, true),
    s("Karma Sahama", B(Mars), B(Mercury), L, true),
    s("Roga Sahama", L, B(Moon), L, false),
    s("Kali Sahama", B(Jupiter), B(Mars), L, true),
    s("Sastra Sahama", B(Jupiter), B(Saturn), B(Mercury), true),
    s("Bandhu Sahama", B(Mercury), B(Moon), L, true),
    s("Mrityu Sahama", Cusp(210.0), B(Moon), L, false),
    s("Paradesa Sahama", Cusp(240.0), HouseLord(9), L, false),
    s("Artha Sahama", Cusp(30.0), HouseLord(2), L, false),
    s("Paradara Sahama", B(Venus), B(Sun), L, true),
    s("Vanik Sahama", B(Moon), B(Mercury), L, true),
    s("Karyasiddhi Sahama", B(Saturn), B(Sun), L, false),
    s("Vivaha Sahama", B(Venus), B(Saturn), L, true),
    s("Santapa Sahama", B(Saturn), B(Moon), Cusp(150.0), true),
    s("Sraddha Sahama", B(Venus), B(Mars), L, true),
    s("Preeti Sahama", Sh(17), Sh(0), L, true),
    s("Jadya Sahama", B(Mars), B(Saturn), B(Mercury), true),
    s("Vyapara Sahama", B(Mars), B(Saturn), L, false),
    s("Satru Sahama", B(Mars), B(Saturn), L, true),
    s("Jalapatana Sahama", Fixed(105.0), B(Saturn), L, true),
    s("Bandhana Sahama", Sh(0), B(Saturn), L, true),
    s("Apamrityu Sahama", Cusp(210.0), B(Mars), L, true),
    s("Labha Sahama", Cusp(300.0), HouseLord(11), L, false),
];

/// Was the chart cast between sunrise and sunset? Tajika reckons day and night
/// from the horizon, not the civil clock.
///
/// Uses the same convention as the kaala-vela upagrahas: the governing sunrise
/// (the previous day's for a pre-dawn birth) and the sunset that follows it. A
/// circumpolar day with no sunrise or sunset falls back to day reckoning, which
/// keeps the function total at the cost of being arbitrary above the Arctic
/// circle — the same trade the upagrahas already make.
pub fn is_day_birth(chart: &Chart, latitude: f64, longitude: f64) -> Result<bool, ChartError> {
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

/// `a − b + c` with the Tajika correction: add one rasi unless the lagna lies
/// on the zodiacal arc from `b` to `a`. JHora applies it to every sahama.
fn compute(a: f64, b: f64, c: f64, lagna: f64) -> f64 {
    let (a, b, lagna) = (norm(a), norm(b), norm(lagna));
    let on_arc = if a > b { b <= lagna && lagna <= a } else { lagna >= b || lagna <= a };
    norm(a - b + c + if on_arc { 0.0 } else { 30.0 })
}

/// Compute the 36 sahamas for a cast chart, as D1 sidereal longitudes.
pub fn sahamas(chart: &Chart, latitude: f64, longitude: f64) -> Result<Vec<SpecialPoint>, ChartError> {
    let day = is_day_birth(chart, latitude, longitude)?;
    let lagna = chart.lagna.longitude;
    let lagna_sign = Rashi::from_longitude(lagna);
    let lord_of_sign = |sign: Rashi| graha_long(chart, sign.lord());
    let mut out: Vec<f64> = Vec::with_capacity(SAHAMAS.len());
    for (i, def) in SAHAMAS.iter().enumerate() {
        let term = |t: Term, out: &[f64]| match t {
            Term::Body(g) => graha_long(chart, g),
            Term::Lagna => lagna,
            Term::Cusp(d) => norm(lagna + d),
            Term::Fixed(d) => d,
            Term::HouseLord(h) => lord_of_sign(Rashi::ALL[(lagna_sign.index() + h - 1) % 12]),
            Term::Sahama(j) => out[j],
        };
        let (mut a, mut b, mut c) = (term(def.a, &out), term(def.b, &out), term(def.c, &out));
        match i {
            // Samartha: Jupiter − Mars when Mars itself rules the lagna.
            6 if lagna_sign.lord() == Mars => {
                a = graha_long(chart, Jupiter);
                b = graha_long(chart, Mars);
            }
            // Karyasiddhi: Saturn − Sun + the Sun's dispositor by day; Saturn −
            // Moon + the Moon's dispositor by night.
            24 => {
                let lum = if day { Sun } else { Moon };
                b = graha_long(chart, lum);
                c = lord_of_sign(Rashi::from_longitude(b));
            }
            _ => {}
        }
        if !day && def.reverse_at_night && i != 24 {
            std::mem::swap(&mut a, &mut b);
        }
        out.push(compute(a, b, c, lagna));
    }
    Ok(SAHAMAS.iter().zip(out).map(|(def, longitude)| SpecialPoint { name: def.name, longitude }).collect())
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
            ..Settings::default()
        }
    }

    /// The worked example: Sun 95°30′, Moon 145°12′, Lagna 15°30′ (Aries), by
    /// day. The lagna is off the Sun→Moon arc, so Punya gains a rasi (JHora
    /// applies the correction to Punya too); Vidya's lagna is on the Moon→Sun
    /// arc (it wraps through 0°), so it doesn't.
    #[test]
    fn correction_follows_the_arc_rule() {
        let (sun, moon, asc) = (95.5, 145.2, 15.5);
        assert!((compute(moon, sun, asc, asc) - 95.2).abs() < 1e-9);
        assert!((compute(sun, moon, asc, asc) - 325.8).abs() < 1e-9);
        // Lagna between b and a: no correction.
        assert!((compute(150.0, 100.0, 120.0, 120.0) - 170.0).abs() < 1e-9);
        // a < b, lagna on the wrapped arc b→a: no correction.
        assert!((compute(10.0, 300.0, 350.0, 350.0) - 60.0).abs() < 1e-9);
        // a < b, lagna off it: + one rasi.
        assert!((compute(10.0, 300.0, 200.0, 200.0) - 300.0).abs() < 1e-9);
    }

    /// Recompute Punya, Vidya and Karyasiddhi from the chart's own bodies, so
    /// the day/night branches are checked end to end through the ephemeris.
    fn check(bd: &BirthData, lat: f64, lon: f64, expect_day: bool) {
        let _g = SIDEREAL_TEST_LOCK.lock().unwrap();
        let chart = cast_chart(bd, jhora_settings()).unwrap();
        assert_eq!(is_day_birth(&chart, lat, lon).unwrap(), expect_day, "day/night reckoning");

        let sun = graha_long(&chart, Graha::Sun);
        let moon = graha_long(&chart, Graha::Moon);
        let asc = chart.lagna.longitude;
        let pts = sahamas(&chart, lat, lon).unwrap();
        assert_eq!(pts.len(), 36);
        let (a, b) = if expect_day { (moon, sun) } else { (sun, moon) };
        assert!((pts[0].longitude - compute(a, b, asc, asc)).abs() < 1e-9, "Punya");
        assert!((pts[1].longitude - compute(b, a, asc, asc)).abs() < 1e-9, "Vidya");
        // Karyasiddhi: Saturn − luminary + the luminary's dispositor, unswapped.
        let lum = if expect_day { sun } else { moon };
        let disp = graha_long(&chart, Rashi::from_longitude(lum).lord());
        let sat = graha_long(&chart, Graha::Saturn);
        assert!((pts[24].longitude - compute(sat, lum, disp, asc)).abs() < 1e-9, "Karyasiddhi");
        for p in &pts {
            assert!((0.0..360.0).contains(&p.longitude), "{}", p.name);
        }
    }

    /// Oxford, 2000-09-23 01:15:10 +1:00 — a pre-dawn birth, so night.
    #[test]
    fn oxford_is_a_night_birth() {
        let bd = BirthData {
            year: 2000,
            month: 9,
            day: 23,
            hour: 1,
            minute: 15,
            second: 10,
            zone: Zone::FixedMinutes(60),
            latitude: 51.75,
            longitude: -1.25,
        };
        check(&bd, 51.75, -1.25, false);
    }

    /// Swindon, 2000-09-10 15:25:28 +1:00 — mid-afternoon, so day.
    #[test]
    fn swindon_is_a_day_birth() {
        let bd = BirthData {
            year: 2000,
            month: 9,
            day: 10,
            hour: 15,
            minute: 25,
            second: 28,
            zone: Zone::FixedMinutes(60),
            latitude: 51.5167,
            longitude: -1.7833,
        };
        check(&bd, 51.5167, -1.7833, true);
    }
}
