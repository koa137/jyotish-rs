//! Prints a full sidereal graha chart for a fixed sample moment/place.
//!
//! Run with: `cargo run -p jyotish-ephemeris --example chart`

use jyotish_ephemeris::{compute_grahas, julian_day_ut, lagna, Settings};

fn dms(deg: f64) -> String {
    let d = deg.trunc() as i32;
    let m_full = (deg - d as f64) * 60.0;
    let m = m_full.trunc() as i32;
    let s = ((m_full - m as f64) * 60.0).round() as i32;
    format!("{d:2}°{m:02}′{s:02}″")
}

fn main() {
    // 2000-01-01 12:00 UT, New Delhi (28.6139°N, 77.2090°E).
    let jd = julian_day_ut(2000, 1, 1, 12, 0, 0.0);
    let (lat, lon) = (28.6139, 77.2090);
    let settings = Settings::default();

    println!("Sidereal chart — 2000-01-01 12:00 UT, New Delhi");
    println!("Ayanamsa: {}   Node model: mean\n", settings.ayanamsa);

    let asc = lagna(jd, lat, lon, settings).unwrap();
    println!(
        "Lagna (Asc): {:<11} {}  [{} pada {}]\n",
        asc.rashi.to_string(),
        dms(asc.longitude.rem_euclid(30.0)),
        asc.nakshatra.nakshatra,
        asc.nakshatra.pada
    );

    println!(
        "{:<8} {:<12} {:<10} {:<20} {}",
        "Graha", "Rashi", "Deg", "Nakshatra (pada)", "Motion"
    );
    println!("{}", "-".repeat(64));
    for p in compute_grahas(jd, settings).unwrap() {
        println!(
            "{:<8} {:<12} {:<10} {:<20} {}",
            p.graha.to_string(),
            p.rashi.to_string(),
            dms(p.degrees_in_rashi()),
            format!("{} ({})", p.nakshatra.nakshatra, p.nakshatra.pada),
            if p.retrograde { "℞ retro" } else { "direct" }
        );
    }
}
