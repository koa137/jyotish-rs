//! Verification against Jagannatha Hora, the reference this codebase treats as
//! its arbiter for jyotish conventions.
//!
//! JHora reports **true (geometric)** positions — light-time, aberration and
//! gravitational deflection removed — not the apparent positions the Swiss
//! Ephemeris returns by default. Two charts fourteen years and fifteen degrees
//! of latitude apart pin that down: under the apparent convention every body is
//! wrong by 5–50 arcseconds in a pattern that follows neither speed nor
//! ayanamsa, and under the true convention all of them land within an
//! arcsecond.
//!
//! Both charts use True Pushya, since that is what they were captured with,
//! and the bundled Swiss Ephemeris data files — the configuration the app
//! actually ships, so the test measures what users get. The `.se1` files are
//! tracked in this repo (see `.gitignore`), so this needs no setup.
//!
//! The lagna follows JHora's own formula — the tropical ascendant less the
//! planets' ayanamsa, plus the nutation in longitude — which differs from the
//! Swiss Ephemeris sidereal ascendant by up to ~30" (the nutation twice over).
//! [`jhora_lagna`] pins it on three charts whose nutation runs from -16" to +17".

use jyotish_chart::{cast_chart, BirthData, Zone};
use jyotish_core::{Ayanamsa, Graha};
use jyotish_ephemeris::{set_ephemeris_path, NodeModel, Settings, Source};
use std::sync::Once;

/// Every body matches within this. The observed worst case is the true node at
/// 0.43"; the seven planets agree to better than 0.05". A bound this tight is
/// the point of the test — under the apparent convention the same bodies are
/// out by 5–50", so there is no tolerance at which both conventions pass.
const TOL_ARCSEC: f64 = 1.0;

static EPHE: Once = Once::new();

/// Point the Swiss Ephemeris at the data files bundled for the desktop app.
/// `set_ephemeris_path` writes process-global state in the C library, so it is
/// done once even though the tests in this binary run in parallel.
fn init_ephemeris() {
    EPHE.call_once(|| {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../desktop/src-tauri/ephe")
            .canonicalize()
            .expect("bundled ephe directory resolves");
        assert!(
            dir.join("semo_18.se1").is_file(),
            "Swiss Ephemeris data files missing from {}; they are tracked in \
             this repo, so a checkout should have them",
            dir.display()
        );
        set_ephemeris_path(dir.to_str().expect("ephe path is valid UTF-8"));
    });
}

fn settings() -> Settings {
    Settings {
        ayanamsa: Ayanamsa::PushyaPaksha,
        nakshatra_ayanamsa: None,
        // JHora reports the true (osculating) node.
        node: NodeModel::True,
        // The configuration the app ships: full Swiss Ephemeris data files.
        source: Source::SwissWithFallback,
        ..Settings::default()
    }
}

/// Sidereal longitude from a sign index (0 = Aries) and d°m's".
fn deg(sign: f64, d: f64, m: f64, s: f64) -> f64 {
    sign * 30.0 + d + m / 60.0 + s / 3600.0
}

/// Smallest signed separation a - b, in arcseconds.
fn sep_arcsec(a: f64, b: f64) -> f64 {
    let mut d = (a - b) % 360.0;
    if d > 180.0 {
        d -= 360.0;
    } else if d <= -180.0 {
        d += 360.0;
    }
    d * 3600.0
}

fn assert_chart(ctx: &str, bd: &BirthData, expected: &[(Graha, f64)]) {
    init_ephemeris();
    let chart = cast_chart(bd, settings()).expect("chart casts");
    for (graha, want) in expected {
        let got = chart
            .grahas
            .iter()
            .find(|p| p.graha == *graha)
            .unwrap_or_else(|| panic!("{ctx}: {graha} missing"))
            .longitude;
        let diff = sep_arcsec(got, *want);
        assert!(
            diff.abs() <= TOL_ARCSEC,
            "{ctx}: {graha} at {got:.6}°, JHora {want:.6}° (diff {diff:+.2}\", tol {TOL_ARCSEC}\")",
        );
    }
}

