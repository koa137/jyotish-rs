//! Panchanga assembly: combines the pure tithi/yoga/karana math with the
//! ephemeris sunrise to produce the full five limbs, including the correct
//! sunrise-based Vara (the jyotish day runs sunrise to sunrise).

use chrono::{DateTime, Datelike, FixedOffset, Weekday};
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
pub(crate) fn local_weekday(jd_ut: f64, zone: Zone) -> Weekday {
    let unix = (jd_ut - 2_440_587.5) * 86_400.0;
    let utc: DateTime<chrono::Utc> = match DateTime::from_timestamp(unix.round() as i64, 0) {
        Some(dt) => dt,
        // Unreachable for any in-range chart; default keeps this total.
        None => return Weekday::Sun,
    };
    match zone {
        Zone::Iana(tz) => utc.with_timezone(&tz).weekday(),
        Zone::FixedMinutes(mins) => {
            let off = FixedOffset::east_opt(mins * 60)
                .unwrap_or_else(|| FixedOffset::east_opt(0).unwrap());
            utc.with_timezone(&off).weekday()
        }
    }
}

/// The last sunrise at or before `jd_ut` (the sunrise that began the jyotish
/// day containing the moment), or `None` if the Sun is circumpolar.
pub(crate) fn governing_sunrise(
    jd_ut: f64,
    latitude: f64,
    longitude: f64,
    settings: Settings,
) -> Result<Option<f64>, ChartError> {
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
            // No sunrise within a day of the probe (polar night ending):
            // look a day later, while that is still before the moment.
            None if probe + 1.0 < jd_ut => probe += 1.0,
            _ => break,
        }
    }
    Ok(gov)
}

/// The jyotish day around a moment: the governing sunrise, the sunset after it,
/// and the following sunrise (Julian Days, UT). `None` where the Sun is
/// circumpolar.
pub fn day_bounds(
    jd_ut: f64,
    latitude: f64,
    longitude: f64,
    settings: Settings,
) -> Result<Option<(f64, f64, f64)>, ChartError> {
    let Some(sunrise) = governing_sunrise(jd_ut, latitude, longitude, settings)? else {
        return Ok(None);
    };
    let rs = sun_rise_set(sunrise, latitude, longitude, settings)?;
    Ok(match (rs.sunset, rs.sunrise) {
        (Some(set), Some(next)) => Some((sunrise, set, next)),
        _ => None,
    })
}

/// Assemble the Panchanga. Sun/Moon are **nakshatra-frame** longitudes
/// (`GrahaPosition::nakshatra_longitude`), which the nakshatra and yoga are
/// reckoned from; tithi and karana depend only on their difference, so are the
/// same in any frame. `zone` and place drive the sunrise-based Vara.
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

    use crate::SIDEREAL_TEST_LOCK;

    #[test]
    fn sunrise_found_at_the_end_of_the_polar_night() {
        let _g = SIDEREAL_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        // Tromsø, 2024-01-20 11:00 UT: the first sunrise after the polar night
        // was that morning (~10:25 UT), but none in the 24 h before -1.5 days.
        let jd = jyotish_ephemeris::julian_day_ut(2024, 1, 20, 11, 0, 0.0);
        let sr = governing_sunrise(jd, 69.65, 18.96, Settings::default()).unwrap();
        let sr = sr.expect("a sunrise precedes the moment");
        assert!(jd - sr > 0.0 && jd - sr < 0.1, "sunrise {sr} vs moment {jd}");
    }

    fn delhi_1990() -> BirthData {
        BirthData {
            year: 1990,
            month: 3,
            day: 15,
            hour: 14,
            minute: 30,
            second: 0,
            zone: Zone::Iana(Kolkata),
            latitude: 28.6139,
            longitude: 77.2090,
        }
    }

    #[test]
    fn panchanga_for_delhi_1990() {
        let _g = SIDEREAL_TEST_LOCK.lock().unwrap();
        let chart = cast_chart(&delhi_1990(), Settings::default()).unwrap();
        let sun = chart.grahas.iter().find(|p| p.graha == Graha::Sun).unwrap().longitude;
        let moon = chart.grahas.iter().find(|p| p.graha == Graha::Moon).unwrap().longitude;
        let p = panchanga(
            chart.jd_ut,
            28.6139,
            77.2090,
            Zone::Iana(Kolkata),
            sun,
            moon,
            Settings::default(),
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
