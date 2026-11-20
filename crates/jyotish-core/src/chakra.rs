//! The Sarvatobhadra and Kota chakras, laid out as Jagannatha Hora draws them
//! on a 9×9 grid (east on the right), with the 28 nakshatras (Abhijit
//! included). Cell positions, letters and the Kota Pala table are read from
//! JHora's chakra views.

use crate::graha::Graha;
use crate::rashi::Rashi;

/// The 28 nakshatras, Abhijit between Uttara Ashadha and Shravana.
pub const NAKSHATRAS_28: [&str; 28] = [
    "Ashwini", "Bharani", "Krittika", "Rohini", "Mrigashira", "Ardra", "Punarvasu", "Pushya", "Ashlesha",
    "Magha", "Purva Phalguni", "Uttara Phalguni", "Hasta", "Chitra", "Swati", "Vishakha", "Anuradha",
    "Jyeshtha", "Mula", "Purva Ashadha", "Uttara Ashadha", "Abhijit", "Shravana", "Dhanishta", "Shatabhisha",
    "Purva Bhadrapada", "Uttara Bhadrapada", "Revati",
];

/// A nakshatra-frame longitude's place among the 28 (Abhijit spans
/// 276°40′–280°53′20″, the last quarter of Uttara Ashadha and the first
/// fifteenth of Shravana).
pub fn nakshatra_28(longitude: f64) -> usize {
    let lon = longitude.rem_euclid(360.0);
    let n27 = (lon / (360.0 / 27.0)) as usize % 27;
    const ABHIJIT_START: f64 = 276.0 + 40.0 / 60.0;
    const ABHIJIT_END: f64 = 280.0 + 53.0 / 60.0 + 20.0 / 3600.0;
    if (ABHIJIT_START..ABHIJIT_END).contains(&lon) {
        21
    } else if n27 <= 20 {
        n27
    } else {
        n27 + 1
    }
}

/// What a Sarvatobhadra cell holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SbcKind {
    Nakshatra(usize),
    Vowel,
    Consonant,
    Rasi(Rashi),
    /// A tithi group with its weekdays (the inner cells).
    TithiVara,
}

/// One cell of the Sarvatobhadra chakra: what it holds and its label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SbcCell {
    pub row: usize,
    pub col: usize,
    pub kind: SbcKind,
    pub label: String,
}

/// The Sarvatobhadra chakra's cells (JHora's layout).
pub fn sarvatobhadra() -> Vec<SbcCell> {
    const NAK_ROW: [usize; 28] = [0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 8, 8, 8, 8, 8, 8, 7, 6, 5, 4, 3, 2, 1, 0, 0, 0, 0, 0];
    const NAK_COL: [usize; 28] = [6, 7, 8, 8, 8, 8, 8, 8, 8, 7, 6, 5, 4, 3, 2, 1, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5];
    const VOWELS: [(&str, usize, usize); 17] = [
        ("a", 0, 8), ("aa", 8, 8), ("i", 8, 0), ("ii", 0, 0), ("u", 1, 7), ("uu", 7, 7), ("ri", 7, 1), ("rii", 1, 1),
        ("lu", 2, 6), ("luu", 6, 6), ("e", 6, 2), ("ai", 2, 2), ("o", 3, 5), ("au", 5, 5), ("am", 5, 3), ("ah", 3, 3),
        ("a", 2, 7),
    ];
    const CONSONANTS: [(&str, usize, usize); 19] = [
        ("v", 3, 7), ("k", 4, 7), ("h", 5, 7), ("d", 6, 7), ("m", 7, 6), ("t~", 7, 5), ("p", 7, 4), ("r", 7, 3),
        ("t", 7, 2), ("n", 6, 1), ("y", 5, 1), ("bh", 4, 1), ("j", 3, 1), ("kh", 2, 1), ("g", 1, 2), ("s", 1, 3),
        ("d", 1, 4), ("ch", 1, 5), ("l", 1, 6),
    ];
    const RASI_ROW: [usize; 12] = [2, 3, 4, 5, 6, 6, 6, 5, 4, 3, 2, 2];
    const RASI_COL: [usize; 12] = [5, 6, 6, 6, 5, 4, 3, 2, 2, 2, 3, 4];
    // Tithi groups with their weekdays: east Nanda (Sun, Tue), south Bhadra
    // (Mon, Wed), west Jaya (Thu), north Rikta (Fri), centre Poorna (Sat).
    const INNER: [(&str, usize, usize); 5] = [
        ("Nanda · Sun, Tue", 4, 5),
        ("Bhadra · Mon, Wed", 5, 4),
        ("Jaya · Thu", 4, 3),
        ("Rikta · Fri", 3, 4),
        ("Poorna · Sat", 4, 4),
    ];
    let mut cells: Vec<SbcCell> = (0..28)
        .map(|n| SbcCell {
            row: NAK_ROW[n],
            col: NAK_COL[n],
            kind: SbcKind::Nakshatra(n),
            label: NAKSHATRAS_28[n].to_string(),
        })
        .collect();
    cells.extend(VOWELS.iter().map(|&(l, r, c)| SbcCell { row: r, col: c, kind: SbcKind::Vowel, label: l.into() }));
    cells.extend(CONSONANTS.iter().map(|&(l, r, c)| SbcCell { row: r, col: c, kind: SbcKind::Consonant, label: l.into() }));
    cells.extend((0..12).map(|s| SbcCell {
        row: RASI_ROW[s],
        col: RASI_COL[s],
        kind: SbcKind::Rasi(Rashi::ALL[s]),
        label: Rashi::ALL[s].to_string(),
    }));
    cells.extend(INNER.iter().map(|&(l, r, c)| SbcCell { row: r, col: c, kind: SbcKind::TithiVara, label: l.into() }));
    cells
}

