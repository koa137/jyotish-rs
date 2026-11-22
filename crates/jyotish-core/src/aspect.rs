//! Graha drishti — degree-based Parasari sphuta drishti (the "drik bala"
//! aspect curve, BPHS ch. 26), matched cell-for-cell against Jagannatha Hora.
//!
//! Every graha throws a base aspect that peaks at the 7th (180°). Mars, Jupiter
//! and Saturn additionally throw special aspects: each lifts a specific house
//! cusp to full strength via a triangular bump centred on that cusp.

use crate::graha::Graha;

/// The base aspect curve shared by every graha, in virupas — rising from the
/// 3rd, dipping across the 4th–6th, and peaking at the 7th (180°).
fn base_drishti(a: f64) -> f64 {
    if a < 30.0 {
        0.0
    } else if a < 60.0 {
        0.5 * (a - 30.0)
    } else if a < 90.0 {
        (a - 60.0) + 15.0
    } else if a < 120.0 {
        0.5 * (120.0 - a) + 30.0
    } else if a < 150.0 {
        150.0 - a
    } else if a < 180.0 {
        2.0 * (a - 150.0)
    } else if a < 300.0 {
        0.5 * (300.0 - a)
    } else {
        0.0
    }
}

/// The extra aspect a graha throws, as a peak height (virupas) and the two
/// house cusps it lifts. Mars specially aspects the 4th & 8th, Jupiter the
/// 5th & 9th, Saturn the 3rd & 10th; the other grahas throw no special aspect.
fn special_aspect(aspecting: Graha) -> Option<(f64, [f64; 2])> {
    match aspecting {
        Graha::Mars => Some((15.0, [90.0, 210.0])),
        Graha::Jupiter => Some((30.0, [120.0, 240.0])),
        Graha::Saturn => Some((45.0, [60.0, 270.0])),
        _ => None,
    }
}

/// The aspect strength a graha throws at a point, in **virupas** `[0, 60]`.
/// `angle` is the directed separation `(target − aspecting)` in degrees. A
/// special aspect adds a triangular bump (half-width 30°) centred on its house
/// cusp; the peak height is chosen so the cusp always reaches full strength.
pub fn drishti_virupas(angle: f64, aspecting: Graha) -> f64 {
    let a = angle.rem_euclid(360.0);
    let mut v = base_drishti(a);
    if let Some((height, cusps)) = special_aspect(aspecting) {
        for c in cusps {
            // Circular distance to the special cusp.
            let d = ((a - c + 180.0).rem_euclid(360.0) - 180.0).abs();
            if d < 30.0 {
                v += height * (1.0 - d / 30.0);
            }
        }
    }
    v.clamp(0.0, 60.0)
}

/// The aspect strength as a whole-number percentage `[0, 100]` (virupas × 100/60,
/// rounded half-up) — how JHora's aspect table shows it.
pub fn drishti_percent(angle: f64, aspecting: Graha) -> u8 {
    (drishti_virupas(angle, aspecting) * (100.0 / 60.0) + 0.5).floor() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drik_bala_matches_jhora_swindon() {
        // Swindon, 2000-09-10 15:25:28 +1, True Pushya — the aspect table read
        // directly from Jagannatha Hora's GUI (D1). Rows = aspecting Su..Ke,
        // cols = aspected Su..Ke then the 1st..12th house cusps (equal houses
        // from the ascendant degree).
        let asc = 239.7790;
        let lon = [
            145.4513, 289.0332, 123.2247, 161.6106, 47.9199, // Su Mo Ma Me Ju
            170.0947, 38.2523, 90.6727, 270.6727, // Ve Sa Ra Ke
        ];
        // JHora's table (diagonal blanked to 0). ±1 tolerance absorbs the
        // half-up rounding boundary; every cell matches JHora.
        let want: [[u8; 21]; 9] = [
            [
                0, 11, 0, 0, 31, 0, 39, 0, 41, 71, 43, 14, 96, 71, 46, 21, 0, 0, 0, 4, 32,
            ],
            [
                70, 0, 88, 56, 51, 49, 59, 39, 0, 0, 0, 0, 9, 43, 66, 32, 36, 91, 66, 41, 16,
            ],
            [
                0, 53, 0, 7, 13, 14, 21, 0, 4, 56, 6, 88, 100, 56, 28, 3, 0, 0, 0, 22, 91,
            ],
            [
                0, 38, 0, 0, 45, 0, 53, 9, 59, 55, 60, 20, 61, 85, 60, 35, 10, 0, 0, 0, 15,
            ],
            [
                81, 97, 51, 95, 0, 93, 0, 11, 86, 90, 85, 70, 15, 0, 0, 0, 10, 45, 85, 60, 40,
            ],
            [
                0, 51, 0, 0, 52, 0, 60, 16, 66, 41, 67, 34, 32, 92, 67, 42, 17, 0, 0, 0, 8,
            ],
            [
                61, 68, 79, 44, 0, 30, 0, 75, 56, 82, 57, 86, 28, 0, 0, 0, 72, 82, 57, 14, 72,
            ],
            [
                21, 85, 2, 43, 0, 57, 0, 0, 100, 1, 97, 76, 51, 26, 1, 0, 0, 0, 24, 74, 51,
            ],
            [
                54, 0, 73, 41, 21, 34, 37, 100, 0, 0, 0, 0, 24, 74, 51, 1, 97, 76, 51, 26, 1,
            ],
        ];
        for asp in 0..9 {
            for tgt in 0..21 {
                // Diagonal (a planet on itself) isn't shown.
                if tgt == asp {
                    continue;
                }
                let target = if tgt < 9 {
                    lon[tgt]
                } else {
                    asc + (tgt - 9) as f64 * 30.0
                };
                let got = drishti_percent(target - lon[asp], Graha::ALL[asp]);
                let diff = got.abs_diff(want[asp][tgt]);
                assert!(
                    diff <= 1,
                    "aspecting {asp} → {tgt}: got {got}, want {}",
                    want[asp][tgt]
                );
            }
        }
    }
}
