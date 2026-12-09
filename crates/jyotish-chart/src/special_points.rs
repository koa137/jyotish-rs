//! Upagrahas (sub-planets) and special lagnas, ported from PyJHora's `drik.py`.
//!
//! Each is resolved to a D1 sidereal longitude `[0, 360)`; higher layers map
//! them into divisional charts like any other body. Time-based points use the
//! Hindu-rising sunrise (disc-centre, no refraction) from `jyotish-ephemeris`,
//! matching JHora.

use jyotish_core::Graha;
use jyotish_ephemeris::{lagna, sun_rise_set};

use crate::panchanga::{governing_sunrise, local_weekday};
use crate::{Chart, ChartError, Zone};

/// One upagraha / special lagna as a D1 sidereal longitude.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpecialPoint {
    pub name: &'static str,
    /// Sidereal ecliptic longitude, degrees `[0, 360)`.
    pub longitude: f64,
}

#[inline]
pub(crate) fn norm(x: f64) -> f64 {
    x.rem_euclid(360.0)
}

/// Rasi (0..11) of a longitude.
#[inline]
fn rasi_of(long: f64) -> usize {
    (norm(long) / 30.0).floor() as usize % 12
}

/// Degree within the sign, `[0, 30)`.
#[inline]
fn deg_in_sign(long: f64) -> f64 {
    norm(long) % 30.0
}

/// The birth longitude of a graha in the cast chart.
pub(crate) fn graha_long(chart: &Chart, g: Graha) -> f64 {
    chart.grahas.iter().find(|p| p.graha == g).map(|p| p.longitude).unwrap_or(0.0)
}

/// PyJHora `count_rasis`: inclusive count of signs from `from` to `to` going
/// `dir` (+1 zodiacal, −1 anti-zodiacal), result in 1..=12.
fn count_rasis(from: i32, to: i32, dir: i32) -> i32 {
    (12 + dir * (to - from)).rem_euclid(12) + 1
}

/// The eight day-parts' planetary rulers by weekday (0 = Sunday). −1 marks the
/// unruled 8th part. (PyJHora `const.day_rulers` / `night_rulers`.)
const DAY_RULERS: [[i32; 8]; 7] = [
    [0, 1, 2, 3, 4, 5, 6, -1],
    [1, 2, 3, 4, 5, 6, -1, 0],
    [2, 3, 4, 5, 6, -1, 0, 1],
    [3, 4, 5, 6, -1, 0, 1, 2],
    [4, 5, 6, -1, 0, 1, 2, 3],
    [5, 6, -1, 0, 1, 2, 3, 4],
    [6, -1, 0, 1, 2, 3, 4, 5],
];
const NIGHT_RULERS: [[i32; 8]; 7] = [
    [4, 5, 6, -1, 0, 1, 2, 3],
    [5, 6, -1, 0, 1, 2, 3, 4],
    [6, -1, 0, 1, 2, 3, 4, 5],
    [0, 1, 2, 3, 4, 5, 6, -1],
    [1, 2, 3, 4, 5, 6, -1, 0],
    [2, 3, 4, 5, 6, -1, 0, 1],
    [3, 4, 5, 6, -1, 0, 1, 2],
];

/// Rasi lords, Aries..Pisces → graha index 0..6 (PyJHora `_house_owners_list`).
const HOUSE_OWNERS: [usize; 12] = [2, 5, 3, 1, 0, 3, 5, 2, 4, 6, 6, 4];

/// Where in its portion of the day (or night) an upagraha rises.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RisePoint {
    Beginning,
    Middle,
    End,
}

impl RisePoint {
    fn fraction(self) -> f64 {
        match self {
            RisePoint::Beginning => 0.0,
            RisePoint::Middle => 0.5,
            RisePoint::End => 1.0,
        }
    }
}