/// The grid cell of a nakshatra (of the 28) in the Sarvatobhadra chakra.
pub fn sbc_nakshatra_cell(n28: usize) -> (usize, usize) {
    let c = sarvatobhadra().into_iter().find(|c| c.kind == SbcKind::Nakshatra(n28)).expect("28 nakshatra cells");
    (c.row, c.col)
}

/// The four regions of the Kota (fort), outside in.
pub const KOTA_REGIONS: [&str; 4] = [
    "Kota baahya (fort exterior)",
    "Kota praakaara (fort wall)",
    "Kotaantara (fort interior)",
    "Kota stambha (fort pillar)",
];

/// One nakshatra's place in the Kota chakra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KotaCell {
    /// Index among the 28.
    pub nakshatra: usize,
    pub row: usize,
    pub col: usize,
    /// Index into [`KOTA_REGIONS`].
    pub region: usize,
}

/// The Kota chakra for a janma nakshatra (of the 28), with its Swami (lord
/// of the Moon's sign) and Pala (by the Moon's nakshatra pada, JHora's table).
#[derive(Debug, Clone, PartialEq)]
pub struct Kota {
    pub cells: Vec<KotaCell>,
    pub swami: Graha,
    pub pala: Graha,
}

/// Kota Pala by nakshatra (of 27) and pada: JHora's table (Sun..Ketu indices).
const KOTA_PALA: [u8; 108] = [
    6, 6, 6, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 6, 3, 3, 8, 8, 8, 8, 8, 4, 4, 4, 4, 4, 7,
    7, 7, 7, 7, 4, 4, 4, 4, 4, 7, 7, 7, 8, 4, 4, 7, 7, 2, 2, 2, 2, 2, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 2, 2, 2, 2, 2,
    7, 7, 7, 5, 7, 4, 7, 7, 6, 6, 3, 3, 3, 3, 3, 3, 3, 3, 3, 8, 8, 8, 8, 8, 5, 5, 5, 5, 6, 6, 5, 5, 6, 6,
];

/// The Kota chakra: the 28 nakshatras from the janma nakshatra, seven to each
/// direction running exterior, wall, interior, pillar, interior, wall,
/// exterior (JHora's cells). `moon_nakshatra` (0..27) and `moon_pada`
/// (0..3) select the Kota Pala.
pub fn kota(janma_28: usize, moon_sign: Rashi, moon_nakshatra: usize, moon_pada: usize) -> Kota {
    const COL: [usize; 28] = [0, 1, 2, 4, 4, 4, 4, 8, 7, 6, 5, 6, 7, 8, 8, 7, 6, 4, 4, 4, 4, 0, 1, 2, 3, 2, 1, 0];
    const ROW: [usize; 28] = [0, 1, 2, 3, 2, 1, 0, 0, 1, 2, 4, 4, 4, 4, 8, 7, 6, 5, 6, 7, 8, 8, 7, 6, 4, 4, 4, 4];
    let cells = (0..28)
        .map(|k| {
            let (r, c) = (ROW[k], COL[k]);
            KotaCell { nakshatra: (janma_28 + k) % 28, row: r, col: c, region: r.min(c).min(8 - r).min(8 - c) }
        })
        .collect();
    let pala = KOTA_PALA[(moon_nakshatra % 27) * 4 + moon_pada.min(3)] as usize - 1;
    Kota { cells, swami: moon_sign.lord(), pala: Graha::ALL[pala] }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abhijit_and_the_28() {
        assert_eq!(nakshatra_28(0.5), 0);
        assert_eq!(nakshatra_28(270.0), 20); // Uttara Ashadha
        assert_eq!(nakshatra_28(278.0), 21); // Abhijit
        assert_eq!(nakshatra_28(285.0), 22); // Shravana
        assert_eq!(nakshatra_28(359.0), 27); // Revati
    }

    #[test]
    fn sarvatobhadra_fills_the_grid() {
        let cells = sarvatobhadra();
        assert_eq!(cells.len(), 81);
        let mut seen = [[false; 9]; 9];
        for c in &cells {
            assert!(!seen[c.row][c.col], "{} at {},{}", c.label, c.row, c.col);
            seen[c.row][c.col] = true;
        }
        // East (the right column) holds Krittika..Ashlesha.
        assert_eq!(sbc_nakshatra_cell(2), (1, 8));
        assert_eq!(sbc_nakshatra_cell(8), (7, 8));
    }

    #[test]
    fn kota_regions_and_lords() {
        let k = kota(0, Rashi::Karka, 7, 0);
        assert_eq!(k.cells[0].region, 0);
        assert_eq!(k.cells[3].region, 3);
        assert_eq!(k.cells[6].region, 0);
        assert_eq!(k.swami, Graha::Moon);
        // Pushya (7), first pada → Rahu (JHora's table).
        assert_eq!(k.pala, Graha::Rahu);
        let mut seen = std::collections::HashSet::new();
        for c in &k.cells {
            assert!(seen.insert((c.row, c.col)));
        }
    }
}
