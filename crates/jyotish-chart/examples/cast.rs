//! Cast a full chart from human-friendly birth data.
//!
//! Run with: `cargo run -p jyotish-chart --example cast`

use chrono_tz::Asia::Kolkata;
use jyotish_chart::{cast_chart, BirthData, Zone};
use jyotish_ephemeris::Settings;

fn dms(deg: f64) -> String {
    let x = deg.rem_euclid(30.0);
    let d = x.trunc() as i32;
    let m_full = (x - d as f64) * 60.0;
    let m = m_full.trunc() as i32;
    let s = ((m_full - m as f64) * 60.0).round() as i32;
    format!("{d:2}°{m:02}′{s:02}″")
}

fn main() {
    // Local wall-clock birth data — no manual UT conversion needed.
    let birth = BirthData {
        year: 1990,
        month: 3,
        day: 15,
        hour: 14,
        minute: 30,
        second: 0,
        zone: Zone::Iana(Kolkata),
        latitude: 28.6139,  // New Delhi
        longitude: 77.2090,
    };

    let chart = cast_chart(&birth, Settings::default()).unwrap();

    println!("Birth: 1990-03-15 14:30:00 Asia/Kolkata, New Delhi");
    println!("JD (UT): {:.5}   Ayanamsa: {}\n", chart.jd_ut, chart.settings.ayanamsa);

    let a = &chart.lagna;
    println!(
        "Lagna (Asc): {:<12} {}  [{} pada {}]\n",
        a.rashi.to_string(),
        dms(a.longitude),
        a.nakshatra.nakshatra,
        a.nakshatra.pada
    );

    println!("{:<8} {:<12} {:<11} {:<20} {}", "Graha", "Rashi", "Deg", "Nakshatra (pada)", "Motion");
    println!("{}", "-".repeat(64));
    for p in &chart.grahas {
        println!(
            "{:<8} {:<12} {:<11} {:<20} {}",
            p.graha.to_string(),
            p.rashi.to_string(),
            dms(p.degrees_in_rashi()),
            format!("{} ({})", p.nakshatra.nakshatra, p.nakshatra.pada),
            if p.retrograde { "℞ retro" } else { "direct" }
        );
    }
}