/// Jagannatha Hora's upagraha and special-lagna options. The default is the
/// configuration our reference charts match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpagrahaOptions {
    /// Gulika rises in Saturn's portion (else in the unruled eighth).
    pub gulika_in_saturn_portion: bool,
    /// Mandi rises in Saturn's portion (else in the unruled eighth).
    pub mandi_in_saturn_portion: bool,
    pub gulika_rise: RisePoint,
    pub mandi_rise: RisePoint,
    /// Kaala, Mrityu etc.
    pub others_rise: RisePoint,
    /// Day and night start at 6 am and 6 pm local mean time, instead of at
    /// sunrise and sunset.
    pub day_from_6am: bool,
    /// Vyatipata = Dhuma + 53°20' (else 360° − Dhuma).
    pub vyatipata_from_dhuma: bool,
    /// Bhava, Hora and Ghati lagnas advance from the birth Sun (JHora's
    /// "alternative definition giving continuity"); else from the Sun at
    /// sunrise, which jumps about a degree at each sunrise.
    pub continuous_special_lagnas: bool,
}

impl Default for UpagrahaOptions {
    fn default() -> Self {
        UpagrahaOptions {
            gulika_in_saturn_portion: true,
            mandi_in_saturn_portion: true,
            gulika_rise: RisePoint::Beginning,
            mandi_rise: RisePoint::Middle,
            others_rise: RisePoint::Middle,
            day_from_6am: false,
            vyatipata_from_dhuma: false,
            continuous_special_lagnas: true,
        }
    }
}

/// The day or night containing the birth: `(start, end, weekday 0 = Sunday,
/// night)`, by sunrise/sunset or by 6 am / 6 pm local mean time.
fn day_part(
    chart: &Chart,
    latitude: f64,
    longitude: f64,
    zone: Zone,
    from_6am: bool,
) -> Result<(f64, f64, usize, bool), ChartError> {
    let s = chart.settings;
    let jd = chart.jd_ut;
    if from_6am {
        // Local mean time runs `longitude / 360` of a day ahead of UT.
        let lmt = longitude / 360.0;
        let local = jd + lmt;
        let midnight = (local + 0.5).floor() - 0.5;
        let weekday = |m: f64| ((m + 0.5).floor() as i64 + 1).rem_euclid(7) as usize;
        let (start, end, day, night) = if local < midnight + 0.25 {
            (midnight - 0.25, midnight + 0.25, midnight - 1.0, true)
        } else if local < midnight + 0.75 {
            (midnight + 0.25, midnight + 0.75, midnight, false)
        } else {
            (midnight + 0.75, midnight + 1.25, midnight, true)
        };
        return Ok((start - lmt, end - lmt, weekday(day), night));
    }
    let sunrise = governing_sunrise(jd, latitude, longitude, s)?.unwrap_or(jd);
    let weekday = local_weekday(sunrise, zone).num_days_from_sunday() as usize;
    // Sunset that follows the governing sunrise.
    let sunset = sun_rise_set(sunrise, latitude, longitude, s)?.sunset.unwrap_or(jd);
    if jd <= sunset {
        Ok((sunrise, sunset, weekday, false))
    } else {
        let next_sunrise = sun_rise_set(sunset, latitude, longitude, s)?.sunrise.unwrap_or(jd);
        Ok((sunset, next_sunrise, weekday, true))
    }
}

/// A kaala-vela upagraha: the ascendant at a point of the ruling planet's 1/8
/// part of the day (or night). `planet` is 0=Sun..6=Saturn, or −1 for the
/// unruled eighth part.
fn kaala_vela(
    chart: &Chart,
    latitude: f64,
    longitude: f64,
    part: (f64, f64, usize, bool),
    planet: i32,
    rise: RisePoint,
) -> Result<f64, ChartError> {
    let (start, end, weekday, night) = part;
    let rulers = if night { &NIGHT_RULERS[weekday] } else { &DAY_RULERS[weekday] };
    let one_part = (end - start) / 8.0;
    let index = rulers.iter().position(|&r| r == planet).unwrap_or(0) as f64;
    let t = start + one_part * (index + rise.fraction());
    Ok(norm(lagna(t, latitude, longitude, chart.settings)?.longitude))
}

