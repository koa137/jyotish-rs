//! Graha dignity — the state a planet holds by virtue of the sign it occupies:
//! exaltation, debilitation, moolatrikona, own sign, or (for the rest) the
//! compound relationship with that sign's lord. Plus combustion (asta), the
//! separate overlay for a planet too near the Sun. Constants ported from
//! PVR Rao's PyJHora.

use crate::friendship::compound_relationship;
use crate::graha::Graha;
use crate::rashi::Rashi;

/// A planet's dignity in its sign, strongest (exalted) to weakest (worst-enemy
/// sign). The friend/enemy grades use the *compound* (chart-specific)
/// relationship with the sign's lord, matching JHora's aspect-table legend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dignity {
    Exalted,
    Moolatrikona,
    Own,
    BestFriendSign,
    FriendSign,
    NeutralSign,
    EnemySign,
    WorstEnemySign,
    Debilitated,
}

impl Dignity {
    /// A stable machine string for the UI to key its glyph/colour on.
    pub fn code(self) -> &'static str {
        match self {
            Dignity::Exalted => "exalted",
            Dignity::Moolatrikona => "moolatrikona",
            Dignity::Own => "own",
            Dignity::BestFriendSign => "best_friend",
            Dignity::FriendSign => "friend",
            Dignity::NeutralSign => "neutral",
            Dignity::EnemySign => "enemy",
            Dignity::WorstEnemySign => "worst_enemy",
            Dignity::Debilitated => "debilitated",
        }
    }
}

// Natural strength of each graha (rows Su..Ke) in each sign (cols Ar..Pi):
// 5 own · 4 exalted · 3 friend · 2 neutral · 1 enemy · 0 debilitated.
const HSTR: [[u8; 12]; 9] = [
    [4, 1, 2, 2, 5, 2, 0, 3, 3, 1, 1, 3], // Sun
    [2, 4, 3, 5, 3, 3, 2, 0, 2, 2, 2, 2], // Moon
    [5, 2, 1, 0, 3, 1, 2, 5, 3, 4, 2, 3], // Mars
    [2, 3, 5, 1, 3, 5, 3, 2, 2, 2, 2, 0], // Mercury
    [3, 1, 1, 4, 3, 3, 1, 3, 5, 0, 2, 5], // Jupiter
    [2, 5, 3, 1, 1, 0, 5, 2, 3, 3, 3, 4], // Venus
    [0, 3, 3, 1, 1, 3, 4, 1, 2, 5, 5, 2], // Saturn
    [1, 4, 4, 1, 1, 3, 3, 0, 0, 3, 1, 3], // Rahu
    [1, 0, 0, 1, 1, 3, 3, 4, 4, 3, 1, 3], // Ketu
];

// Moolatrikona zone (sign, start°, end°) for Sun..Saturn; the nodes have none.
const MOOLA: [Option<(usize, f64, f64)>; 9] = [
    Some((4, 0.0, 20.0)),  // Sun — Leo 0–20
    Some((1, 3.0, 30.0)),  // Moon — Taurus 3–30
    Some((0, 0.0, 12.0)),  // Mars — Aries 0–12
    Some((5, 15.0, 20.0)), // Mercury — Virgo 15–20
    Some((8, 0.0, 10.0)),  // Jupiter — Sagittarius 0–10
    Some((6, 0.0, 15.0)),  // Venus — Libra 0–15
    Some((10, 0.0, 20.0)), // Saturn — Aquarius 0–20
    None,
    None,
];

// Combustion orb from the Sun (degrees) for Moon..Saturn; 0 = never combust.
const COMB_ORB: [f64; 9] = [0.0, 12.0, 17.0, 14.0, 10.0, 11.0, 15.0, 0.0, 0.0];

/// The natural (chart-independent) strength of `planet` in `sign`:
/// 5 own · 4 exalted · 3 friend · 2 neutral · 1 enemy · 0 debilitated.
pub fn natural_strength(planet: Graha, sign: Rashi) -> u8 {
    HSTR[planet.index()][sign.index()]
}

