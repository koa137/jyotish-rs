//! Verification against worked examples from
//! *Vedic Astrology: An Integrated Approach* (VAIA) by P. V. R. Narasimha Rao —
//! the author of Jagannatha Hora. The book uses **Chitrapaksha/Lahiri**
//! ayanamsa (VAIA §1.3.13), which is our default.
//!
//! Each anchor cites a passage that ties a precise instant (date, time, IST =
//! UTC+5:30) to a sidereal longitude. Planets depend only on the UT instant,
//! so no birthplace coordinates are needed. Tolerance is 3 arcminutes (0.05°);
//! the book states positions to the arcminute.

use jyotish_core::Graha;
use jyotish_ephemeris::{graha_position, julian_day_ut, Settings};

/// Tolerance: 3 arcminutes in degrees.
const TOL_DEG: f64 = 3.0 / 60.0;

/// Convert an IST (UTC+5:30) civil instant to a Julian Day (UT), handling
/// roll-over into the previous day when the local time is before 05:30.
fn ist_to_jd_ut(y: i32, mo: u32, d: u32, h: i32, mi: i32, s: f64) -> f64 {
    let ut_hours = h as f64 + mi as f64 / 60.0 + s / 3600.0 - 5.5;
    julian_day_ut(y, mo, d, 0, 0, 0.0) + ut_hours / 24.0
}

/// Signed smallest angular difference a - b, in degrees, within (-180, 180].
fn angle_diff(a: f64, b: f64) -> f64 {
    let mut d = (a - b) % 360.0;
    if d > 180.0 {
        d -= 360.0;
    } else if d <= -180.0 {
        d += 360.0;
    }
    d
}

fn assert_longitude(jd: f64, graha: Graha, expected_sidereal_deg: f64, ctx: &str) {
    let p = graha_position(jd, graha, Settings::default()).unwrap();
    let diff = angle_diff(p.longitude, expected_sidereal_deg).abs();
    assert!(
        diff <= TOL_DEG,
        "{ctx}: {graha} at {:.4}°, expected {:.4}° (diff {:.4}° > tol {:.4}°)",
        p.longitude,
        expected_sidereal_deg,
        diff,
        TOL_DEG
    );
}

/// VAIA §1.3.8.2: "Sun-Moon conjunction took place at 0°23' in Taurus on
/// May 15, 1999 at 5:35:32 pm (IST)". At a conjunction, both luminaries share
/// that sidereal longitude. 0°23' Taurus = 30 + 23/60 = 30.3833°.
#[test]
fn new_moon_1999_05_15_luminaries_at_taurus_0_23() {
    let jd = ist_to_jd_ut(1999, 5, 15, 17, 35, 32.0);
    let expected = 30.0 + 23.0 / 60.0;
    assert_longitude(jd, Graha::Sun, expected, "New Moon 1999-05-15 Sun");
    assert_longitude(jd, Graha::Moon, expected, "New Moon 1999-05-15 Moon");
}

/// VAIA §1.3.8.2: "...again at 28°29' in Taurus on June 14, 1999 at 12:33:27
/// am (IST)". 28°29' Taurus = 30 + 28 + 29/60 = 58.4833°.
#[test]
fn new_moon_1999_06_14_luminaries_at_taurus_28_29() {
    let jd = ist_to_jd_ut(1999, 6, 14, 0, 33, 27.0);
    let expected = 30.0 + 28.0 + 29.0 / 60.0;
    assert_longitude(jd, Graha::Sun, expected, "New Moon 1999-06-14 Sun");
    assert_longitude(jd, Graha::Moon, expected, "New Moon 1999-06-14 Moon");
}

/// VAIA §3 (Transit Analysis): "Mercury entered Gemini at 3:06 pm (IST) on
/// May 26, 2000. At that time, Moon was at 10°29' in Aquarius."
///
/// At 15:06:00 exactly, Mercury sits ~1 arcminute shy of the Gemini cusp
/// (60°) and crosses seconds later — consistent with the book's minute-rounded
/// ingress time. The Moon anchor (10°29' Aquarius = 310.4833°) is exact.
#[test]
fn mercury_ingress_and_moon_2000_05_26() {
    let jd = ist_to_jd_ut(2000, 5, 26, 15, 6, 0.0);
    assert_longitude(jd, Graha::Mercury, 60.0, "Mercury ingress 2000-05-26");
    let moon_expected = 300.0 + 10.0 + 29.0 / 60.0;
    assert_longitude(jd, Graha::Moon, moon_expected, "Moon 2000-05-26");
}
