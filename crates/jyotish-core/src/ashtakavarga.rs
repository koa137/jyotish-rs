//! Ashtakavarga — the benefic-point (bindu) system of BPHS.
//!
//! Each of the seven classical grahas has a Bhinnashtakavarga (BAV): every
//! contributor (the seven grahas plus the lagna) donates bindus in fixed
//! houses counted from the contributor's own sign. The Sarvashtakavarga (SAV)
//! is the per-sign sum of the seven *planet* BAVs — the lagna's own BAV is
//! tabulated but classically excluded from the SAV, whose grand total is
//! always 337.
//!
//! Tables follow JHora / PyJHora (`const.ashtaka_varga_dict`), verified by the
//! reference test against PyJHora's `get_ashtaka_varga`.

use crate::rashi::Rashi;

/// Bindu tables: `BINDU_HOUSES[p][c]` lists the houses (1–12, counted from
/// contributor `c`'s sign) where contributor `c` donates a bindu in `p`'s
/// ashtakavarga. Order for both axes: Sun, Moon, Mars, Mercury, Jupiter,
/// Venus, Saturn, Lagna. Kept as house lists (not bitmasks) so the table
/// diffs 1:1 against PyJHora's `ashtaka_varga_dict`.
const BINDU_HOUSES: [[&[u8]; 8]; 8] = [
    // Sun (total 48)
    [
        &[1, 2, 4, 7, 8, 9, 10, 11],
        &[3, 6, 10, 11],
        &[1, 2, 4, 7, 8, 9, 10, 11],
        &[3, 5, 6, 9, 10, 11, 12],
        &[5, 6, 9, 11],
        &[6, 7, 12],
        &[1, 2, 4, 7, 8, 9, 10, 11],
        &[3, 4, 6, 10, 11, 12],
    ],
    // Moon (total 49)
    [
        &[3, 6, 7, 8, 10, 11],
        &[1, 3, 6, 7, 9, 10, 11],
        &[2, 3, 5, 6, 10, 11],
        &[1, 3, 4, 5, 7, 8, 10, 11],
        &[1, 2, 4, 7, 8, 10, 11],
        &[3, 4, 5, 7, 9, 10, 11],
        &[3, 5, 6, 11],
        &[3, 6, 10, 11],
    ],
    // Mars (total 39)
    [
        &[3, 5, 6, 10, 11],
        &[3, 6, 11],
        &[1, 2, 4, 7, 8, 10, 11],
        &[3, 5, 6, 11],
        &[6, 10, 11, 12],
        &[6, 8, 11, 12],
        &[1, 4, 7, 8, 9, 10, 11],
        &[1, 3, 6, 10, 11],
    ],
    // Mercury (total 54)
    [
        &[5, 6, 9, 11, 12],
        &[2, 4, 6, 8, 10, 11],
        &[1, 2, 4, 7, 8, 9, 10, 11],
        &[1, 3, 5, 6, 9, 10, 11, 12],
        &[6, 8, 11, 12],
        &[1, 2, 3, 4, 5, 8, 9, 11],
        &[1, 2, 4, 7, 8, 9, 10, 11],
        &[1, 2, 4, 6, 8, 10, 11],
    ],
    // Jupiter (total 56)
    [
        &[1, 2, 3, 4, 7, 8, 9, 10, 11],
        &[2, 5, 7, 9, 11],
        &[1, 2, 4, 7, 8, 10, 11],
        &[1, 2, 4, 5, 6, 9, 10, 11],
        &[1, 2, 3, 4, 7, 8, 10, 11],
        &[2, 5, 6, 9, 10, 11],
        &[3, 5, 6, 12],
        &[1, 2, 4, 5, 6, 7, 9, 10, 11],
    ],
    // Venus (total 52)
    [
        &[8, 11, 12],
        &[1, 2, 3, 4, 5, 8, 9, 11, 12],
        &[3, 4, 6, 9, 11, 12],
        &[3, 5, 6, 9, 11],
        &[5, 8, 9, 10, 11],
        &[1, 2, 3, 4, 5, 8, 9, 10, 11],
        &[3, 4, 5, 8, 9, 10, 11],
        &[1, 2, 3, 4, 5, 8, 9, 11],
    ],
    // Saturn (total 39)
    [
        &[1, 2, 4, 7, 8, 10, 11],
        &[3, 6, 11],
        &[3, 5, 6, 10, 11, 12],
        &[6, 8, 9, 10, 11, 12],
        &[5, 6, 11, 12],
        &[6, 11, 12],
        &[3, 5, 6, 11],
        &[1, 3, 4, 6, 10, 11],
    ],
    // Lagna (total 49; shown but excluded from the SAV)
    [
        &[3, 4, 6, 10, 11, 12],
        &[3, 6, 10, 11, 12],
        &[1, 3, 6, 10, 11],
        &[1, 2, 4, 6, 8, 10, 11],
        &[1, 2, 4, 5, 6, 7, 9, 10, 11],
        &[1, 2, 3, 4, 5, 8, 9],
        &[1, 3, 4, 6, 10, 11],
        &[3, 6, 10, 11],
    ],
];

