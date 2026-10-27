//! Independent astronomical reference: NASA JPL Horizons API, geocenter,
//! observer quantity 31 (IAU 1976/1980 apparent ecliptic-of-date longitude).
//! Retrieved 2026-10-27 for four UT instants, with Horizons' DE441 source.
//! See https://ssd.jpl.nasa.gov/horizons/manual.html#observer-table-quantities
//! and https://ssd-api.jpl.nasa.gov/doc/horizons.html.
//!
//! The application deliberately uses geometric TRUEPOS while Horizons quantity
//! 31 is apparent (light time, deflection and aberration). Moshier vs DE441,
//! frame conventions, and pre-1962 UT1 also differ. These are therefore coarse
//! external sanity checks, not arcsecond certificates or identical conventions.
use jyotish_core::{Ayanamsa, Graha};
use jyotish_ephemeris::{graha_position, Settings, Source};

#[test]
fn tropical_planets_are_close_to_horizons_apparent_longitudes() {
    let cases: [(f64, [f64; 7]); 4] = [
        (2_415_020.5, [280.1532941, 272.4162663, 283.8676754, 258.9977026, 241.1358830, 306.3743725, 267.7167387]),
        (2_433_282.5, [280.0048301, 61.4154091, 182.2111967, 299.4472523, 306.5053249, 316.9794775, 169.4374218]),
        (2_451_544.5, [279.8592049, 217.2933209, 327.5754592, 271.1117994, 25.2331086, 240.9614017, 40.4058374]),
        (2_460_409.25, [19.3861885, 19.1832147, 343.0401557, 24.8070865, 49.0425280, 4.4271950, 344.4536677]),
    ];
    let settings = Settings { ayanamsa: Ayanamsa::Tropical, source: Source::Moshier, ..Settings::default() };
    let mut worst = (0.0_f64, 0.0_f64, Graha::Sun);
    for (jd, expected) in cases {
        for (body, want) in Graha::ALL[..7].iter().zip(expected) {
            let actual = graha_position(jd, *body, settings).unwrap().longitude;
            let diff = (actual - want + 180.0).rem_euclid(360.0) - 180.0;
            if diff.abs() > worst.0 { worst = (diff.abs(), jd, *body); }
            assert!(diff.abs() < 0.025, "JD {jd}, {body}: got {actual:.7}, Horizons apparent {want:.7}, difference {diff:.7} deg");
        }
    }
    eprintln!("Worst geometric/apparent difference: {:.3} arcsec (JD {}, {})", worst.0 * 3600.0, worst.1, worst.2);
}
