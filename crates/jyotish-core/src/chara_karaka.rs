//! Jaimini chara karakas — the movable significators.
//!
//! Each participating graha is ranked by its **advancement** (degrees traversed
//! into its sign); the highest is the Atmakaraka, the next the Amatyakaraka, and
//! so on. Rahu's advancement is reversed (`30° − degree`) because it moves
//! retrograde. Two schemes are in use:
//!
//! - **Eight** karakas (Sun … Rahu, Ketu excluded) — PyJHora's / JHora's default.
//! - **Seven** karakas (Sun … Saturn, Rahu and Ketu excluded) — the classical
//!   variant, which also drops the Pitrikaraka.
//!
//! Ported from PVR Rao's PyJHora (`house.chara_karakas`), so results match JHora.

use crate::graha::Graha;
use std::cmp::Ordering;

/// Which chara-karaka scheme to use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KarakaScheme {
    /// Seven karakas: Sun … Saturn (no Rahu), no Pitrikaraka.
    Seven,
    /// Eight karakas: Sun … Rahu (the default), with Pitrikaraka.
    Eight,
}

/// The eight karaka abbreviations in rank order (Atma → Dara).
pub const KARAKAS_8: [&str; 8] = ["AK", "AmK", "BK", "MK", "PiK", "PK", "GK", "DK"];
/// The seven karaka abbreviations in rank order (no Pitrikaraka).
pub const KARAKAS_7: [&str; 7] = ["AK", "AmK", "BK", "MK", "PK", "GK", "DK"];

/// The full name for a karaka abbreviation (for tooltips/labels).
pub fn karaka_full_name(abbr: &str) -> &'static str {
    match abbr {
        "AK" => "Atmakaraka",
        "AmK" => "Amatyakaraka",
        "BK" => "Bhratrikaraka",
        "MK" => "Matrikaraka",
        "PiK" => "Pitrikaraka",
        "PK" => "Putrakaraka",
        "GK" => "Gnatikaraka",
        "DK" => "Darakaraka",
        _ => "",
    }
}

/// The grahas that participate in each scheme, in graha-index order.
fn participants(scheme: KarakaScheme) -> &'static [Graha] {
    use Graha::*;
    match scheme {
        KarakaScheme::Seven => &[Sun, Moon, Mars, Mercury, Jupiter, Venus, Saturn],
        KarakaScheme::Eight => &[Sun, Moon, Mars, Mercury, Jupiter, Venus, Saturn, Rahu],
    }
}

/// Assign each graha its chara karaka from the D1 (Rasi) sidereal longitudes.
///
/// `longitudes` is indexed by [`Graha::index`] (Sun = 0 … Ketu = 8), in degrees.
/// The returned array is likewise graha-indexed: `None` for grahas that don't
/// take a karaka in this scheme (Ketu always; Rahu in the seven-karaka scheme).
pub fn chara_karakas(longitudes: &[f64; 9], scheme: KarakaScheme) -> [Option<&'static str>; 9] {
    // Advancement into the sign; Rahu counts backward (it is retrograde).
    let mut ranked: Vec<(Graha, f64)> = participants(scheme)
        .iter()
        .map(|&g| {
            let deg = longitudes[g.index()].rem_euclid(30.0);
            let advancement = if g == Graha::Rahu { 30.0 - deg } else { deg };
            (g, advancement)
        })
        .collect();
    // Descending by advancement; the sort is stable, so ties keep graha order
    // (matching PyJHora's stable `sorted(..., reverse=True)`).
    ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(Ordering::Equal));

    let names: &[&'static str] = match scheme {
        KarakaScheme::Seven => &KARAKAS_7,
        KarakaScheme::Eight => &KARAKAS_8,
    };
    let mut out: [Option<&'static str>; 9] = [None; 9];
    for (rank, (graha, _)) in ranked.iter().enumerate() {
        out[graha.index()] = Some(names[rank]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // Longitudes keyed by Graha::index (Sun=0 … Ketu=8), in degrees.
    fn lons(degrees_in_sign: [f64; 9]) -> [f64; 9] {
        // Put each body in a different sign to prove only the in-sign degree matters.
        std::array::from_fn(|i| i as f64 * 30.0 + degrees_in_sign[i])
    }

    #[test]
    fn eight_scheme_ranks_by_advancement_with_rahu_reversed() {
        // Degrees within sign: Su..Ke.
        // Rahu at 2° reverses to 28°, making it the strongest (Atmakaraka).
        let l = lons([10.0, 20.0, 5.0, 25.0, 15.0, 8.0, 12.0, 2.0, 18.0]);
        let k = chara_karakas(&l, KarakaScheme::Eight);
        // Order by advancement (desc): Rahu 28, Mercury 25, Moon 20, Jupiter 15,
        // Saturn 12, Sun 10, Venus 8, Mars 5. Ketu excluded.
        assert_eq!(k[Graha::Rahu.index()], Some("AK"));
        assert_eq!(k[Graha::Mercury.index()], Some("AmK"));
        assert_eq!(k[Graha::Moon.index()], Some("BK"));
        assert_eq!(k[Graha::Jupiter.index()], Some("MK"));
        assert_eq!(k[Graha::Saturn.index()], Some("PiK"));
        assert_eq!(k[Graha::Sun.index()], Some("PK"));
        assert_eq!(k[Graha::Venus.index()], Some("GK"));
        assert_eq!(k[Graha::Mars.index()], Some("DK"));
        // Ketu is never a chara karaka.
        assert_eq!(k[Graha::Ketu.index()], None);
    }

    #[test]
    fn seven_scheme_excludes_rahu_and_has_no_pitrikaraka() {
        let l = lons([10.0, 20.0, 5.0, 25.0, 15.0, 8.0, 12.0, 2.0, 18.0]);
        let k = chara_karakas(&l, KarakaScheme::Seven);
        // Rahu and Ketu excluded; rank Su..Sa by degree:
        // Mercury 25, Moon 20, Jupiter 15, Saturn 12, Sun 10, Venus 8, Mars 5.
        assert_eq!(k[Graha::Mercury.index()], Some("AK"));
        assert_eq!(k[Graha::Moon.index()], Some("AmK"));
        assert_eq!(k[Graha::Jupiter.index()], Some("BK"));
        assert_eq!(k[Graha::Saturn.index()], Some("MK"));
        assert_eq!(k[Graha::Sun.index()], Some("PK")); // no PiK in the 7-scheme
        assert_eq!(k[Graha::Venus.index()], Some("GK"));
        assert_eq!(k[Graha::Mars.index()], Some("DK"));
        assert_eq!(k[Graha::Rahu.index()], None);
        assert_eq!(k[Graha::Ketu.index()], None);
        // Exactly seven karakas assigned.
        assert_eq!(k.iter().filter(|x| x.is_some()).count(), 7);
    }

    #[test]
    fn full_names_resolve() {
        assert_eq!(karaka_full_name("AK"), "Atmakaraka");
        assert_eq!(karaka_full_name("DK"), "Darakaraka");
    }
}