/// A full ashtakavarga: eight BAV rows plus the SAV.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ashtakavarga {
    /// Bhinnashtakavarga rows — Sun..Saturn then Lagna — as bindus per sign
    /// (index 0 = Mesha/Aries). Row totals: 48, 49, 39, 54, 56, 52, 39, 49.
    pub bav: [[u8; 12]; 8],
    /// Sarvashtakavarga: per-sign sum of the seven planet rows (grand total
    /// 337). The lagna row is excluded, per the classical definition.
    pub sav: [u16; 12],
}

/// Compute the ashtakavarga from the eight contributors' sign positions:
/// Sun..Saturn in graha order, then the lagna sign. Sign-level only — the
/// degrees within signs never matter — so it applies unchanged to any varga.
pub fn ashtakavarga(signs: [Rashi; 8]) -> Ashtakavarga {
    let mut bav = [[0u8; 12]; 8];
    for (p, contributors) in BINDU_HOUSES.iter().enumerate() {
        for (c, houses) in contributors.iter().enumerate() {
            let from = signs[c] as usize;
            for &house in *houses {
                bav[p][(from + house as usize - 1) % 12] += 1;
            }
        }
    }
    let mut sav = [0u16; 12];
    for row in &bav[..7] {
        for (s, &b) in row.iter().enumerate() {
            sav[s] += u16::from(b);
        }
    }
    Ashtakavarga { bav, sav }
}

/// Seven planetary BAV rows after each reduction and their weighted pindas.
/// Occupancy includes the lagna and nodes, as in the reference chart format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AshtakavargaReductions {
    pub trikona: [[u8; 12]; 7],
    pub ekadhipatya: [[u8; 12]; 7],
    pub rasi_pinda: [u16; 7],
    pub graha_pinda: [u16; 7],
    pub sodhya_pinda: [u16; 7],
}