/// Swindon, 2000-09-10 15:25 BST, 51N31'00 1W47'00.
#[test]
fn jhora_swindon_2000() {
    let bd = BirthData {
        year: 2000,
        month: 9,
        day: 10,
        hour: 15,
        minute: 25,
        second: 0,
        zone: Zone::Iana("Europe/London".parse().unwrap()),
        latitude: 51.0 + 31.0 / 60.0,
        longitude: -(1.0 + 47.0 / 60.0),
    };
    assert_chart(
        "Swindon 2000",
        &bd,
        &[
            (Graha::Sun, deg(4.0, 25.0, 27.0, 8.28)),
            (Graha::Moon, deg(9.0, 19.0, 1.0, 30.43)),
            (Graha::Mars, deg(4.0, 3.0, 13.0, 45.93)),
            (Graha::Mercury, deg(5.0, 11.0, 37.0, 4.40)),
            (Graha::Jupiter, deg(1.0, 17.0, 55.0, 2.62)),
            (Graha::Venus, deg(5.0, 20.0, 6.0, 2.09)),
            (Graha::Saturn, deg(1.0, 8.0, 14.0, 53.46)),
            (Graha::Rahu, deg(3.0, 0.0, 40.0, 12.68)),
            (Graha::Ketu, deg(9.0, 0.0, 40.0, 12.68)),
        ],
    );
}

/// Charleston, 1996-12-11 01:11 EST, 36N07'12 77W22'33.
#[test]
fn jhora_charleston_1996() {
    let bd = BirthData {
        year: 1996,
        month: 12,
        day: 11,
        hour: 1,
        minute: 11,
        second: 0,
        zone: Zone::Iana("America/New_York".parse().unwrap()),
        latitude: 36.0 + 7.0 / 60.0 + 12.0 / 3600.0,
        longitude: -(77.0 + 22.0 / 60.0 + 33.0 / 3600.0),
    };
    assert_chart(
        "Charleston 1996",
        &bd,
        &[
            (Graha::Sun, deg(7.0, 26.0, 48.0, 48.20)),
            (Graha::Moon, deg(8.0, 4.0, 14.0, 49.88)),
            (Graha::Mars, deg(4.0, 28.0, 28.0, 51.24)),
            (Graha::Mercury, deg(8.0, 16.0, 30.0, 28.33)),
            (Graha::Jupiter, deg(8.0, 27.0, 49.0, 59.38)),
            (Graha::Venus, deg(6.0, 29.0, 53.0, 11.93)),
            (Graha::Saturn, deg(11.0, 7.0, 59.0, 4.72)),
            (Graha::Rahu, deg(5.0, 12.0, 14.0, 1.33)),
            (Graha::Ketu, deg(11.0, 12.0, 14.0, 1.33)),
        ],
    );
}

/// JHora's lagna (True Pushya / Lahiri, Swindon 51N31'03 1W47'56): the
/// tropical ascendant less the planets' ayanamsa, plus the nutation.
#[test]
fn jhora_lagna() {
    init_ephemeris();
    let place = |year, month, day, hour, offset_minutes| BirthData {
        year,
        month,
        day,
        hour,
        minute: 0,
        second: 0,
        zone: Zone::FixedMinutes(offset_minutes),
        latitude: 51.0 + 31.0 / 60.0 + 3.0 / 3600.0,
        longitude: -(1.0 + 47.0 / 60.0 + 56.0 / 3600.0),
    };
    for (ctx, bd, want) in [
        ("2010-06-21 12:00 BST", place(2010, 6, 21, 12, 60), deg(4.0, 24.0, 58.0, 5.28)),
        ("1987-03-01 12:00 GMT", place(1987, 3, 1, 12, 0), deg(2.0, 16.0, 11.0, 38.30)),
    ] {
        let chart = cast_chart(&bd, settings()).unwrap();
        let diff = (chart.lagna.longitude - want) * 3600.0;
        assert!(
            diff.abs() <= TOL_ARCSEC,
            "{ctx}: lagna {:.6}°, JHora {want:.6}° (diff {diff:+.2}\")",
            chart.lagna.longitude
        );
    }
}
