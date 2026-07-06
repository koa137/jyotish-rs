//! Time helpers.
//!
//! The ephemeris works in **Universal Time (UT)**. Birth data is usually given
//! in local civil time; converting local time + timezone to UT is the concern
//! of a higher layer (birth-data handling), not this crate. Everything here
//! takes UT.

/// Julian Day for a Gregorian-calendar date and UT time-of-day.
///
/// `hour`/`minute` are 0-based; `second` may be fractional. The result is the
/// Julian Day number expected by the calculation functions.
///
/// ```
/// use jyotish_ephemeris::julian_day_ut;
/// // 2000-01-01 12:00:00 UT is the classic J2000 epoch, JD 2451545.0.
/// let jd = julian_day_ut(2000, 1, 1, 12, 0, 0.0);
/// assert!((jd - 2451545.0).abs() < 1e-6);
/// ```
pub fn julian_day_ut(
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: f64,
) -> f64 {
    let decimal_hour = hour as f64 + minute as f64 / 60.0 + second / 3600.0;
    sweph::julian_day(year, month as i32, day as i32, decimal_hour)
}
