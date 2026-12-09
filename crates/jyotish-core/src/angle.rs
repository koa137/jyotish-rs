//! Angular helpers.
//!
//! Ecliptic longitudes in jyotish are expressed in degrees within the sidereal
//! zodiac, `[0, 360)`. These helpers keep angle arithmetic honest.

/// Normalize an angle in degrees to the half-open range `[0, 360)`.
///
/// ```
/// use jyotish_core::normalize_degrees;
/// assert_eq!(normalize_degrees(370.0), 10.0);
/// assert_eq!(normalize_degrees(-10.0), 350.0);
/// assert_eq!(normalize_degrees(360.0), 0.0);
/// // A tiny negative (e.g. tropical minus ayanamsa at 0° Aries) wraps into
/// // range rather than rounding up to 360.
/// assert!(normalize_degrees(-1e-15) < 360.0);
/// ```
pub fn normalize_degrees(deg: f64) -> f64 {
    let r = deg % 360.0;
    let r = if r < 0.0 { r + 360.0 } else { r };
    // -1e-15 + 360.0 rounds to exactly 360.0, outside the range.
    if r >= 360.0 {
        0.0
    } else {
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_positive_and_negative() {
        assert_eq!(normalize_degrees(0.0), 0.0);
        assert_eq!(normalize_degrees(359.9), 359.9);
        assert_eq!(normalize_degrees(360.0), 0.0);
        assert_eq!(normalize_degrees(720.5), 0.5);
        assert_eq!(normalize_degrees(-1.0), 359.0);
        assert_eq!(normalize_degrees(-360.0), 0.0);
    }
}
