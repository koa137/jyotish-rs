//! External U.S. Naval Observatory one-day Sun tables, retrieved 2026-10-27:
//! https://aa.usno.navy.mil/data/api.html (Rise, Set, and Twilight API).
//!
//! The USNO uses the standard apparent upper-limb/refraction definition;
//! this application intentionally uses geometric disc-center, no refraction
//! (Hindu rising). The difference is expected: sunrise should be later and
//! sunset earlier. These minute-rounded tables test date/location plumbing and
//! the convention's direction, not equality of the two conventions.
use jyotish_ephemeris::{julian_day_ut, sun_rise_set, Settings, Source};

#[test]
fn hindu_rising_brackets_usno_apparent_rise_and_set() {
    // Date is UTC, including Washington's setting from the previous local day
    // and Sydney's rising on the following local morning.
    let cases = [
        ("Rome", 2016, 12, 1, 41.89, 12.48, (6, 18), (15, 40)),
        ("Washington", 2024, 6, 21, 38.89, -77.03, (9, 43), (0, 37)),
        ("Sydney", 2000, 1, 1, -33.8688, 151.2093, (18, 48), (9, 9)),
        ("Quito", 1990, 3, 15, -0.1807, -78.4678, (11, 20), (23, 26)),
    ];
    let settings = Settings { source: Source::Moshier, ..Settings::default() };
    for (city, year, month, day, lat, lon, rise, set) in cases {
        let midnight = julian_day_ut(year, month, day, 0, 0, 0.0);
        let times = sun_rise_set(midnight, lat, lon, settings).unwrap();
        let reference = |(h, m): (i32, i32)| midnight + (h * 60 + m) as f64 / 1440.0;
        let sunrise_later = (times.sunrise.unwrap() - reference(rise)) * 1440.0;
        let sunset_earlier = (reference(set) - times.sunset.unwrap()) * 1440.0;
        assert!((1.0..=8.0).contains(&sunrise_later), "{city}: disc-center sunrise {sunrise_later:.2} minutes after USNO");
        assert!((1.0..=8.0).contains(&sunset_earlier), "{city}: disc-center sunset {sunset_earlier:.2} minutes before USNO");
    }
}