/// A special lagna that progresses from the Sun's sunrise position at a fixed
/// rate per minute since sunrise (Bhava 0.25, Hora 0.5, Ghati 1.25, Vighati 15).
fn progressed_lagna(sun_at_sunrise: f64, minutes_since_sunrise: f64, rate: f64) -> f64 {
    norm(sun_at_sunrise + minutes_since_sunrise * rate)
}

/// Compute the upagrahas and special lagnas for a cast chart, in the
/// order JHora lists them. Longitudes are D1 sidereal.
pub fn special_points(
    chart: &Chart,
    latitude: f64,
    longitude: f64,
    zone: Zone,
) -> Result<Vec<SpecialPoint>, ChartError> {
    special_points_with(chart, latitude, longitude, zone, UpagrahaOptions::default())
}

/// [`special_points`] under the given upagraha options.
pub fn special_points_with(
    chart: &Chart,
    latitude: f64,
    longitude: f64,
    zone: Zone,
    opts: UpagrahaOptions,
) -> Result<Vec<SpecialPoint>, ChartError> {
    let s = chart.settings;
    let jd = chart.jd_ut;
    let sun = graha_long(chart, Graha::Sun);
    let moon = graha_long(chart, Graha::Moon);
    let rahu = graha_long(chart, Graha::Rahu);
    let asc = chart.lagna.longitude;

    // --- Solar upagrahas (pure functions of the birth Sun) --------------------
    let dhuma = norm(sun + 133.0 + 20.0 / 60.0);
    let vyatipata = if opts.vyatipata_from_dhuma { norm(dhuma + 53.0 + 20.0 / 60.0) } else { norm(360.0 - dhuma) };
    let parivesha = norm(vyatipata + 180.0);
    // JHora fixes Indra Chapa at the Sun + 313°20' under either Vyatipata rule.
    let indrachaapa = norm(sun + 313.0 + 20.0 / 60.0);
    let upaketu = norm(sun - 30.0);

    // --- Progressed special lagnas: JHora advances from the *birth* Sun by a
    // fixed rate per minute since the governing sunrise (the previous day's for
    // a pre-dawn birth — PVR Rao §5, Exercise 8). ----------------------------
    let sunrise = governing_sunrise(jd, latitude, longitude, s)?.unwrap_or(jd);
    let minutes = (jd - sunrise) * 1440.0;

    // Bhava / Hora / Ghati lagnas. (Vighati Lagna is omitted: JHora's value is
    // undefined in the handbook and inconsistent with the standard formula.)
    let base = if opts.continuous_special_lagnas {
        sun
    } else {
        jyotish_ephemeris::graha_position(sunrise, Graha::Sun, s)?.longitude
    };
    let bhava = progressed_lagna(base, minutes, 0.25);
    let hora = progressed_lagna(base, minutes, 0.5);
    let ghati = progressed_lagna(base, minutes, 1.25);

    // --- Pranapada (ishta-ghatis since sunrise + Sun, offset by Sun's sign) ---
    // Ghatis since sunrise = hours × 2.5. (PyJHora truncates to h:m:s and loses
    // ~1–2°; JHora uses the exact value.)
    let td_hours = minutes / 60.0;
    let ghatis = td_hours * 2.5;
    let birth_long = (ghatis * 4.0).rem_euclid(12.0);
    let sun_offset = match rasi_of(sun) {
        1 | 4 | 7 | 10 => 240.0, // fixed signs
        2 | 5 | 8 | 11 => 120.0, // dual signs
        _ => 0.0,                // movable signs
    };
    let pranapada = norm(birth_long * 30.0 + sun + sun_offset);

    // --- Indu Lagna (kalas of the 9th lords from lagna and Moon) --------------
    const IL_FACTORS: [i32; 7] = [30, 16, 6, 8, 10, 12, 1]; // Sun..Saturn
    let moon_house = rasi_of(moon);
    let asc_house = rasi_of(asc);
    let ninth_lord = HOUSE_OWNERS[(asc_house + 8) % 12];
    let ninth_lord_from_moon = HOUSE_OWNERS[(moon_house + 8) % 12];
    let mut il1 = (IL_FACTORS[ninth_lord] + IL_FACTORS[ninth_lord_from_moon]).rem_euclid(12);
    if il1 == 0 {
        il1 = 12;
    }
    let indu_rasi = (moon_house as i32 + il1 - 1).rem_euclid(12) as usize;
    let indu = indu_rasi as f64 * 30.0 + deg_in_sign(moon);

    // --- Bhrigu Bindu (midpoint of Moon and Rahu) -----------------------------
    let moon_add = if moon > rahu { 0.0 } else { 360.0 };
    let bhrigu = norm(0.5 * (rahu + moon + moon_add));

    // --- Sree Lagna (ascendant + Moon's nakshatra fraction × 360°) ------------
    // The fraction is reckoned in the nakshatra frame, which differs from the
    // signs' when they are tropical.
    let moon_fraction = chart.nakshatra_of(moon).fraction;
    let sree = norm(asc + moon_fraction * 360.0);

    // --- Varnada Lagna (BV Raman: JHora's default) ----------------------------
    let odd = |r: usize| r.is_multiple_of(2); // 0-based even index = odd sign (1-based)
    let l = asc_house as i32;
    let l_odd = odd(asc_house);
    let count1 = if l_odd { count_rasis(0, l, 1) } else { count_rasis(11, l, -1) };
    let hl = rasi_of(hora) as i32;
    let hl_odd = odd(rasi_of(hora));
    let count2 = if hl_odd { count_rasis(0, hl, 1) } else { count_rasis(11, hl, -1) };
    let count = if hl_odd == l_odd {
        (count1 + count2).rem_euclid(12)
    } else {
        (count1.max(count2) - count1.min(count2)).rem_euclid(12)
    };
    let varnada_1based = if l_odd { count_rasis(1, count, 1) } else { count_rasis(12, count, -1) };
    let varnada_rasi = (varnada_1based - 1).rem_euclid(12) as usize;
    let varnada = varnada_rasi as f64 * 30.0 + deg_in_sign(asc);

    // --- Kaala-vela upagrahas -------------------------------------------------
    let part = day_part(chart, latitude, longitude, zone, opts.day_from_6am)?;
    let portion = |saturn: bool| if saturn { 6 } else { -1 };
    let gulika =
        kaala_vela(chart, latitude, longitude, part, portion(opts.gulika_in_saturn_portion), opts.gulika_rise)?;
    let maandi =
        kaala_vela(chart, latitude, longitude, part, portion(opts.mandi_in_saturn_portion), opts.mandi_rise)?;
    let kaala = kaala_vela(chart, latitude, longitude, part, 0, opts.others_rise)?; // Sun's part
    let mrityu = kaala_vela(chart, latitude, longitude, part, 2, opts.others_rise)?; // Mars's part

    Ok(vec![
        SpecialPoint { name: "Maandi", longitude: maandi },
        SpecialPoint { name: "Gulika", longitude: gulika },
        SpecialPoint { name: "Bhava Lagna", longitude: bhava },
        SpecialPoint { name: "Hora Lagna", longitude: hora },
        SpecialPoint { name: "Ghati Lagna", longitude: ghati },
        SpecialPoint { name: "Varnada Lagna", longitude: varnada },
        SpecialPoint { name: "Sree Lagna", longitude: sree },
        SpecialPoint { name: "Pranapada Lagna", longitude: pranapada },
        SpecialPoint { name: "Indu Lagna", longitude: indu },
        SpecialPoint { name: "Bhrigu Bindu", longitude: bhrigu },
        SpecialPoint { name: "Dhooma", longitude: dhuma },
        SpecialPoint { name: "Vyatipata", longitude: vyatipata },
        SpecialPoint { name: "Parivesha", longitude: parivesha },
        SpecialPoint { name: "Indra Chapa", longitude: indrachaapa },
        SpecialPoint { name: "Upaketu", longitude: upaketu },
        SpecialPoint { name: "Kaala", longitude: kaala },
        SpecialPoint { name: "Mrityu", longitude: mrityu },
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{cast_chart, BirthData, SIDEREAL_TEST_LOCK};
    use jyotish_core::{Ayanamsa, Rashi};
    use jyotish_ephemeris::{NodeModel, Settings, Source};

    /// The settings behind the JHora reference charts: Pushya-Paksha ayanamsa,
    /// true node (confirmed by Bhrigu Bindu, the only Rahu-based point).
    fn jhora_settings() -> Settings {
        Settings {
            ayanamsa: Ayanamsa::PushyaPaksha,
            nakshatra_ayanamsa: None,
            node: NodeModel::True,
            source: Source::Moshier,
            ..Settings::default()
        }
    }

    fn dms(long: f64) -> String {
        let d = long.rem_euclid(30.0);
        let deg = d.floor();
        let min = ((d - deg) * 60.0).floor();
        let sec = (((d - deg) * 60.0) - min) * 60.0;
        format!("{deg:.0}°{min:02.0}′{sec:04.1}″")
    }

    /// Assert the computed points match a JHora reference table. Each expected
    /// entry is `(name, rasi, degree-in-sign, strict)`; non-strict entries are
    /// skipped. Degrees must match within 15′ (Moshier vs JHora's Swiss
    /// ephemeris, and the nakshatra-fraction amplification in Sree).
    fn check(bd: &BirthData, lat: f64, lon: f64, expect: &[(&str, Rashi, f64, bool)]) {
        let _g = SIDEREAL_TEST_LOCK.lock().unwrap();
        let chart = cast_chart(bd, jhora_settings()).unwrap();
        let pts = special_points(&chart, lat, lon, bd.zone).unwrap();
        let mut failures = Vec::new();
        for &(name, rasi, deg, strict) in expect {
            if !strict {
                continue;
            }
            let got = pts.iter().find(|p| p.name == name).unwrap().longitude;
            if Rashi::from_longitude(got) != rasi || (got.rem_euclid(30.0) - deg).abs() > 15.0 / 60.0 {
                failures.push(format!(
                    "{name}: got {} {}, want {rasi:?} {}",
                    Rashi::from_longitude(got),
                    dms(got),
                    dms(rasi as usize as f64 * 30.0 + deg),
                ));
            }
        }
        assert!(failures.is_empty(), "mismatches:\n{}", failures.join("\n"));
    }

    /// JHora "Natal Chart": Oxford, 2000-09-23 01:15:10, +1:00 fixed (a pre-dawn
    /// birth). Values from the JHora special-lagna table.
    #[test]
    fn upagraha_options_take_effect() {
        let _g = SIDEREAL_TEST_LOCK.lock().unwrap();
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
        let chart = cast_chart(&bd, jhora_settings()).unwrap();
        let get = |o: UpagrahaOptions, name: &str| {
            special_points_with(&chart, 51.75, -1.25, bd.zone, o)
                .unwrap()
                .into_iter()
                .find(|p| p.name == name)
                .unwrap()
                .longitude
        };
        let base = UpagrahaOptions::default();
        let sun = graha_long(&chart, Graha::Sun);
        // Vyatipata: 360° − Dhuma by default, Dhuma + 53°20' on request.
        let v = get(UpagrahaOptions { vyatipata_from_dhuma: true, ..base }, "Vyatipata");
        assert!((norm(v - sun) - (186.0 + 40.0 / 60.0)).abs() < 1e-9);
        // The traditional special lagnas start from the Sun at sunrise — behind
        // the birth Sun for this pre-dawn birth.
        let h0 = get(base, "Hora Lagna");
        let h1 = get(UpagrahaOptions { continuous_special_lagnas: false, ..base }, "Hora Lagna");
        let d = norm(h0 - h1);
        assert!(d > 0.5 && d < 1.2, "{d}");
        // Gulika moves when it rises mid-portion, or in the eighth portion.
        let g = get(base, "Gulika");
        assert_ne!(g, get(UpagrahaOptions { gulika_rise: RisePoint::Middle, ..base }, "Gulika"));
        assert_ne!(g, get(UpagrahaOptions { gulika_in_saturn_portion: false, ..base }, "Gulika"));
        assert_ne!(g, get(UpagrahaOptions { day_from_6am: true, ..base }, "Gulika"));
    }

    #[test]
    fn oxford_matches_jhora() {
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
        check(
            &bd,
            51.75,
            -1.25,
            &[
                ("Maandi", Rashi::Karka, 12.0 + 26.0 / 60.0, true),
                ("Gulika", Rashi::Karka, 4.0 + 18.0 / 60.0, true),
                ("Bhava Lagna", Rashi::Mithuna, 12.0 + 9.0 / 60.0, true),
                ("Hora Lagna", Rashi::Meena, 16.0 + 45.0 / 60.0, true),
                ("Ghati Lagna", Rashi::Karka, 0.0 + 33.0 / 60.0, true),
                ("Varnada Lagna", Rashi::Mithuna, 7.0 + 27.0 / 60.0, true),
                ("Sree Lagna", Rashi::Karka, 5.0 + 13.0 / 60.0, true),
                ("Pranapada Lagna", Rashi::Mesha, 9.0 + 35.0 / 60.0, true),
                ("Indu Lagna", Rashi::Kumbha, 3.0 + 15.0 / 60.0, true),
                ("Bhrigu Bindu", Rashi::Karka, 1.0 + 22.0 / 60.0, true),
                ("Dhooma", Rashi::Makara, 20.0 + 53.0 / 60.0, true),
                ("Vyatipata", Rashi::Mithuna, 9.0 + 6.0 / 60.0, true),
                ("Parivesha", Rashi::Dhanu, 9.0 + 6.0 / 60.0, true),
                ("Indra Chapa", Rashi::Karka, 20.0 + 53.0 / 60.0, true),
                ("Upaketu", Rashi::Simha, 7.0 + 33.0 / 60.0, true),
                ("Kaala", Rashi::Simha, 14.0 + 1.0 / 60.0, true),
                ("Mrityu", Rashi::Mesha, 3.0 + 38.0 / 60.0, true),
            ],
        );
    }

    /// JHora "Natal Chart": Swindon, 2000-09-10 15:25:28, +1:00 fixed (a daytime
    /// birth). Values from the JHora special-lagna table.
    #[test]
    fn swindon_matches_jhora() {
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
        check(
            &bd,
            51.5167,
            -1.7833,
            &[
                ("Maandi", Rashi::Dhanu, 23.0 + 37.0 / 60.0, true),
                ("Gulika", Rashi::Dhanu, 10.0 + 59.0 / 60.0, true),
                ("Bhava Lagna", Rashi::Makara, 6.0 + 52.0 / 60.0, true),
                ("Hora Lagna", Rashi::Vrishabha, 18.0 + 17.0 / 60.0, true),
                ("Ghati Lagna", Rashi::Mithuna, 22.0 + 33.0 / 60.0, true),
                ("Varnada Lagna", Rashi::Dhanu, 29.0 + 46.0 / 60.0, true),
                ("Sree Lagna", Rashi::Simha, 3.0 + 33.0 / 60.0, true),
                ("Pranapada Lagna", Rashi::Simha, 13.0 + 51.0 / 60.0, true),
                ("Indu Lagna", Rashi::Dhanu, 19.0 + 1.0 / 60.0, true),
                ("Bhrigu Bindu", Rashi::Tula, 9.0 + 50.0 / 60.0, true),
                ("Dhooma", Rashi::Makara, 8.0 + 47.0 / 60.0, true),
                ("Vyatipata", Rashi::Mithuna, 21.0 + 12.0 / 60.0, true),
                ("Parivesha", Rashi::Dhanu, 21.0 + 12.0 / 60.0, true),
                ("Indra Chapa", Rashi::Karka, 8.0 + 47.0 / 60.0, true),
                ("Upaketu", Rashi::Karka, 25.0 + 27.0 / 60.0, true),
                ("Kaala", Rashi::Kanya, 3.0 + 34.0 / 60.0, true),
                ("Mrityu", Rashi::Tula, 7.0 + 22.0 / 60.0, true),
            ],
        );
    }
}