/// Apply trikona and ekadhipatya reductions in that order. `positions` are
/// Sun..Saturn, Rahu, Ketu, Lagna. The Virgo weight is selectable because
/// published tables use both 5 and 6. Equal occupied/empty values zero the
/// empty sign, following PyJHora's documented convention.
pub fn ashtakavarga_reductions(av: &Ashtakavarga, positions: [Rashi; 10], virgo_weight: u16) -> AshtakavargaReductions {
    let mut trikona = [[0u8; 12]; 7];
    trikona.copy_from_slice(&av.bav[..7]);
    for row in &mut trikona {
        for i in 0..4 {
            let m = row[i].min(row[i + 4]).min(row[i + 8]);
            row[i] -= m;
            row[i + 4] -= m;
            row[i + 8] -= m;
        }
    }
    let mut occupied = [false; 12];
    for sign in positions { occupied[sign as usize] = true; }
    let mut reduced = trikona;
    for row in &mut reduced {
        for (a, b) in [(0, 7), (2, 5), (8, 11), (1, 6), (9, 10)] {
            if row[a] == 0 || row[b] == 0 || (occupied[a] && occupied[b]) { continue; }
            if !occupied[a] && !occupied[b] {
                if row[a] == row[b] { row[a] = 0; row[b] = 0; }
                else { let m = row[a].min(row[b]); row[a] = m; row[b] = m; }
            } else {
                let (empty, full) = if occupied[a] { (b, a) } else { (a, b) };
                row[empty] = if row[empty] <= row[full] { 0 } else { row[full] };
            }
        }
    }
    let weights = [7, 10, 8, 4, 10, virgo_weight, 7, 8, 9, 5, 11, 12];
    let planet_weights = [5, 5, 8, 5, 10, 7, 5];
    let mut rasi_pinda = [0u16; 7];
    let mut graha_pinda = [0u16; 7];
    for p in 0..7 {
        rasi_pinda[p] = (0..12).map(|i| u16::from(reduced[p][i]) * weights[i]).sum();
        graha_pinda[p] = (0..7).map(|i| u16::from(reduced[p][positions[i] as usize]) * planet_weights[i]).sum();
    }
    let mut sodhya_pinda = [0; 7];
    for p in 0..7 { sodhya_pinda[p] = rasi_pinda[p] + graha_pinda[p]; }
    AshtakavargaReductions { trikona, ekadhipatya: reduced, rasi_pinda, graha_pinda, sodhya_pinda }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Rashi::*;

    /// Row totals are invariant — every contributor's bindus land somewhere —
    /// so they must hold for arbitrary sign placements.
    #[test]
    fn row_totals_match_classical_counts() {
        let signs = [Simha, Mesha, Dhanu, Kanya, Karka, Tula, Vrishchika, Kumbha];
        let av = ashtakavarga(signs);
        let totals: Vec<u32> = av.bav.iter().map(|r| r.iter().map(|&b| u32::from(b)).sum()).collect();
        assert_eq!(totals, vec![48, 49, 39, 54, 56, 52, 39, 49]);
        assert_eq!(av.sav.iter().map(|&s| u32::from(s)).sum::<u32>(), 337);
    }

    /// Reference chart cross-checked against PyJHora `get_ashtaka_varga` for
    /// the same placements (see the repo's verification notes): Sun in Leo,
    /// Moon in Aries, Mars in Sagittarius, Mercury in Virgo, Jupiter in
    /// Cancer, Venus in Libra, Saturn in Scorpio, Lagna in Aquarius.
    #[test]
    fn matches_pyjhora_reference_chart() {
        let signs = [Simha, Mesha, Dhanu, Kanya, Karka, Tula, Vrishchika, Kumbha];
        let av = ashtakavarga(signs);
        let expected_bav: [[u8; 12]; 8] = [
            [3, 5, 5, 4, 4, 5, 1, 5, 4, 4, 4, 4], // Sun
            [7, 3, 4, 4, 2, 4, 4, 2, 4, 7, 5, 3], // Moon
            [2, 4, 5, 4, 2, 4, 2, 3, 4, 3, 4, 2], // Mars
            [1, 6, 6, 6, 4, 5, 2, 5, 6, 5, 6, 2], // Mercury
            [3, 5, 5, 5, 5, 4, 7, 3, 4, 4, 6, 5], // Jupiter
            [3, 6, 5, 5, 4, 2, 3, 5, 3, 3, 7, 6], // Venus
            [4, 5, 4, 2, 3, 5, 1, 4, 2, 1, 5, 3], // Saturn
            [4, 4, 4, 4, 2, 4, 5, 5, 5, 5, 5, 2], // Lagna
        ];
        assert_eq!(av.bav, expected_bav);
        assert_eq!(av.sav, [23, 34, 34, 30, 24, 29, 20, 27, 27, 27, 37, 25]);
    }

    #[test]
    fn reductions_match_published_chart_seven_planetary_pindas() {
        // PVR Chart 7, as transcribed in PyJHora's ashtakavarga examples.
        let positions = [Makara, Mesha, Dhanu, Dhanu, Tula, Kumbha, Mesha, Mesha, Tula, Vrishchika];
        let av = ashtakavarga([positions[0], positions[1], positions[2], positions[3], positions[4], positions[5], positions[6], positions[9]]);
        let result = ashtakavarga_reductions(&av, positions, 5);
        assert_eq!(result.rasi_pinda, [152, 85, 52, 95, 68, 154, 162]);
        assert_eq!(result.graha_pinda, [81, 55, 43, 33, 56, 54, 63]);
        assert_eq!(result.sodhya_pinda, [233, 140, 95, 128, 124, 208, 225]);
        for p in 0..7 { assert_eq!(result.sodhya_pinda[p], result.rasi_pinda[p] + result.graha_pinda[p]); }
        assert!(result.trikona.iter().all(|row| (0..4).all(|i| row[i].min(row[i+4]).min(row[i+8]) == 0)));
    }
}
