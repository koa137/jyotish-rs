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
use crate::rashi::Rashi;
use std::cmp::Ordering;

/// Which chara-karaka scheme to use (JHora's four).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KarakaScheme {
    /// Seven karakas: Sun … Saturn (no Rahu), no Pitrikaraka (K. N. Rao).
    Seven,
    /// Eight karakas: Sun … Rahu (the default), with Pitrikaraka.
    Eight,
    /// Seven karakas with the Putrakaraka merged into the Matrikaraka.
    SevenPkWithMk,
    /// Parasara's mixed 7/8 scheme (JHora's author's recommendation): seven,
    /// PK merged with MK, unless two planets share a degree — then eight with
    /// Rahu, each tie handing its earlier place to the natural karaka.
    Mixed,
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

/// The planets Sun..Saturn ranked by advancement (stable for ties), and
/// Rahu's reversed advancement.
fn ranked_seven(longitudes: &[f64; 9]) -> (Vec<(Graha, f64)>, f64) {
    let mut ranked: Vec<(Graha, f64)> = Graha::ALL[..7]
        .iter()
        .map(|&g| (g, longitudes[g.index()].rem_euclid(30.0)))
        .collect();
    ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(Ordering::Equal));
    (
        ranked,
        30.0 - longitudes[Graha::Rahu.index()].rem_euclid(30.0),
    )
}

/// JHora's comparison for the mixed scheme's natural karakas: more planets in
/// the sign, exalted, not debilitated, in moolatrikona, in own sign, then
/// further advanced; ties to `a`.
fn stronger_natural(longitudes: &[f64; 9], a: Graha, b: Graha) -> Graha {
    const EXALT: [usize; 7] = [0, 1, 9, 5, 3, 11, 6];
    const DEBIL: [usize; 7] = [6, 7, 3, 11, 9, 5, 0];
    const MT: [usize; 7] = [4, 1, 0, 5, 8, 6, 10];
    let sign = |g: Graha| (longitudes[g.index()].rem_euclid(360.0) / 30.0) as usize % 12;
    let count = |g: Graha| {
        longitudes
            .iter()
            .filter(|l| (l.rem_euclid(360.0) / 30.0) as usize % 12 == sign(g))
            .count()
    };
    let own = |g: Graha| Rashi::ALL[sign(g)].lord() == g;
    let tests: [&dyn Fn(Graha) -> i32; 5] = [
        &|g| count(g) as i32,
        &|g| (sign(g) == EXALT[g.index()]) as i32,
        &|g| (sign(g) != DEBIL[g.index()]) as i32,
        &|g| (sign(g) == MT[g.index()]) as i32,
        &|g| own(g) as i32,
    ];
    for t in tests {
        match t(a).cmp(&t(b)) {
            Ordering::Greater => return a,
            Ordering::Less => return b,
            Ordering::Equal => {}
        }
    }
    if longitudes[a.index()].rem_euclid(30.0) < longitudes[b.index()].rem_euclid(30.0) {
        b
    } else {
        a
    }
}

/// The karakas in rank order (AK first): each slot's abbreviation and graha.
/// A graha can fill two slots (the PK merged with the MK, or a natural
/// karaka standing in after a tie).
pub fn karaka_slots(longitudes: &[f64; 9], scheme: KarakaScheme) -> Vec<(&'static str, Graha)> {
    let (ranked, rahu) = ranked_seven(longitudes);
    let seven: Vec<Graha> = ranked.iter().map(|r| r.0).collect();
    let eight = || -> Vec<Graha> {
        let at = ranked.iter().position(|r| r.1 < rahu).unwrap_or(7);
        let mut v = seven.clone();
        v.insert(at, Graha::Rahu);
        v
    };
    let merged = |v: &[Graha]| -> Vec<(&'static str, Graha)> {
        vec![
            ("AK", v[0]),
            ("AmK", v[1]),
            ("BK", v[2]),
            ("MK", v[3]),
            ("PiK", v[4]),
            ("PK", v[3]),
            ("GK", v[5]),
            ("DK", v[6]),
        ]
    };
    match scheme {
        KarakaScheme::Eight => KARAKAS_8.iter().copied().zip(eight()).collect(),
        KarakaScheme::Seven => KARAKAS_7.iter().copied().zip(seven).collect(),
        KarakaScheme::SevenPkWithMk => merged(&seven),
        KarakaScheme::Mixed => {
            let deg = |g: Graha| {
                if g == Graha::Rahu {
                    rahu
                } else {
                    longitudes[g.index()].rem_euclid(30.0)
                }
            };
            let tie = seven
                .windows(2)
                .any(|w| deg(w[0]).floor() == deg(w[1]).floor());
            if !tie {
                return merged(&seven);
            }
            // Natural karakas for the AmK..DK places.
            let natural = [
                Graha::Mercury,
                Graha::Mars,
                stronger_natural(longitudes, Graha::Moon, Graha::Mars),
                stronger_natural(longitudes, Graha::Sun, Graha::Venus),
                Graha::Saturn,
                Graha::Mercury,
                Graha::Venus,
            ];
            let mut v = eight();
            for i in 0..6 {
                if deg(v[i + 2]).floor() == deg(v[i + 1]).floor() {
                    v[i + 2] = v[i + 1];
                    v[i + 1] = natural[i];
                }
            }
            KARAKAS_8.iter().copied().zip(v).collect()
        }
    }
}

