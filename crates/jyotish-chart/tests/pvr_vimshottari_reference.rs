//! PVR worked Vimshottari examples as transcribed by PyJHora `pvr_tests.py`,
//! chapter 16.4, examples 52, 53, and 55. These examples use Lahiri and a
//! stated +05:30 local offset. Published balances are in rounded years,
//! months, and days; the tolerance reflects that representation and differing
//! year-length conventions, not an exact-to-the-day certificate.
//! https://github.com/naturalstupid/PyJHora/blob/main/src/jhora/tests/pvr_tests.py
use jyotish_chart::{cast_chart, BirthData, Zone};
use jyotish_core::{dasha::VIMSHOTTARI, Ayanamsa, Graha};
use jyotish_ephemeris::{dasha_mahadashas, NodeModel, Settings, Source};

#[test]
fn pvr_birth_vimshottari_lords_and_approximate_balances() {
    let cases = [
        (1963, 8, 7, 21, 14, 21.45, 83.0 + 58.0 / 60.0, Graha::Rahu, (0, 0, 13)),
        (1972, 6, 1, 4, 16, 16.25, 81.2, Graha::Sun, (4, 8, 27)),
        (1954, 11, 12, 7, 52, 12.5, 78.0 + 50.0 / 60.0, Graha::Moon, (4, 7, 3)),
    ];
    let settings = Settings { ayanamsa: Ayanamsa::Lahiri, node: NodeModel::Mean,
        source: Source::Moshier, nakshatra_ayanamsa: None };
    for (year, month, day, hour, minute, latitude, longitude, expected_lord, (years, months, days)) in cases {
        let birth = BirthData { year, month, day, hour, minute, second: 0,
            zone: Zone::FixedMinutes(330), latitude, longitude };
        let chart = cast_chart(&birth, settings).unwrap();
        let jd = birth.julian_day_ut().unwrap();
        let moon = chart.grahas.iter().find(|p| p.graha == Graha::Moon).unwrap();
        let periods = dasha_mahadashas(&VIMSHOTTARI, jd, moon.nakshatra_longitude, settings,
            VIMSHOTTARI.seed, VIMSHOTTARI.backward, None).unwrap();
        let first = &periods[0];
        assert_eq!(first.lord, expected_lord, "{year}-{month}-{day}");
        assert!(first.start_jd <= jd && jd < first.end_jd);
        let expected_days = years as f64 * 365.2564 + months as f64 * (365.2564 / 12.0) + days as f64;
        let actual_days = first.end_jd - jd;
        assert!((actual_days - expected_days).abs() < 10.0,
            "{year}-{month}-{day}: balance {actual_days:.2} days vs approximately {expected_days:.2}");
    }
}
