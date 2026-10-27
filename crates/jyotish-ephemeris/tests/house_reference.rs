//! Cross-check Rust house-system wiring against static PySwissEph fixtures.
//! This is a cross-language wrapper comparison using the SAME Swiss Ephemeris
//! 2.10.03 C implementation, not an independent astronomical oracle. Inputs,
//! choices and reproducible fixture generation are in `fixtures/`.
use jyotish_core::Ayanamsa;
use jyotish_ephemeris::{house_cusps, HouseSystem, Settings, Source};

#[test]
fn pyswisseph_cusps_across_dates_locations_systems_and_zodiacs() {
    let csv = include_str!("fixtures/pyswisseph_houses_2_10_03.csv");
    let mut rows = 0;
    let mut worst = 0.0_f64;
    for row in csv.lines().skip(1) {
        let f: Vec<_> = row.split(',').collect();
        assert_eq!(f.len(), 22, "malformed fixture: {row}");
        let num = |i: usize| f[i].parse::<f64>().unwrap();
        let ayanamsa = match f[4] {
            "Tropical" => Ayanamsa::Tropical, "Lahiri" => Ayanamsa::Lahiri,
            "PushyaPaksha" => Ayanamsa::PushyaPaksha, "Krishnamurti" => Ayanamsa::Krishnamurti,
            x => panic!("unknown fixture zodiac {x}"),
        };
        let system = match f[5] {
            "placidus" => HouseSystem::Placidus, "koch" => HouseSystem::Koch,
            "porphyry" => HouseSystem::Porphyry, "regiomontanus" => HouseSystem::Regiomontanus,
            "campanus" => HouseSystem::Campanus, "equal" => HouseSystem::Equal,
            "whole" => HouseSystem::WholeSign, "alcabitius" => HouseSystem::Alcabitius,
            "morinus" => HouseSystem::Morinus, "topocentric" => HouseSystem::Topocentric,
            "vehlow" => HouseSystem::Vehlow, x => panic!("unknown fixture system {x}"),
        };
        let settings = Settings { ayanamsa, source: Source::Moshier, ..Settings::default() };
        let houses = house_cusps(num(1), num(2), num(3), settings, system)
            .unwrap_or_else(|e| panic!("{} {} {}: {e}", f[0], f[4], f[5]));
        let actual = houses.cusps.into_iter().chain([houses.ascendant, houses.midheaven, houses.armc, houses.vertex]);
        for (i, (got, want)) in actual.zip((6..22).map(num)).enumerate() {
            let diff = (got - want + 180.0).rem_euclid(360.0) - 180.0;
            worst = worst.max(diff.abs());
            assert!(diff.abs() < 0.0001, "{} {} {} field {i}: got {got:.8}, expected {want:.8}, diff {diff:.8}", f[0], f[4], f[5]);
        }
        rows += 1;
    }
    assert_eq!(rows, 176);
    eprintln!("Compared {rows} PySwissEph house cases; worst difference {:.3} arcsec", worst * 3600.0);

    // Swiss Ephemeris reports an error when Placidus/Koch falls back at this
    // polar location; our wrapper must expose it rather than relabel Porphyry.
    // https://www.astro.com/swisseph/swisseph.htm section 6.4
    let settings = Settings { ayanamsa: Ayanamsa::Tropical, source: Source::Moshier, ..Settings::default() };
    for system in [HouseSystem::Placidus, HouseSystem::Koch] {
        assert!(house_cusps(2_460_482.0, 69.6492, 18.9553, settings, system).is_err(), "{system:?}");
    }
}