/// The dignity of `planet`, given every graha's sign (`signs`, in `Graha::ALL`
/// order) and the planet's degree within its sign. Moolatrikona (sign + degree)
/// outranks own/exalted; the friend/enemy grades fall back to the compound
/// relationship with the sign lord.
pub fn dignity(planet: Graha, signs: &[usize; 9], degree_in_sign: f64) -> Dignity {
    let p = planet.index();
    let s = signs[p];
    if let Some((ms, start, end)) = MOOLA[p] {
        if s == ms && degree_in_sign >= start && degree_in_sign <= end {
            return Dignity::Moolatrikona;
        }
    }
    // Virgo is Mercury's sign of exaltation as well as its own: exalted over
    // its exaltation degrees (0–15°, deep at 15°), moolatrikona 15–20° (above),
    // own beyond. The sign table alone would say own throughout.
    if planet == Graha::Mercury && s == 5 && degree_in_sign < 15.0 {
        return Dignity::Exalted;
    }
    match HSTR[p][s] {
        4 => Dignity::Exalted,
        0 => Dignity::Debilitated,
        5 => Dignity::Own,
        _ => match compound_relationship(planet, Rashi::ALL[s].lord(), signs).code() {
            4 => Dignity::BestFriendSign,
            3 => Dignity::FriendSign,
            2 => Dignity::NeutralSign,
            1 => Dignity::EnemySign,
            _ => Dignity::WorstEnemySign,
        },
    }
}

/// Whether `planet` is combust (asta) — within its orb of the Sun. Only the
/// five tara-grahas and the Moon can be combust; the Sun and nodes never are.
pub fn is_combust(planet: Graha, longitude: f64, sun_longitude: f64) -> bool {
    let orb = COMB_ORB[planet.index()];
    if orb == 0.0 {
        return false;
    }
    let sep = ((longitude - sun_longitude + 180.0).rem_euclid(360.0) - 180.0).abs();
    sep < orb
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mercury_in_virgo_exalted_then_moolatrikona_then_own() {
        let mut signs = [0usize; 9];
        signs[Graha::Mercury.index()] = 5; // Virgo
        assert_eq!(dignity(Graha::Mercury, &signs, 10.0), Dignity::Exalted);
        assert_eq!(dignity(Graha::Mercury, &signs, 14.99), Dignity::Exalted);
        assert_eq!(dignity(Graha::Mercury, &signs, 15.0), Dignity::Moolatrikona);
        assert_eq!(dignity(Graha::Mercury, &signs, 20.0), Dignity::Moolatrikona);
        assert_eq!(dignity(Graha::Mercury, &signs, 25.0), Dignity::Own);
    }

    #[test]
    fn dignity_matches_pyjhora_chennai() {
        let lon: [f64; 9] = [
            232.7004, 188.0946, 146.6749, 251.0716, 266.9632, 204.8523, 337.9424, 162.8372,
            342.8372,
        ];
        let mut signs = [0usize; 9];
        for i in 0..9 {
            signs[i] = (lon[i] / 30.0).floor() as usize % 12;
        }
        // Compound-based griha per JHora: Sun & Mars sit in best-friend signs,
        // Moon & Mercury in enemy signs, Jupiter & Venus own theirs, the rest
        // in friend signs. None exalted/debilitated/moolatrikona/combust here.
        let want = [
            "best_friend",
            "enemy",
            "best_friend",
            "enemy",
            "own",
            "own",
            "friend",
            "friend",
            "friend",
        ];
        for i in 0..9 {
            let d = dignity(Graha::ALL[i], &signs, lon[i] % 30.0);
            assert_eq!(d.code(), want[i], "planet {i}");
            assert!(!is_combust(Graha::ALL[i], lon[i], lon[0]), "planet {i} combust");
        }
    }
}
