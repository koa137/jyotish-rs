//! Birth data and the conversion from local civil time to Universal Time.
//!
//! Astrology is cast from a **wall-clock** birth time in some place. Turning
//! that into the UT instant the ephemeris needs requires the correct offset
//! *for that date* — which is not constant: daylight-saving rules and even
//! standard offsets have changed over history. We therefore resolve offsets
//! through the IANA time-zone database ([`chrono_tz::Tz`]), and also accept an
//! explicit fixed offset for records that state one directly.

use chrono::{
    Datelike, FixedOffset, LocalResult, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Timelike, Utc,
};
use chrono_tz::Tz;
use std::fmt;

/// How to interpret the birth time's local offset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    /// An IANA time zone, e.g. `Asia/Kolkata` or `America/New_York`. Daylight
    /// saving and historical offset changes are applied automatically for the
    /// birth date.
    Iana(Tz),
    /// A fixed offset from UTC, in whole minutes east of Greenwich
    /// (e.g. `+5:30` is `330`, `-5:00` is `-300`). Use when a record states the
    /// exact offset and you want no time-zone-database interpretation.
    FixedMinutes(i32),
}

impl From<Tz> for Zone {
    fn from(tz: Tz) -> Self {
        Zone::Iana(tz)
    }
}

/// Errors from interpreting birth data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BirthError {
    /// The calendar date does not exist (e.g. February 30).
    InvalidDate,
    /// The clock time does not exist (e.g. hour 25).
    InvalidTime,
    /// The fixed offset is out of range (must be within ±24h).
    InvalidOffset,
    /// The local time never occurred — it falls in a daylight-saving "spring
    /// forward" gap for the given zone. Such a wall-clock time is not a real
    /// instant; the birth time as recorded needs correcting.
    NonexistentLocalTime,
}

impl fmt::Display for BirthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            BirthError::InvalidDate => "invalid calendar date",
            BirthError::InvalidTime => "invalid clock time",
            BirthError::InvalidOffset => "UTC offset out of range",
            BirthError::NonexistentLocalTime => {
                "local time falls in a daylight-saving gap and never occurred"
            }
        };
        f.write_str(s)
    }
}

impl std::error::Error for BirthError {}

/// A birth (or event) moment and place.
///
/// Components are the **local wall-clock** date and time in `zone`. Latitude
/// and longitude are in degrees, north and east positive; they are needed only
/// for place-dependent results such as the ascendant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BirthData {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    pub zone: Zone,
    pub latitude: f64,
    pub longitude: f64,
}

impl BirthData {
    /// The naive (zone-less) local date-time, validating the components.
    fn naive_local(&self) -> Result<NaiveDateTime, BirthError> {
        let date =
            NaiveDate::from_ymd_opt(self.year, self.month, self.day).ok_or(BirthError::InvalidDate)?;
        let time = NaiveTime::from_hms_opt(self.hour, self.minute, self.second)
            .ok_or(BirthError::InvalidTime)?;
        Ok(NaiveDateTime::new(date, time))
    }

    /// Resolve the birth moment to a UTC instant.
    ///
    /// For an IANA zone whose local time is **ambiguous** (the "fall back" hour
    /// that occurs twice), the earlier of the two instants is chosen; this is a
    /// documented default. A local time that never occurred (the "spring
    /// forward" gap) is a [`BirthError::NonexistentLocalTime`].
    pub fn to_utc(&self) -> Result<chrono::DateTime<Utc>, BirthError> {
        let naive = self.naive_local()?;
        match self.zone {
            Zone::Iana(tz) => match tz.from_local_datetime(&naive) {
                LocalResult::Single(dt) => Ok(dt.with_timezone(&Utc)),
                // Ambiguous: pick the earlier instant (offset still in effect).
                LocalResult::Ambiguous(earlier, _later) => Ok(earlier.with_timezone(&Utc)),
                LocalResult::None => Err(BirthError::NonexistentLocalTime),
            },
            Zone::FixedMinutes(mins) => {
                let offset =
                    FixedOffset::east_opt(mins.checked_mul(60).ok_or(BirthError::InvalidOffset)?)
                        .ok_or(BirthError::InvalidOffset)?;
                // A fixed offset is unambiguous and has no gaps.
                match offset.from_local_datetime(&naive) {
                    LocalResult::Single(dt) => Ok(dt.with_timezone(&Utc)),
                    _ => Err(BirthError::InvalidOffset),
                }
            }
        }
    }

    /// The Julian Day (UT) for this birth moment — the value the ephemeris
    /// consumes. Sub-second precision is preserved.
    pub fn julian_day_ut(&self) -> Result<f64, BirthError> {
        let utc = self.to_utc()?;
        let seconds = utc.second() as f64 + utc.nanosecond() as f64 / 1_000_000_000.0;
        Ok(jyotish_ephemeris::julian_day_ut(
            utc.year(),
            utc.month(),
            utc.day(),
            utc.hour(),
            utc.minute(),
            seconds,
        ))
    }
}
