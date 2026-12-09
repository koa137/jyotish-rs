//! The Gregorian and Julian calendars.
//!
//! The engine works in the (proleptic) Gregorian calendar throughout. A date
//! recorded in the Julian calendar — any date before 1582, and later ones in
//! countries that switched late (Britain 1752, Russia 1918) — is converted at
//! the edges: on the way in from the user, and back for display.

/// The calendar a date is written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Calendar {
    #[default]
    Gregorian,
    Julian,
}

impl Calendar {
    /// "Julian" (any case) is Julian; anything else, including nothing, Gregorian.
    pub fn from_name(name: Option<&str>) -> Calendar {
        match name {
            Some(n) if n.eq_ignore_ascii_case("julian") => Calendar::Julian,
            _ => Calendar::Gregorian,
        }
    }
}

/// The Julian Day Number of a calendar date (astronomical year numbering:
/// 1 BCE is year 0).
pub fn day_number(cal: Calendar, year: i32, month: u32, day: u32) -> i64 {
    let a = (14 - month as i64) / 12;
    let y = year as i64 + 4800 - a;
    let m = month as i64 + 12 * a - 3;
    let base = day as i64 + (153 * m + 2) / 5 + 365 * y + y.div_euclid(4);
    match cal {
        Calendar::Gregorian => base - y.div_euclid(100) + y.div_euclid(400) - 32045,
        Calendar::Julian => base - 32083,
    }
}

/// The calendar date of a Julian Day Number.
pub fn date_of(cal: Calendar, jdn: i64) -> (i32, u32, u32) {
    let (b, c) = match cal {
        Calendar::Gregorian => {
            let a = jdn + 32044;
            let b = (4 * a + 3).div_euclid(146097);
            (b, a - (146097 * b).div_euclid(4))
        }
        Calendar::Julian => (0, jdn + 32082),
    };
    let d = (4 * c + 3).div_euclid(1461);
    let e = c - (1461 * d).div_euclid(4);
    let m = (5 * e + 2).div_euclid(153);
    let day = e - (153 * m + 2).div_euclid(5) + 1;
    let month = m + 3 - 12 * m.div_euclid(10);
    let year = 100 * b + d - 4800 + m.div_euclid(10);
    (year as i32, month as u32, day as u32)
}

/// The same day written in another calendar, or `None` if the date doesn't
/// exist in `from` (e.g. 29 February 1500 is a real Julian date but not a
/// Gregorian one; 30 February exists in neither).
pub fn convert(from: Calendar, to: Calendar, year: i32, month: u32, day: u32) -> Option<(i32, u32, u32)> {
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let jdn = day_number(from, year, month, day);
    // A date that doesn't exist in `from` (31 April) round-trips to another.
    (date_of(from, jdn) == (year, month, day)).then(|| date_of(to, jdn))
}

#[cfg(test)]
mod tests {
    use super::*;
    use Calendar::*;

    #[test]
    fn julian_and_gregorian_days_line_up() {
        // The changeover: Thursday 4 Oct 1582 (Julian) was followed by
        // Friday 15 Oct 1582 (Gregorian).
        assert_eq!(convert(Julian, Gregorian, 1582, 10, 5), Some((1582, 10, 15)));
        assert_eq!(convert(Julian, Gregorian, 1500, 1, 1), Some((1500, 1, 10)));
        assert_eq!(convert(Gregorian, Julian, 1500, 1, 10), Some((1500, 1, 1)));
        // Britain switched in 1752: 2 Sep (Julian) then 14 Sep (Gregorian).
        assert_eq!(convert(Julian, Gregorian, 1752, 9, 3), Some((1752, 9, 14)));
        // J2000: JDN 2451545 is 1 Jan 2000 Gregorian.
        assert_eq!(day_number(Gregorian, 2000, 1, 1), 2451545);
        assert_eq!(date_of(Gregorian, 2451545), (2000, 1, 1));
    }

    #[test]
    fn dates_that_exist_in_only_one_calendar() {
        // 1500 is a leap year in the Julian calendar only.
        assert_eq!(convert(Julian, Gregorian, 1500, 2, 29), Some((1500, 3, 10)));
        assert_eq!(convert(Gregorian, Julian, 1500, 2, 29), None);
        assert_eq!(convert(Julian, Gregorian, 1500, 4, 31), None);
        assert_eq!(convert(Julian, Gregorian, 1500, 13, 1), None);
    }

    #[test]
    fn ancient_and_negative_years_round_trip() {
        for &(y, m, d) in &[(1, 1, 1), (0, 3, 1), (-500, 6, 15), (-3000, 12, 31)] {
            for cal in [Julian, Gregorian] {
                assert_eq!(date_of(cal, day_number(cal, y, m, d)), (y, m, d), "{cal:?} {y}-{m}-{d}");
            }
        }
    }

    #[test]
    fn names() {
        assert_eq!(Calendar::from_name(Some("Julian")), Julian);
        assert_eq!(Calendar::from_name(Some("gregorian")), Gregorian);
        assert_eq!(Calendar::from_name(None), Gregorian);
    }
}
