//! The bhava (chalit) chakra as Jagannatha Hora computes it: each body moved
//! into the house it occupies by degree. From the lagna in the rasi chart the
//! houses follow the chosen house system; from any other reference, or in a
//! divisional chart, they are equal 30° houses anchored on the reference.

use crate::angle::normalize_degrees;

/// JHora's house systems (its `HouseTypeWanted`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HouseType {
    /// Each rasi is a house.
    Rasi,
    /// Equal houses, 30° each (JHora's default).
    Equal,
    /// Equal houses anchored on the middle of the lagna's nakshatra pada.
    EqualPadas,
    /// Cusps from a Swiss Ephemeris house system (its letter: 'O' Porphyry /
    /// Sripathi, 'P' Placidus, 'K' Koch, 'R' Regiomontanus, 'C' Campanus,
    /// 'X' axial rotation, 'T' Polich/Page, 'B' Alcabitus).
    Swiss(u8),
}

impl HouseType {
    /// From JHora's `HouseTypeWanted` number (Sri Surya Siddhanta houses, 11,
    /// aren't supported and fall back to equal).
    pub fn from_jhora(n: u8) -> HouseType {
        match n {
            0 => HouseType::Rasi,
            2 => HouseType::EqualPadas,
            3 => HouseType::Swiss(b'O'),
            4 => HouseType::Swiss(b'P'),
            5 => HouseType::Swiss(b'K'),
            6 => HouseType::Swiss(b'R'),
            7 => HouseType::Swiss(b'C'),
            8 => HouseType::Swiss(b'X'),
            9 => HouseType::Swiss(b'T'),
            10 => HouseType::Swiss(b'B'),
            _ => HouseType::Equal,
        }
    }
}

/// The twelve houses as `(start, end)` longitudes from the lagna. `cusps` are
/// the house system's cusps (house 1 first) for [`HouseType::Swiss`] and
/// [`HouseType::Equal`]; with `lagna_in_middle` each cusp is its house's
/// middle and the house runs halfway to its neighbours' cusps, otherwise a
/// house runs from its cusp to the next.
pub fn house_spans(
    kind: HouseType,
    lagna: f64,
    cusps: &[f64; 12],
    lagna_in_middle: bool,
) -> [(f64, f64); 12] {
    let n = normalize_degrees;
    match kind {
        HouseType::Rasi => {
            let first = (lagna / 30.0).floor() * 30.0;
            std::array::from_fn(|i| (n(first + 30.0 * i as f64), n(first + 30.0 * (i + 1) as f64)))
        }
        HouseType::EqualPadas => {
            let anchor = (lagna / (40.0 / 12.0)).floor() * (40.0 / 12.0) + 20.0 / 12.0;
            std::array::from_fn(|i| {
                let c = anchor + 30.0 * i as f64;
                if lagna_in_middle {
                    (n(c - 15.0), n(c + 15.0))
                } else {
                    (n(c), n(c + 30.0))
                }
            })
        }
        HouseType::Equal | HouseType::Swiss(_) => std::array::from_fn(|i| {
            let (prev, c, next) = (cusps[(i + 11) % 12], cusps[i], cusps[(i + 1) % 12]);
            if lagna_in_middle {
                (n(prev + n(c - prev) * 0.5), n(c + n(next - c) * 0.5))
            } else {
                (n(c), n(next))
            }
        }),
    }
}

/// The house (0 = the first) holding `longitude` (a house includes its end,
/// as in JHora).
pub fn house_of(longitude: f64, spans: &[(f64, f64); 12]) -> usize {
    spans
        .iter()
        .position(|&(s, e)| normalize_degrees(longitude - s) <= normalize_degrees(e - s))
        .unwrap_or(0)
}

/// The sign a body takes in the bhava chakra when the houses are equal and
/// anchored on a reference (any reference other than the rasi lagna, or any
/// divisional chart): the body's own sign, moved back or on by one when its
/// degree falls outside the reference's house there. `body_degree` and
/// `reference_degree` are degrees within their signs; `node_reversed` is set
/// when the reference is Rahu or Ketu and their bhavas are reckoned
/// anti-zodiacally.
pub fn equal_bhava_sign(
    body_sign: usize,
    body_degree: f64,
    reference_degree: f64,
    lagna_in_middle: bool,
    node_reversed: bool,
) -> usize {
    let back = (body_sign + 11) % 12;
    let on = (body_sign + 1) % 12;
    if lagna_in_middle {
        if reference_degree < 15.0 {
            if reference_degree + 15.0 <= body_degree {
                return on;
            }
        } else if reference_degree - 15.0 > body_degree {
            return back;
        }
        return body_sign;
    }
    if node_reversed {
        if body_degree > reference_degree {
            return on;
        }
    } else if body_degree < reference_degree {
        return back;
    }
    body_sign
}

#[cfg(test)]
mod tests {
    use super::*;

    fn equal(lagna: f64) -> [f64; 12] {
        std::array::from_fn(|i| normalize_degrees(lagna + 30.0 * i as f64))
    }

    #[test]
    fn equal_houses_put_the_lagna_in_the_middle() {
        let lagna = 100.0;
        let spans = house_spans(HouseType::Equal, lagna, &equal(lagna), true);
        assert_eq!(spans[0], (85.0, 115.0));
        assert_eq!(house_of(84.0, &spans), 11);
        assert_eq!(house_of(110.0, &spans), 0);
        assert_eq!(house_of(116.0, &spans), 1);
        // From the lagna's beginning instead.
        let begin = house_spans(HouseType::Equal, lagna, &equal(lagna), false);
        assert_eq!(begin[0], (100.0, 130.0));
        assert_eq!(house_of(99.0, &begin), 11);
    }

    #[test]
    fn rasi_and_pada_houses() {
        let spans = house_spans(HouseType::Rasi, 100.0, &equal(100.0), true);
        assert_eq!(spans[0], (90.0, 120.0));
        // 100° is in Pushya's 3rd pada (96°40′–100°); its middle is 98°20′.
        let p = house_spans(HouseType::EqualPadas, 99.0, &equal(99.0), false);
        assert!((p[0].0 - (96.0 + 40.0 / 60.0 + 100.0 / 60.0)).abs() < 1e-9);
    }

    #[test]
    fn unequal_cusps_split_halfway() {
        let mut c = equal(0.0);
        c[1] = 40.0; // a wide first house
        let spans = house_spans(HouseType::Swiss(b'O'), 0.0, &c, true);
        assert_eq!(spans[0], (345.0, 20.0));
        assert_eq!(spans[1], (20.0, 50.0));
    }

    #[test]
    fn equal_bhavas_from_a_reference() {
        // Reference at 20° (middle): a body at 4° goes back a sign, at 10° stays.
        assert_eq!(equal_bhava_sign(3, 4.0, 20.0, true, false), 2);
        assert_eq!(equal_bhava_sign(3, 10.0, 20.0, true, false), 3);
        // Reference at 10°: a body at 26° moves on.
        assert_eq!(equal_bhava_sign(3, 26.0, 10.0, true, false), 4);
        // From the beginning: below the reference's degree goes back…
        assert_eq!(equal_bhava_sign(3, 5.0, 10.0, false, false), 2);
        // …but from Rahu/Ketu reckoned backward, above it goes on.
        assert_eq!(equal_bhava_sign(3, 15.0, 10.0, false, true), 4);
        assert_eq!(equal_bhava_sign(3, 5.0, 10.0, false, true), 3);
    }
}
