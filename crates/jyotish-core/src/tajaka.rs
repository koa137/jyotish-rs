//! Tajaka (Varshaphala) annual-chart rules: the year length, Muntha, and the
//! five office-bearers (Pancha-adhikaris) the year lord is chosen from.
//!
//! Finding the annual moment needs the ephemeris, so that lives with the
//! caller; this module holds the arithmetic and the tables, after JHora's
//! "Tajaka Calculation Options".

use crate::graha::Graha;
use crate::rashi::Rashi;

/// Mean tropical year in days (JHora's value).
pub const TROPICAL_YEAR_DAYS: f64 = 365.242_19;
/// Mean sidereal year in days (JHora's value).
pub const SIDEREAL_YEAR_DAYS: f64 = 365.256_364;

/// Which return marks the start of a Tajaka year.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SolarYear {
    /// The Sun back at its natal tropical longitude (JHora's default).
    #[default]
    Tropical,
    /// The Sun back at its natal sidereal longitude.
    Sidereal,
}

impl SolarYear {
    /// The mean length of this year, in days.
    pub fn mean_days(self) -> f64 {
        match self {
            SolarYear::Tropical => TROPICAL_YEAR_DAYS,
            SolarYear::Sidereal => SIDEREAL_YEAR_DAYS,
        }
    }
}

/// Whether the annual moment follows the true Sun or a uniform mean Sun.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SolarMotion {
    /// The moment the true Sun returns to its natal longitude.
    #[default]
    Exact,
    /// Birth plus whole mean years: no ephemeris search.
    Mean,
}

/// Muntha: the natal lagna progressed one sign per completed year.
/// `natal_lagna` is the lagna sign of whichever chart the Muntha is for — the
/// rasi, or a varga when Muntha is reckoned in each varga chart.
pub fn muntha(natal_lagna: Rashi, years_completed: i32) -> Rashi {
    Rashi::ALL[(natal_lagna.index() as i32 + years_completed).rem_euclid(12) as usize]
}

/// The Tajaka tri-rasi lord of a sign, by day or by night.
pub fn tri_rasi_lord(sign: Rashi, day: bool) -> Graha {
    use Graha::*;
    const DAY: [Graha; 12] = [Sun, Venus, Saturn, Venus, Jupiter, Moon, Mercury, Mars, Saturn, Mars, Jupiter, Moon];
    const NIGHT: [Graha; 12] = [Jupiter, Moon, Mercury, Mars, Sun, Venus, Saturn, Venus, Saturn, Mars, Jupiter, Moon];
    if day { DAY[sign.index()] } else { NIGHT[sign.index()] }
}

/// Whether a chart is a day chart: the Sun above the horizon, i.e. in the half
/// of the ecliptic running from the descendant through the MC to the lagna.
pub fn is_day_chart(sun_longitude: f64, lagna_longitude: f64) -> bool {
    (sun_longitude - lagna_longitude).rem_euclid(360.0) >= 180.0
}

/// The five office-bearers of a Tajaka year, from which the year lord
/// (Varsheshvara) is chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OfficeBearers {
    /// Lord of the Muntha sign.
    pub muntha_lord: Graha,
    /// Lord of the natal lagna (Janma lagna).
    pub janma_lagna_lord: Graha,
    /// Lord of the annual lagna (Varsha lagna).
    pub varsha_lagna_lord: Graha,
    /// Tri-rasi lord of the annual lagna.
    pub tri_rasi_lord: Graha,
    /// Day: lord of the Sun's sign; night: lord of the Moon's sign.
    pub dina_ratri_lord: Graha,
    /// Whether the annual chart is a day chart.
    pub day: bool,
}

/// The office-bearers from the D1 natal lagna, the D1 Muntha, and the annual
/// chart's lagna, Sun and Moon (sidereal longitudes).
pub fn office_bearers(
    natal_lagna: Rashi,
    muntha: Rashi,
    annual_lagna: f64,
    annual_sun: f64,
    annual_moon: f64,
) -> OfficeBearers {
    let day = is_day_chart(annual_sun, annual_lagna);
    let lagna_sign = Rashi::from_longitude(annual_lagna);
    let luminary = if day { annual_sun } else { annual_moon };
    OfficeBearers {
        muntha_lord: muntha.lord(),
        janma_lagna_lord: natal_lagna.lord(),
        varsha_lagna_lord: lagna_sign.lord(),
        tri_rasi_lord: tri_rasi_lord(lagna_sign, day),
        dina_ratri_lord: Rashi::from_longitude(luminary).lord(),
        day,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn muntha_advances_a_sign_a_year_and_wraps() {
        assert_eq!(muntha(Rashi::Mesha, 0), Rashi::Mesha);
        assert_eq!(muntha(Rashi::Mesha, 1), Rashi::Vrishabha);
        assert_eq!(muntha(Rashi::Simha, 24), Rashi::Simha);
        assert_eq!(muntha(Rashi::Meena, 25), Rashi::Mesha);
        assert_eq!(muntha(Rashi::Vrishabha, -2), Rashi::Meena);
    }

    #[test]
    fn tri_rasi_lords_match_the_tajaka_table() {
        assert_eq!(tri_rasi_lord(Rashi::Mesha, true), Graha::Sun);
        assert_eq!(tri_rasi_lord(Rashi::Mesha, false), Graha::Jupiter);
        assert_eq!(tri_rasi_lord(Rashi::Simha, false), Graha::Sun);
        assert_eq!(tri_rasi_lord(Rashi::Vrishchika, false), Graha::Venus);
        assert_eq!(tri_rasi_lord(Rashi::Meena, true), Graha::Moon);
    }

    #[test]
    fn day_chart_is_sun_above_the_horizon() {
        // Sun 90° behind the lagna sits on the MC side: day.
        assert!(is_day_chart(10.0, 100.0));
        // Sun 90° ahead of the lagna sits on the IC side: night.
        assert!(!is_day_chart(190.0, 100.0));
    }

    #[test]
    fn office_bearers_by_day_and_night() {
        // Lagna 5° Aries; Sun 280° (Capricorn, above the horizon): day.
        let b = office_bearers(Rashi::Karka, Rashi::Kanya, 5.0, 280.0, 50.0);
        assert!(b.day);
        assert_eq!(b.muntha_lord, Graha::Mercury);
        assert_eq!(b.janma_lagna_lord, Graha::Moon);
        assert_eq!(b.varsha_lagna_lord, Graha::Mars);
        assert_eq!(b.tri_rasi_lord, Graha::Sun);
        assert_eq!(b.dina_ratri_lord, Graha::Saturn);
        // Sun 100° (Cancer, below): night — the Moon (Taurus) rules.
        let n = office_bearers(Rashi::Karka, Rashi::Kanya, 5.0, 100.0, 50.0);
        assert!(!n.day);
        assert_eq!(n.tri_rasi_lord, Graha::Jupiter);
        assert_eq!(n.dina_ratri_lord, Graha::Venus);
    }
}