/// Assign each graha its chara karaka(s) from the D1 (Rasi) sidereal
/// longitudes, as JHora labels them (e.g. "MK/PK" for a graha holding two).
///
/// `longitudes` is indexed by [`Graha::index`] (Sun = 0 … Ketu = 8), in degrees.
/// The returned array is likewise graha-indexed: `None` for grahas without a
/// karaka (Ketu always; Rahu in the seven-karaka schemes).
pub fn chara_karakas(longitudes: &[f64; 9], scheme: KarakaScheme) -> [Option<String>; 9] {
    let mut out: [Option<String>; 9] = Default::default();
    for (abbr, g) in karaka_slots(longitudes, scheme) {
        let slot = &mut out[g.index()];
        *slot = Some(match slot.take() {
            Some(prev) => format!("{prev}/{abbr}"),
            None => abbr.to_string(),
        });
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
        assert_eq!(k[Graha::Rahu.index()].as_deref(), Some("AK"));
        assert_eq!(k[Graha::Mercury.index()].as_deref(), Some("AmK"));
        assert_eq!(k[Graha::Moon.index()].as_deref(), Some("BK"));
        assert_eq!(k[Graha::Jupiter.index()].as_deref(), Some("MK"));
        assert_eq!(k[Graha::Saturn.index()].as_deref(), Some("PiK"));
        assert_eq!(k[Graha::Sun.index()].as_deref(), Some("PK"));
        assert_eq!(k[Graha::Venus.index()].as_deref(), Some("GK"));
        assert_eq!(k[Graha::Mars.index()].as_deref(), Some("DK"));
        // Ketu is never a chara karaka.
        assert_eq!(k[Graha::Ketu.index()].as_deref(), None);
    }

    #[test]
    fn seven_scheme_excludes_rahu_and_has_no_pitrikaraka() {
        let l = lons([10.0, 20.0, 5.0, 25.0, 15.0, 8.0, 12.0, 2.0, 18.0]);
        let k = chara_karakas(&l, KarakaScheme::Seven);
        // Rahu and Ketu excluded; rank Su..Sa by degree:
        // Mercury 25, Moon 20, Jupiter 15, Saturn 12, Sun 10, Venus 8, Mars 5.
        assert_eq!(k[Graha::Mercury.index()].as_deref(), Some("AK"));
        assert_eq!(k[Graha::Moon.index()].as_deref(), Some("AmK"));
        assert_eq!(k[Graha::Jupiter.index()].as_deref(), Some("BK"));
        assert_eq!(k[Graha::Saturn.index()].as_deref(), Some("MK"));
        assert_eq!(k[Graha::Sun.index()].as_deref(), Some("PK")); // no PiK in the 7-scheme
        assert_eq!(k[Graha::Venus.index()].as_deref(), Some("GK"));
        assert_eq!(k[Graha::Mars.index()].as_deref(), Some("DK"));
        assert_eq!(k[Graha::Rahu.index()].as_deref(), None);
        assert_eq!(k[Graha::Ketu.index()].as_deref(), None);
        // Exactly seven karakas assigned.
        assert_eq!(k.iter().filter(|x| x.is_some()).count(), 7);
    }

    #[test]
    fn merged_and_mixed_schemes() {
        // Distinct degrees: Mercury 25, Moon 20, Jupiter 15, Saturn 12, Sun 10,
        // Venus 8, Mars 5 — the merged scheme makes Saturn both MK and PK.
        let l = lons([10.0, 20.0, 5.0, 25.0, 15.0, 8.0, 12.0, 2.0, 18.0]);
        for scheme in [KarakaScheme::SevenPkWithMk, KarakaScheme::Mixed] {
            let k = chara_karakas(&l, scheme);
            assert_eq!(k[Graha::Saturn.index()].as_deref(), Some("MK/PK"));
            assert_eq!(k[Graha::Sun.index()].as_deref(), Some("PiK"));
            assert_eq!(k[Graha::Rahu.index()], None);
        }
        // Moon 20.3 and Jupiter 20.7 share a degree: eight karakas with Rahu
        // (28°), Mercury 25 AK... the tie hands Moon's place to its natural
        // karaka and moves the Moon down.
        let l = lons([10.0, 20.7, 5.0, 25.0, 20.3, 8.0, 12.0, 2.0, 18.0]);
        let slots = karaka_slots(&l, KarakaScheme::Mixed);
        assert_eq!(slots.len(), 8);
        assert_eq!(slots[0], ("AK", Graha::Rahu));
        assert_eq!(slots[1], ("AmK", Graha::Mercury));
        // Moon (BK) and Jupiter (MK) tie: BK goes to the natural BK (Mars),
        // the Moon becomes MK.
        assert_eq!(slots[2], ("BK", Graha::Mars));
        assert_eq!(slots[3], ("MK", Graha::Moon));
    }

    #[test]
    fn full_names_resolve() {
        assert_eq!(karaka_full_name("AK"), "Atmakaraka");
        assert_eq!(karaka_full_name("DK"), "Darakaraka");
    }
}
