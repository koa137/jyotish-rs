//! The Sarvatobhadra and Kota chakras, laid out as Jagannatha Hora draws them
//! on a 9×9 grid (east on the right), with the 28 nakshatras (Abhijit
//! included). Cell positions, letters and the Kota Pala table are read from
//! JHora's chakra views. The figure chakras (Kalachakra, Sudarsana, Shoola,
//! Surya and Chandra Kalanala, Tripataki) carry JHora's line art and label
//! slots.

use crate::graha::Graha;
use crate::rashi::Rashi;

/// The 28 nakshatras, Abhijit between Uttara Ashadha and Shravana.
pub const NAKSHATRAS_28: [&str; 28] = [
    "Ashwini",
    "Bharani",
    "Krittika",
    "Rohini",
    "Mrigashira",
    "Ardra",
    "Punarvasu",
    "Pushya",
    "Ashlesha",
    "Magha",
    "Purva Phalguni",
    "Uttara Phalguni",
    "Hasta",
    "Chitra",
    "Swati",
    "Vishakha",
    "Anuradha",
    "Jyeshtha",
    "Mula",
    "Purva Ashadha",
    "Uttara Ashadha",
    "Abhijit",
    "Shravana",
    "Dhanishta",
    "Shatabhisha",
    "Purva Bhadrapada",
    "Uttara Bhadrapada",
    "Revati",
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
    const NAK_ROW: [usize; 28] = [
        0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 8, 8, 8, 8, 8, 8, 7, 6, 5, 4, 3, 2, 1, 0, 0, 0, 0, 0,
    ];
    const NAK_COL: [usize; 28] = [
        6, 7, 8, 8, 8, 8, 8, 8, 8, 7, 6, 5, 4, 3, 2, 1, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5,
    ];
    const VOWELS: [(&str, usize, usize); 17] = [
        ("a", 0, 8),
        ("aa", 8, 8),
        ("i", 8, 0),
        ("ii", 0, 0),
        ("u", 1, 7),
        ("uu", 7, 7),
        ("ri", 7, 1),
        ("rii", 1, 1),
        ("lu", 2, 6),
        ("luu", 6, 6),
        ("e", 6, 2),
        ("ai", 2, 2),
        ("o", 3, 5),
        ("au", 5, 5),
        ("am", 5, 3),
        ("ah", 3, 3),
        ("a", 2, 7),
    ];
    const CONSONANTS: [(&str, usize, usize); 19] = [
        ("v", 3, 7),
        ("k", 4, 7),
        ("h", 5, 7),
        ("d", 6, 7),
        ("m", 7, 6),
        ("t~", 7, 5),
        ("p", 7, 4),
        ("r", 7, 3),
        ("t", 7, 2),
        ("n", 6, 1),
        ("y", 5, 1),
        ("bh", 4, 1),
        ("j", 3, 1),
        ("kh", 2, 1),
        ("g", 1, 2),
        ("s", 1, 3),
        ("d", 1, 4),
        ("ch", 1, 5),
        ("l", 1, 6),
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
    cells.extend(VOWELS.iter().map(|&(l, r, c)| SbcCell {
        row: r,
        col: c,
        kind: SbcKind::Vowel,
        label: l.into(),
    }));
    cells.extend(CONSONANTS.iter().map(|&(l, r, c)| SbcCell {
        row: r,
        col: c,
        kind: SbcKind::Consonant,
        label: l.into(),
    }));
    cells.extend((0..12).map(|s| SbcCell {
        row: RASI_ROW[s],
        col: RASI_COL[s],
        kind: SbcKind::Rasi(Rashi::ALL[s]),
        label: Rashi::ALL[s].to_string(),
    }));
    cells.extend(INNER.iter().map(|&(l, r, c)| SbcCell {
        row: r,
        col: c,
        kind: SbcKind::TithiVara,
        label: l.into(),
    }));
    cells
}

/// The grid cell of a nakshatra (of the 28) in the Sarvatobhadra chakra.
pub fn sbc_nakshatra_cell(n28: usize) -> (usize, usize) {
    let c = sarvatobhadra()
        .into_iter()
        .find(|c| c.kind == SbcKind::Nakshatra(n28))
        .expect("28 nakshatra cells");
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
    6, 6, 6, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 6, 3, 3, 8, 8, 8, 8, 8, 4,
    4, 4, 4, 4, 7, 7, 7, 7, 7, 4, 4, 4, 4, 4, 7, 7, 7, 8, 4, 4, 7, 7, 2, 2, 2, 2, 2, 5, 5, 5, 5, 5,
    5, 5, 5, 5, 5, 2, 2, 2, 2, 2, 7, 7, 7, 5, 7, 4, 7, 7, 6, 6, 3, 3, 3, 3, 3, 3, 3, 3, 3, 8, 8, 8,
    8, 8, 5, 5, 5, 5, 6, 6, 5, 5, 6, 6,
];

/// The Kota chakra: the 28 nakshatras from the janma nakshatra, seven to each
/// direction running exterior, wall, interior, pillar, interior, wall,
/// exterior (JHora's cells). `moon_nakshatra` (0..27) and `moon_pada`
/// (0..3) select the Kota Pala.
pub fn kota(janma_28: usize, moon_sign: Rashi, moon_nakshatra: usize, moon_pada: usize) -> Kota {
    const COL: [usize; 28] = [
        0, 1, 2, 4, 4, 4, 4, 8, 7, 6, 5, 6, 7, 8, 8, 7, 6, 4, 4, 4, 4, 0, 1, 2, 3, 2, 1, 0,
    ];
    const ROW: [usize; 28] = [
        0, 1, 2, 3, 2, 1, 0, 0, 1, 2, 4, 4, 4, 4, 8, 7, 6, 5, 6, 7, 8, 8, 7, 6, 4, 4, 4, 4,
    ];
    let cells = (0..28)
        .map(|k| {
            let (r, c) = (ROW[k], COL[k]);
            KotaCell {
                nakshatra: (janma_28 + k) % 28,
                row: r,
                col: c,
                region: r.min(c).min(8 - r).min(8 - c),
            }
        })
        .collect();
    let pala = KOTA_PALA[(moon_nakshatra % 27) * 4 + moon_pada.min(3)] as usize - 1;
    Kota {
        cells,
        swami: moon_sign.lord(),
        pala: Graha::ALL[pala],
    }
}

/// A chakra JHora draws as a figure: line segments and circles (bounding
/// boxes) in a 144-unit square, and label slots (the top-left corners of
/// 12-unit cells), as read from its chakra views.
#[derive(Debug, Clone, Copy)]
pub struct Figure {
    pub segments: &'static [((i32, i32), (i32, i32))],
    pub circles: &'static [(i32, i32, i32, i32)],
    pub slots: &'static [(i32, i32)],
}

pub const CHANDRA_KALANALA: Figure = Figure {
    segments: &[
        ((72, 12), (72, 132)),
        ((57, 12), (57, 27)),
        ((87, 12), (87, 27)),
        ((57, 27), (87, 27)),
        ((57, 132), (57, 117)),
        ((87, 132), (87, 117)),
        ((57, 117), (87, 117)),
        ((12, 72), (132, 72)),
        ((12, 57), (27, 57)),
        ((12, 87), (27, 87)),
        ((27, 57), (27, 87)),
        ((132, 57), (117, 57)),
        ((132, 87), (117, 87)),
        ((117, 57), (117, 87)),
        ((47, 47), (96, 96)),
        ((47, 96), (96, 47)),
    ],
    circles: &[(37, 37, 107, 107)],
    slots: &[
        (66, 2),
        (51, 2),
        (51, 27),
        (59, 46),
        (42, 56),
        (27, 54),
        (0, 54),
        (0, 69),
        (0, 84),
        (27, 84),
        (42, 74),
        (59, 86),
        (46, 111),
        (51, 132),
        (66, 132),
        (81, 132),
        (86, 111),
        (73, 86),
        (90, 74),
        (106, 84),
        (132, 84),
        (132, 69),
        (132, 54),
        (106, 54),
        (90, 56),
        (73, 46),
        (81, 27),
        (81, 2),
    ],
};
pub const SURYA_KALANALA: Figure = Figure {
    segments: &[
        ((72, 12), (72, 132)),
        ((42, 12), (42, 132)),
        ((102, 12), (102, 132)),
        ((62, 12), (72, 28)),
        ((82, 12), (72, 28)),
        ((32, 12), (42, 28)),
        ((52, 12), (42, 28)),
        ((92, 12), (102, 28)),
        ((112, 12), (102, 28)),
        ((12, 60), (132, 60)),
        ((12, 78), (132, 78)),
        ((12, 96), (132, 96)),
        ((12, 12), (42, 60)),
        ((22, 12), (42, 44)),
        ((12, 28), (32, 60)),
        ((132, 12), (102, 60)),
        ((122, 12), (102, 44)),
        ((132, 28), (112, 60)),
        ((12, 120), (30, 96)),
        ((24, 132), (42, 108)),
        ((132, 120), (114, 96)),
        ((120, 132), (102, 108)),
    ],
    circles: &[],
    slots: &[
        (66, 132),
        (36, 132),
        (18, 132),
        (0, 120),
        (0, 93),
        (0, 75),
        (0, 57),
        (0, 28),
        (0, 2),
        (16, 2),
        (26, 2),
        (36, 2),
        (46, 2),
        (56, 2),
        (66, 2),
        (76, 2),
        (86, 2),
        (96, 2),
        (106, 2),
        (116, 2),
        (132, 2),
        (132, 28),
        (132, 57),
        (132, 75),
        (132, 93),
        (132, 120),
        (114, 132),
        (96, 132),
    ],
};
pub const SHOOLA: Figure = Figure {
    segments: &[
        ((72, 12), (72, 132)),
        ((36, 12), (36, 52)),
        ((108, 12), (108, 52)),
        ((36, 52), (108, 52)),
    ],
    circles: &[],
    slots: &[
        (66, 132),
        (54, 118),
        (54, 106),
        (54, 94),
        (60, 80),
        (60, 68),
        (60, 56),
        (38, 12),
        (30, 2),
        (24, 12),
        (24, 30),
        (24, 42),
        (30, 54),
        (60, 12),
        (66, 2),
        (74, 12),
        (74, 26),
        (60, 32),
        (74, 38),
        (96, 12),
        (102, 2),
        (110, 12),
        (110, 30),
        (110, 42),
        (102, 54),
        (74, 94),
        (74, 106),
        (74, 118),
    ],
};
pub const KALACHAKRA: Figure = Figure {
    segments: &[
        ((20, 20), (55, 55)),
        ((89, 89), (124, 124)),
        ((20, 124), (55, 89)),
        ((124, 20), (89, 55)),
        ((0, 72), (48, 72)),
        ((96, 72), (144, 72)),
        ((72, 0), (72, 48)),
        ((72, 96), (72, 144)),
    ],
    circles: &[(48, 48, 96, 96)],
    slots: &[
        (66, 2),
        (66, 18),
        (66, 34),
        (72, 52),
        (88, 44),
        (100, 32),
        (112, 20),
        (130, 72),
        (114, 72),
        (98, 72),
        (80, 72),
        (88, 88),
        (100, 100),
        (112, 112),
        (66, 130),
        (66, 114),
        (66, 98),
        (60, 84),
        (44, 88),
        (32, 100),
        (20, 112),
        (2, 72),
        (18, 72),
        (34, 72),
        (52, 60),
        (44, 44),
        (32, 32),
        (20, 20),
    ],
};
pub const TRIPATAKI: Figure = Figure {
    segments: &[
        ((42, 12), (42, 132)),
        ((72, 12), (72, 132)),
        ((102, 12), (102, 132)),
        ((12, 42), (132, 42)),
        ((12, 72), (132, 72)),
        ((12, 102), (132, 102)),
        ((12, 42), (42, 12)),
        ((12, 42), (102, 132)),
        ((12, 72), (72, 12)),
        ((12, 72), (72, 132)),
        ((12, 102), (102, 12)),
        ((12, 102), (42, 132)),
        ((132, 42), (102, 12)),
        ((132, 42), (42, 132)),
        ((132, 72), (72, 12)),
        ((132, 72), (72, 132)),
        ((132, 102), (42, 12)),
        ((132, 102), (102, 132)),
        ((42, 12), (42, 6)),
        ((42, 12), (36, 9)),
        ((42, 6), (36, 9)),
        ((72, 12), (72, 6)),
        ((72, 12), (66, 9)),
        ((72, 6), (66, 9)),
        ((102, 12), (102, 6)),
        ((102, 12), (96, 9)),
        ((102, 6), (96, 9)),
    ],
    circles: &[],
    slots: &[
        (66, -6),
        (36, -6),
        (0, 39),
        (0, 69),
        (0, 99),
        (36, 132),
        (66, 132),
        (96, 132),
        (132, 99),
        (132, 69),
        (132, 39),
        (96, -6),
    ],
};
pub const SUDARSANA: Figure = Figure {
    segments: &[
        ((0, 72), (144, 72)),
        ((72, 0), (72, 144)),
        ((9, 36), (134, 108)),
        ((9, 108), (134, 36)),
        ((36, 9), (108, 134)),
        ((108, 9), (36, 134)),
    ],
    circles: &[(0, 0, 144, 144), (16, 16, 127, 127), (33, 33, 110, 110)],
    slots: &[
        (77, 66),
        (74, 60),
        (68, 56),
        (62, 56),
        (56, 60),
        (54, 66),
        (54, 72),
        (56, 78),
        (62, 82),
        (68, 82),
        (74, 78),
        (77, 72),
        (104, 59),
        (95, 41),
        (77, 29),
        (55, 29),
        (36, 41),
        (25, 59),
        (25, 80),
        (36, 97),
        (55, 109),
        (77, 109),
        (95, 97),
        (104, 80),
        (120, 54),
        (107, 29),
        (78, 12),
        (50, 12),
        (24, 29),
        (10, 54),
        (10, 85),
        (24, 109),
        (50, 126),
        (78, 126),
        (107, 109),
        (120, 85),
    ],
};
/// The Kalachakra's eight dikpalas (east at the top, clockwise) and where JHora writes them.
pub const KALACHAKRA_DIKPALAS: [(&str, (i32, i32)); 8] = [
    ("EAST: Indra (power)", (56, 0)),
    ("SE: Agni (prosperity)", (108, 16)),
    ("S: Yama (death)", (112, 72)),
    ("SW: Nirriti (curses of gods)", (108, 128)),
    ("W: Varuna (suffering/foreign things)", (56, 144)),
    ("NW: Vayu (wandering)", (4, 128)),
    ("N: Kubera (money)", (0, 72)),
    ("NE: Isana (blessings of gods)", (4, 16)),
];

/// The slot a nakshatra (of the 28) takes in a 28-star figure (Kalachakra,
/// Shoola, Surya and Chandra Kalanala) counted from its starting star.
pub fn star_slot(n28: usize, start_n28: usize) -> usize {
    (n28 + 28 - start_n28 % 28) % 28
}

/// The slot a sign takes in Tripataki (12 slots) counted from its starting
/// sign, or in one ring of Sudarsana (ring 0 inner from the lagna, 1 from
/// the Moon, 2 outer from the Sun).
pub fn sign_slot(sign: usize, start: usize, ring: usize) -> usize {
    ring * 12 + (sign + 12 - start % 12) % 12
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
    fn figures_have_their_slots() {
        for (f, n) in [
            (&KALACHAKRA, 28),
            (&SHOOLA, 28),
            (&SURYA_KALANALA, 28),
            (&CHANDRA_KALANALA, 28),
            (&TRIPATAKI, 12),
            (&SUDARSANA, 36),
        ] {
            assert_eq!(f.slots.len(), n);
            assert!(!f.segments.is_empty());
        }
        assert_eq!(star_slot(2, 27), 3);
        assert_eq!(sign_slot(0, 11, 2), 25);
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
