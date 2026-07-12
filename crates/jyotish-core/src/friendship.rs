//! Planetary friendship — the compound (pancha-dha) relationship a graha holds
//! toward another: naisargika (natural, fixed) blended with tatkalika
//! (temporary, position-based). This is what colours JHora's aspect table.
//! Ported from PVR Rao's PyJHora (`house._get_compound_relationships_of_planets`).

use crate::graha::Graha;

/// Compound relationship level, worst enemy → best friend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Relationship {
    /// Adhisatru — natural enemy *and* temporary enemy.
    WorstEnemy = 0,
    /// Satru — natural neutral, temporary enemy.
    Enemy = 1,
    /// Sama — mixed (natural friend + temp enemy, or natural enemy + temp friend).
    Neutral = 2,
    /// Mitra — natural neutral, temporary friend.
    Friend = 3,
    /// Adhimitra — natural friend *and* temporary friend.
    BestFriend = 4,
}

impl Relationship {
    /// The 0..=4 code JHora uses (worst enemy = 0, best friend = 4).
    pub fn code(self) -> u8 {
        self as u8
    }
}

// Natural (naisargika) friendship, indexed by graha in `Graha::ALL` order
// (Su, Mo, Ma, Me, Ju, Ve, Sa, Ra, Ke). Each entry lists the graha *indices*
// that stand in that relation. Verbatim from PyJHora's const tables.
const NATURAL_FRIEND: [&[usize]; 9] = [
    &[1, 2, 4],       // Sun
    &[0, 3],          // Moon
    &[0, 1, 4],       // Mars
    &[0, 5],          // Mercury
    &[0, 1, 2],       // Jupiter
    &[3, 6, 7],       // Venus
    &[3, 5, 7],       // Saturn
    &[5, 6],          // Rahu
    &[0, 2],          // Ketu
];
const NATURAL_NEUTRAL: [&[usize]; 9] = [
    &[3, 8],                // Sun
    &[2, 4, 5, 6, 7, 8],    // Moon
    &[5, 6, 7, 8],          // Mars
    &[2, 4, 6, 7],          // Mercury
    &[6, 8],                // Jupiter
    &[2, 4, 8],             // Venus
    &[4],                   // Saturn
    &[3, 4, 8],             // Rahu
    &[1, 3, 4, 7],          // Ketu
];
const NATURAL_ENEMY: [&[usize]; 9] = [
    &[5, 6, 7],       // Sun
    &[],              // Moon
    &[3],             // Mars
    &[1, 8],          // Mercury
    &[3, 5, 7],       // Jupiter
    &[0, 1],          // Venus
    &[0, 1, 2, 8],    // Saturn
    &[0, 1, 2],       // Rahu
    &[5, 6],          // Ketu
];

// Sign offsets (from a graha's own sign) whose occupants are temporary friends:
// the 2nd, 3rd, 4th, 10th, 11th and 12th houses. Every other offset (same sign,
// 5th–9th) makes a temporary enemy.
const TEMP_FRIEND_OFFSETS: [usize; 6] = [1, 2, 3, 9, 10, 11];

/// Whether `to`'s sign is a temporary-friend house from `from`'s sign.
fn is_temp_friend(from_sign: usize, to_sign: usize) -> bool {
    let off = (to_sign + 12 - from_sign % 12) % 12;
    TEMP_FRIEND_OFFSETS.contains(&off)
}

/// The compound relationship of `from` toward `to`, given every graha's rashi
/// index (0 = Aries … 11 = Pisces) in `Graha::ALL` order. `signs` fixes the
/// temporary component, so the result is chart- (and varga-) specific.
pub fn compound_relationship(from: Graha, to: Graha, signs: &[usize; 9]) -> Relationship {
    let f = from.index();
    let t = to.index();
    let nf = NATURAL_FRIEND[f].contains(&t);
    let nn = NATURAL_NEUTRAL[f].contains(&t);
    let ne = NATURAL_ENEMY[f].contains(&t);
    let tf = is_temp_friend(signs[f], signs[t]);
    if nf && tf {
        Relationship::BestFriend
    } else if (nf && !tf) || (ne && tf) {
        Relationship::Neutral
    } else if nn && tf {
        Relationship::Friend
    } else if nn && !tf {
        Relationship::Enemy
    } else if ne && !tf {
        Relationship::WorstEnemy
    } else {
        // from == to (or an unclassified pair): treat as neutral.
        Relationship::Neutral
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compound_matches_pyjhora_chennai() {
        // Chennai chart signs (Su..Ke): Sc Li Le Sg Sg Li Pi Vi Pi.
        let signs = [7, 6, 4, 8, 8, 6, 11, 5, 11];
        // PyJHora _get_compound_relationships_of_planets, rows/cols = Su..Ke.
        // Diagonal is self (PyJHora leaves 0); we compute Neutral(2) there and
        // skip it in the assert.
        let want: [[u8; 9]; 9] = [
            [0, 4, 4, 3, 4, 2, 0, 2, 1],
            [4, 0, 3, 4, 3, 1, 1, 3, 1],
            [4, 4, 0, 0, 2, 3, 1, 3, 1],
            [4, 2, 1, 0, 1, 4, 3, 3, 2],
            [4, 4, 2, 0, 0, 2, 3, 2, 3],
            [2, 0, 3, 4, 3, 0, 2, 4, 1],
            [0, 0, 0, 4, 3, 2, 0, 2, 0],
            [2, 2, 2, 3, 3, 4, 2, 0, 1],
            [2, 1, 2, 3, 3, 0, 0, 1, 0],
        ];
        for f in 0..9 {
            for t in 0..9 {
                if f == t {
                    continue;
                }
                let got = compound_relationship(Graha::ALL[f], Graha::ALL[t], &signs).code();
                assert_eq!(got, want[f][t], "{f} → {t}");
            }
        }
    }
}
