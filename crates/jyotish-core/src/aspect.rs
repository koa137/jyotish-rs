//! Graha drishti — degree-based Parasari aspect strength (the "drik bala"
//! aspect curve, BPHS ch. 26). Ported from PVR Rao's PyJHora.

use crate::graha::Graha;

/// The aspect strength a graha throws at a point, in **virupas** `[0, 60]`.
/// `angle` is the directed separation `(target − aspecting)` in degrees; the
/// base curve peaks at the 7th aspect (180°), and Mars, Jupiter and Saturn
/// override it around their special aspects (4/8, 5/9, 3/10).
pub fn drishti_virupas(angle: f64, aspecting: Graha) -> f64 {
    let a = angle.rem_euclid(360.0);
    // Base curve, shared by every graha.
    let mut v = if a < 30.0 {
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
    };
    // Special aspects override the base in their ranges.
    match aspecting {
        Graha::Saturn => {
            if (30.0..60.0).contains(&a) {
                v = 2.0 * (a - 30.0);
            } else if (60.0..90.0).contains(&a) {
                v = 45.0 + 0.5 * (90.0 - a);
            } else if (270.0..300.0).contains(&a) {
                v = 2.0 * (300.0 - a);
            }
        }
        Graha::Mars => {
            if (90.0..120.0).contains(&a) {
                v = 45.0 + 0.5 * (a - 90.0);
            } else if (120.0..150.0).contains(&a) {
                v = 2.0 * (150.0 - a);
            } else if (210.0..240.0).contains(&a) {
                v = 270.0 - a;
            }
        }
        Graha::Jupiter => {
            if (90.0..120.0).contains(&a) {
                v = 45.0 + 0.5 * (a - 90.0);
            } else if (120.0..150.0).contains(&a) {
                v = 2.0 * (150.0 - a);
            } else if (210.0..240.0).contains(&a) {
                v = 45.0 + 0.5 * (a - 210.0);
            }
        }
        _ => {}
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
    fn drik_bala_matches_pyjhora_planet_block() {
        // Chennai chart: full longitudes Su..Ke.
        let lon = [
            232.7004, 188.0946, 146.6749, 251.0716, 266.9632, // Su Mo Ma Me Ju
            204.8523, 337.9424, 162.8372, 342.8372, // Ve Sa Ra Ke
        ];
        // PyJHora's aspect % (rows = aspecting Su..Ke, cols = aspected Su..Ke).
        let want: [[u8; 9]; 9] = [
            [0, 0, 22, 0, 4, 0, 62, 8, 58],
            [12, 0, 0, 30, 56, 0, 0, 0, 16],
            [68, 10, 0, 87, 99, 23, 91, 0, 87],
            [0, 2, 37, 0, 0, 0, 70, 24, 74],
            [0, 16, 100, 0, 0, 2, 43, 37, 51],
            [0, 0, 0, 14, 29, 0, 28, 0, 20],
            [38, 75, 62, 90, 37, 61, 0, 96, 0],
            [41, 0, 0, 72, 63, 10, 84, 0, 100],
            [42, 79, 46, 26, 13, 65, 0, 100, 0],
        ];
        for asp in 0..9 {
            for tgt in 0..9 {
                let angle = lon[tgt] - lon[asp];
                let got = drishti_percent(angle, Graha::ALL[asp]);
                assert_eq!(got, want[asp][tgt], "aspecting {asp} → {tgt}");
            }
        }
    }
}
