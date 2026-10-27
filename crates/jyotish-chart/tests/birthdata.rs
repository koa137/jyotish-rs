//! Tests for the local-time → UT layer and chart assembly.
//!
//! The headline checks route a known instant through `BirthData` and confirm it
//! reproduces the ephemeris results already verified against the VAIA handbook,
//! so the time-zone handling is anchored to trusted positions. The rest cover
//! DST edge cases (gap, ambiguity, summer/winter offset) and validation.

use chrono::{Datelike, Timelike};
use chrono_tz::America::New_York;
use chrono_tz::Asia::Kolkata;
use jyotish_chart::{cast_chart, BirthData, BirthError, Tz, Zone};
use jyotish_core::Graha;
use jyotish_ephemeris::{julian_day_ut, Settings};

fn birth(zone: Zone, y: i32, mo: u32, d: u32, h: u32, mi: u32, s: u32) -> BirthData {
    BirthData {
        year: y,
        month: mo,
        day: d,
        hour: h,
        minute: mi,
        second: s,
        zone,
        latitude: 28.6139,
        longitude: 77.2090,
    }
}

fn graha_longitude(chart: &jyotish_chart::Chart, g: Graha) -> f64 {
    chart.grahas.iter().find(|p| p.graha == g).unwrap().longitude
}

#[test]
fn ist_birthdata_reproduces_verified_mercury_ingress() {
    // VAIA anchor: 2000-05-26 15:06 IST → Mercury at the Gemini cusp (60°),
    // Moon at 10°29' Aquarius (310.483°). Routed through Asia/Kolkata here.
    let b = birth(Zone::Iana(Kolkata), 2000, 5, 26, 15, 6, 0);
    let chart = cast_chart(&b, Settings::default()).unwrap();
    let merc = graha_longitude(&chart, Graha::Mercury);
    let moon = graha_longitude(&chart, Graha::Moon);
    assert!((merc - 60.0).abs() <= 3.0 / 60.0, "Mercury {merc}");
    assert!((moon - (310.0 + 29.0 / 60.0)).abs() <= 3.0 / 60.0, "Moon {moon}");
}

#[test]
fn kolkata_matches_manual_utc_conversion() {
    // Asia/Kolkata is +5:30 with no DST in 2000, so 15:06 IST == 09:36 UT.
    let b = birth(Zone::Iana(Kolkata), 2000, 5, 26, 15, 6, 0);
    let expected = julian_day_ut(2000, 5, 26, 9, 36, 0.0);
    assert!((b.julian_day_ut().unwrap() - expected).abs() < 1e-9);
}

#[test]
fn fixed_offset_equals_named_zone_for_ist() {
    // An explicit +5:30 (330 min) offset must agree with Asia/Kolkata in 2000.
    let named = birth(Zone::Iana(Kolkata), 2000, 5, 26, 15, 6, 0);
    let fixed = birth(Zone::FixedMinutes(330), 2000, 5, 26, 15, 6, 0);
    assert!((named.julian_day_ut().unwrap() - fixed.julian_day_ut().unwrap()).abs() < 1e-9);
}

#[test]
fn astronomical_year_zero_and_offset_crossing_are_proleptic_gregorian() {
    let noon = birth(Zone::FixedMinutes(0), 0, 1, 1, 12, 0, 0);
    assert!((noon.julian_day_ut().unwrap() - 1_721_060.0).abs() < 1e-9);
    // Independent JDNs from the Fliegel-van Flandern Gregorian algorithm,
    // published by the US Naval Observatory: astronomical years -43 and -1000.
    for (year, month, day, jdn) in [(-43, 3, 15, 1_705_428.0), (-1000, 6, 15, 1_355_983.0)] {
        let moment = birth(Zone::FixedMinutes(0), year, month, day, 12, 0, 0);
        assert!((moment.julian_day_ut().unwrap() - jdn).abs() < 1e-9);
    }
    let crossing = birth(Zone::FixedMinutes(120), 1, 1, 1, 1, 0, 0).to_utc().unwrap();
    assert_eq!((crossing.year(), crossing.month(), crossing.day(), crossing.hour()), (0, 12, 31, 23));
}

#[test]
fn new_york_applies_daylight_saving() {
    // Summer: EDT = UTC-4, so 12:00 → 16:00 UTC same day.
    let summer = birth(Zone::Iana(New_York), 2000, 7, 4, 12, 0, 0)
        .to_utc()
        .unwrap();
    assert_eq!((summer.hour(), summer.day()), (16, 4));

    // Winter: EST = UTC-5, so 12:00 → 17:00 UTC same day.
    let winter = birth(Zone::Iana(New_York), 2000, 1, 4, 12, 0, 0)
        .to_utc()
        .unwrap();
    assert_eq!((winter.hour(), winter.day()), (17, 4));
}

#[test]
fn spring_forward_gap_is_rejected() {
    // US DST 2000 began 2000-04-02 02:00 → 03:00; 02:30 never occurred.
    let b = birth(Zone::Iana(New_York), 2000, 4, 2, 2, 30, 0);
    assert_eq!(b.to_utc().unwrap_err(), BirthError::NonexistentLocalTime);
}

#[test]
fn fall_back_ambiguity_picks_earlier_instant() {
    // US DST 2000 ended 2000-10-29 02:00 → 01:00; 01:30 occurs twice. The
    // earlier instant is still EDT (UTC-4): 01:30 → 05:30 UTC.
    let utc = birth(Zone::Iana(New_York), 2000, 10, 29, 1, 30, 0)
        .to_utc()
        .unwrap();
    assert_eq!((utc.hour(), utc.minute()), (5, 30));
}

#[test]
fn zone_parses_from_iana_name() {
    let tz: Tz = "Asia/Kolkata".parse().unwrap();
    let parsed = birth(Zone::Iana(tz), 2000, 5, 26, 15, 6, 0);
    let literal = birth(Zone::Iana(Kolkata), 2000, 5, 26, 15, 6, 0);
    assert!((parsed.julian_day_ut().unwrap() - literal.julian_day_ut().unwrap()).abs() < 1e-9);
}

#[test]
fn invalid_date_and_time_are_reported() {
    assert_eq!(
        birth(Zone::FixedMinutes(0), 2001, 2, 30, 12, 0, 0)
            .to_utc()
            .unwrap_err(),
        BirthError::InvalidDate
    );
    assert_eq!(
        birth(Zone::FixedMinutes(0), 2001, 1, 1, 25, 0, 0)
            .to_utc()
            .unwrap_err(),
        BirthError::InvalidTime
    );
}
