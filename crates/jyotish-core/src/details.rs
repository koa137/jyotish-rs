//! Per-body details from Jagannatha Hora's "key info" panels: Pushkara bhaga
//! and navamsa, Mrityu bhaga, the drekkana's nature, Baladi avastha, the tara
//! from the Moon, combustion and planetary war — each table and rule read
//! from JHora's own code (its defaults where it offers options).

use crate::graha::Graha;

/// Degree-within-sign (1-based) of each sign's Pushkara bhaga — JHora's default
/// ("Jataka Parijata") table, Aries..Pisces.
const PUSHKARA_BHAGA: [f64; 12] = [21.0, 14.0, 18.0, 8.0, 19.0, 9.0, 24.0, 11.0, 23.0, 14.0, 19.0, 9.0];

/// Sri C.S. Patel's Pushkara bhaga table (by element: fire 21, earth 14, air
/// 24, water 7), JHora's alternative.
const PUSHKARA_BHAGA_PATEL: [f64; 12] = [21.0, 14.0, 24.0, 7.0, 21.0, 14.0, 24.0, 7.0, 21.0, 14.0, 24.0, 7.0];

/// Where the one-degree region of a bhaga given as degree `n` lies (JHora's
/// Mrityu bhaga preference): starting there (n…n+1), centred on it, or the
/// nth degree itself (n−1…n, the default).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BhagaRegion {
    StartsThere,
    MidPoint,
    #[default]
    NthDegree,
}

/// Distance (degrees) from the centre of a one-degree sensitive span ending at
/// `degree` of the sign `lon` falls in.
fn from_span_centre(lon: f64, degree: f64) -> f64 {
    from_region_centre(lon, degree, BhagaRegion::NthDegree)
}

/// Distance (degrees) from the centre of the one-degree region of `degree` in
/// the sign `lon` falls in.
fn from_region_centre(lon: f64, degree: f64, region: BhagaRegion) -> f64 {
    let sign = (lon.rem_euclid(360.0) / 30.0).floor();
    let shift = match region {
        BhagaRegion::StartsThere => 0.5,
        BhagaRegion::MidPoint => 0.0,
        BhagaRegion::NthDegree => -0.5,
    };
    let centre = sign * 30.0 + degree + shift;
    let d = (lon - centre).rem_euclid(360.0);
    if d > 180.0 {
        360.0 - d
    } else {
        d
    }
}

/// Distance from the sign's Pushkara bhaga (its degree's centre), and whether
/// the point lies in it (within half a degree).
pub fn pushkara_bhaga(lon: f64) -> (f64, bool) {
    pushkara_bhaga_with(lon, false)
}

/// [`pushkara_bhaga`] by Jataka Parijata's table, or C.S. Patel's.
pub fn pushkara_bhaga_with(lon: f64, patel: bool) -> (f64, bool) {
    let sign = (lon.rem_euclid(360.0) / 30.0) as usize % 12;
    let table = if patel { &PUSHKARA_BHAGA_PATEL } else { &PUSHKARA_BHAGA };
    let d = from_span_centre(lon, table[sign]);
    (d, d <= 0.5)
}

/// Navamsa signs that are Pushkara, by element (fire, earth, air, water):
/// Libra/Sagittarius, Pisces/Taurus, Pisces/Taurus, Cancer/Virgo.
const PUSHKARAMSA_SIGNS: [[usize; 2]; 4] = [[6, 8], [11, 1], [11, 1], [3, 5]];

/// Whether the point is in a Pushkara navamsa: by the element of its sign, the
/// navamsa must fall in Libra/Sagittarius (fire), Pisces/Taurus (earth and
/// air) or Cancer/Virgo (water).
pub fn pushkaramsa(lon: f64) -> bool {
    let lon = lon.rem_euclid(360.0);
    let element = (lon / 30.0) as usize % 4;
    let navamsa = (lon * 9.0 / 30.0) as usize % 12;
    PUSHKARAMSA_SIGNS[element].contains(&navamsa)
}

/// Whether the point is in a Pushkara navamsa that is also its own sign's
/// navamsa (vargottama): Taurus 13°20′–16°40′, Cancer 0°–3°20′ or
/// Sagittarius 26°40′–30°.
pub fn pushkara_vargottama(lon: f64) -> bool {
    let lon = lon.rem_euclid(360.0);
    pushkaramsa(lon) && (lon * 9.0 / 30.0) as usize % 12 == (lon / 30.0) as usize % 12
}

/// The Pushkara bhaga's degree (1-based) in `sign` (0 = Aries), by Jataka
/// Parijata's table or C.S. Patel's.
pub fn pushkara_bhaga_degree(sign: usize, patel: bool) -> f64 {
    let table = if patel { &PUSHKARA_BHAGA_PATEL } else { &PUSHKARA_BHAGA };
    table[sign % 12]
}

/// One Pushkara navamsa within a sign: degrees within the sign (`start`
/// inclusive, `end` exclusive), the navamsa's sign (0 = Aries), and whether
/// that is the sign itself (vargottama).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PushkaraNavamsa {
    pub start: f64,
    pub end: f64,
    pub navamsa_sign: usize,
    pub vargottama: bool,
}

/// The two Pushkara navamsas of `sign` (0 = Aries), in order through the sign.
pub fn pushkara_navamsas(sign: usize) -> [PushkaraNavamsa; 2] {
    let sign = sign % 12;
    let span = 30.0 / 9.0;
    let mut found = (0..9).filter_map(|k| {
        let navamsa_sign = (sign * 9 + k) % 12;
        PUSHKARAMSA_SIGNS[sign % 4].contains(&navamsa_sign).then(|| PushkaraNavamsa {
            start: k as f64 * span,
            end: (k + 1) as f64 * span,
            navamsa_sign,
            vargottama: navamsa_sign == sign,
        })
    });
    let first = found.next().expect("every sign has two Pushkara navamsas");
    let second = found.next().expect("every sign has two Pushkara navamsas");
    [first, second]
}

/// Mrityu bhaga degrees (1-based) per sign, JHora's default table: rows Sun..
/// Ketu, then the lagna.
const MRITYU_BHAGA: [[f64; 12]; 10] = [
    [20.0, 9.0, 12.0, 6.0, 8.0, 24.0, 16.0, 17.0, 22.0, 2.0, 3.0, 23.0],
    [8.0, 25.0, 22.0, 22.0, 21.0, 1.0, 4.0, 23.0, 18.0, 20.0, 20.0, 10.0],
    [19.0, 28.0, 25.0, 23.0, 29.0, 28.0, 14.0, 21.0, 2.0, 15.0, 11.0, 6.0],
    [15.0, 14.0, 13.0, 12.0, 8.0, 18.0, 20.0, 10.0, 21.0, 22.0, 7.0, 5.0],
    [19.0, 29.0, 12.0, 27.0, 6.0, 4.0, 13.0, 10.0, 17.0, 11.0, 15.0, 28.0],
    [28.0, 15.0, 11.0, 17.0, 10.0, 13.0, 4.0, 6.0, 27.0, 12.0, 29.0, 19.0],
    [10.0, 4.0, 7.0, 9.0, 12.0, 16.0, 3.0, 18.0, 28.0, 14.0, 13.0, 15.0],
    [14.0, 13.0, 12.0, 11.0, 24.0, 23.0, 22.0, 21.0, 10.0, 20.0, 18.0, 8.0],
    [8.0, 18.0, 20.0, 10.0, 21.0, 22.0, 23.0, 24.0, 11.0, 12.0, 13.0, 14.0],
    [1.0, 9.0, 22.0, 22.0, 25.0, 2.0, 4.0, 23.0, 18.0, 20.0, 24.0, 10.0],
];

/// Distance from a body's Mrityu bhaga in its sign, and whether it lies in it.
/// `body` is a graha, or `None` for the lagna.
pub fn mrityu_bhaga(body: Option<Graha>, lon: f64) -> (f64, bool) {
    mrityu_bhaga_with(body, lon, false, BhagaRegion::NthDegree)
}

/// The Moon's Mrityu bhagas per Phala Deepika and Brihat Prajapatyam (JHora's
/// alternative to the Saravali / Jataka Parijata row).
const MRITYU_BHAGA_MOON_PHALA_DEEPIKA: [f64; 12] =
    [26.0, 12.0, 13.0, 25.0, 24.0, 11.0, 26.0, 14.0, 13.0, 25.0, 5.0, 12.0];

/// [`mrityu_bhaga`] with JHora's preferences: the Moon's alternative table and
/// where the one-degree region lies.
pub fn mrityu_bhaga_with(
    body: Option<Graha>,
    lon: f64,
    phala_deepika_moon: bool,
    region: BhagaRegion,
) -> (f64, bool) {
    let row = body.map_or(9, |g| g.index());
    let sign = (lon.rem_euclid(360.0) / 30.0) as usize % 12;
    let degree = if phala_deepika_moon && body == Some(Graha::Moon) {
        MRITYU_BHAGA_MOON_PHALA_DEEPIKA[sign]
    } else {
        MRITYU_BHAGA[row][sign]
    };
    let d = from_region_centre(lon, degree, region);
    (d, d <= 0.5)
}

/// The nature JHora gives each of the 36 drekkanas (empty where none).
const DREKKANA_NATURE: [&str; 36] = [
    "Ayudha (weapon), Kroora (cruel)",
    "Mriga (animal), Subha (auspicious)",
    "Ayudha (weapon), Misra (mixed)",
    "Agni (fire), Misra (mixed)",
    "Mriga (animal)",
    "",
    "",
    "Pakshi (bird)",
    "Ayudha (weapon)",
    "Chatushpada (quadruped)",
    "Sarpa (snake)",
    "Sarpa (snake)",
    "Chatushpada (quadruped), Kroora (cruel), Pakshi (bird)",
    "Ayudha (weapon)",
    "Ayudha (weapon), Kroora (cruel)",
    "Agni (fire)",
    "",
    "",
    "",
    "Pakshi (bird)",
    "Ayudha (weapon), Chatushpada (quadruped)",
    "Sarpa (snake), Kroora (cruel)",
    "Sarpa (snake), Kroora (cruel)",
    "Chatushpada (quadruped), Kroora (cruel)",
    "Ayudha (weapon), Chatushpada (quadruped)",
    "",
    "Ayudha (weapon)",
    "Nigala, Kroora (cruel), Chatushpada (quadruped)",
    "",
    "Ayudha (weapon)",
    "Pakshi (bird), Kroora (cruel)",
    "Agni (fire)",
    "",
    "",
    "",
    "Sarpa (snake)",
];

/// The nature of the drekkana (10° of a sign) a point occupies.
pub fn drekkana_nature(lon: f64) -> &'static str {
    DREKKANA_NATURE[(lon.rem_euclid(360.0) / 10.0) as usize % 36]
}

/// Baladi avastha by degree in sign: 6° steps Baala, Kumara, Yuva, Vriddha,
/// Mrita in odd signs, reversed in even signs.
pub fn baladi(lon: f64) -> &'static str {
    const NAMES: [&str; 5] =
        ["Baala (infant)", "Kumara (adolescent)", "Yuva (young)", "Vriddha (old)", "Mrita (dead)"];
    let lon = lon.rem_euclid(360.0);
    let step = ((lon % 30.0) / 6.0) as usize % 5;
    let odd_sign = ((lon / 30.0) as usize).is_multiple_of(2);
    NAMES[if odd_sign { step } else { 4 - step }]
}

/// The tara of a nakshatra counted from another (usually the Moon's): its
/// position 0–8 in the nine-fold cycle and the name.
pub fn tara(from_nakshatra: usize, to_nakshatra: usize) -> (usize, &'static str) {
    const NAMES: [&str; 9] =
        ["Janma", "Sampat", "Vipat", "Kshema", "Pratyak", "Saadhana", "Naidhana", "Mitra", "Parama Mitra"];
    let i = (to_nakshatra + 27 - from_nakshatra % 27) % 27 % 9;
    (i, NAMES[i])
}

/// Combust in JHora's key-info panel: Mars..Saturn within 6° of the Sun.
pub fn combust(g: Graha, lon: f64, sun: f64) -> bool {
    if !matches!(g, Graha::Mars | Graha::Mercury | Graha::Jupiter | Graha::Venus | Graha::Saturn) {
        return false;
    }
    let d = (lon - sun).rem_euclid(360.0);
    (if d > 180.0 { 360.0 - d } else { d }) < 6.0
}

/// Planetary war as JHora's panel shows it: for each of the nine grahas,
/// whether it "wins" (is up to 1° ahead of another graha) and "loses" (is up
/// to 1° behind one).
pub fn graha_yuddha(longitudes: &[f64; 9]) -> [(bool, bool); 9] {
    let mut out = [(false, false); 9];
    for i in 0..9 {
        for j in 0..9 {
            if i == j {
                continue;
            }
            if (longitudes[i] - longitudes[j]).rem_euclid(360.0) <= 1.0 {
                out[i].0 = true;
            }
            if (longitudes[j] - longitudes[i]).rem_euclid(360.0) <= 1.0 {
                out[i].1 = true;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pushkara() {
        // Aries 21st degree spans 20–21°, centre 20.5°.
        let (d, inside) = pushkara_bhaga(20.6);
        assert!((d - 0.1).abs() < 1e-9 && inside);
        assert!(!pushkara_bhaga(25.0).1);
        // Aries (fire) navamsas in Libra (7th, 20–23.33°) and Sagittarius (9th).
        assert!(pushkaramsa(21.0));
        assert!(pushkaramsa(28.0));
        assert!(!pushkaramsa(1.0));
    }

    #[test]
    fn pushkara_reference_per_sign() {
        assert_eq!(pushkara_bhaga_degree(0, false), 21.0);
        assert_eq!(pushkara_bhaga_degree(2, false), 18.0);
        assert_eq!(pushkara_bhaga_degree(2, true), 24.0);
        // Aries: Libra (20–23°20′) and Sagittarius (26°40′–30°), neither vargottama.
        let a = pushkara_navamsas(0);
        assert_eq!((a[0].navamsa_sign, a[1].navamsa_sign), (6, 8));
        assert!((a[0].start - 20.0).abs() < 1e-9 && (a[0].end - 70.0 / 3.0).abs() < 1e-9);
        assert!((a[1].start - 80.0 / 3.0).abs() < 1e-9 && (a[1].end - 30.0).abs() < 1e-9);
        assert!(!a[0].vargottama && !a[1].vargottama);
        // The vargottama Pushkara navamsas: Taurus 13°20′–16°40′, Cancer 0–3°20′,
        // Sagittarius 26°40′–30°, and no others.
        let varg: Vec<(usize, f64)> = (0..12)
            .flat_map(|s| pushkara_navamsas(s).into_iter().filter(|n| n.vargottama).map(move |n| (s, n.start)))
            .collect();
        assert_eq!(varg.len(), 3);
        assert_eq!((varg[0].0, varg[1].0, varg[2].0), (1, 3, 8));
        assert!((varg[0].1 - 40.0 / 3.0).abs() < 1e-9 && varg[1].1 == 0.0);
        // `pushkara_vargottama` marks exactly those three spans.
        assert!(
            pushkara_vargottama(30.0 + 15.0)
                && pushkara_vargottama(90.0 + 1.0)
                && pushkara_vargottama(240.0 + 29.9)
        );
        assert!(!pushkara_vargottama(30.0 + 8.0) && !pushkara_vargottama(240.0 + 21.0));
        // The ranges agree with `pushkaramsa` at every 0.05° step.
        for i in 0..7200 {
            let lon = i as f64 * 0.05 + 0.01;
            let (sign, deg) = ((lon / 30.0) as usize, lon % 30.0);
            let inside = pushkara_navamsas(sign).iter().any(|n| deg >= n.start && deg < n.end);
            assert_eq!(inside, pushkaramsa(lon), "lon {lon}");
        }
    }

    #[test]
    fn mrityu_and_drekkana() {
        // Sun's Mrityu bhaga in Aries is the 20th degree (19–20°).
        assert!(mrityu_bhaga(Some(Graha::Sun), 19.5).1);
        assert!(!mrityu_bhaga(Some(Graha::Sun), 22.0).1);
        assert!(mrityu_bhaga(None, 0.5).1);
        assert_eq!(drekkana_nature(5.0), "Ayudha (weapon), Kroora (cruel)");
        assert_eq!(drekkana_nature(355.0), "Sarpa (snake)");
    }

    #[test]
    fn bhaga_preferences() {
        // Aries' Pushkara bhaga: 21st degree in both tables; Taurus differs not,
        // Gemini does (18 by Jataka Parijata, 24 by C.S. Patel).
        assert!(pushkara_bhaga_with(60.0 + 17.5, false).1);
        assert!(pushkara_bhaga_with(60.0 + 23.5, true).1);
        // The Moon's Mrityu bhaga in Aries: 8 (Saravali) or 26 (Phala Deepika).
        assert!(mrityu_bhaga_with(Some(Graha::Moon), 7.5, false, BhagaRegion::NthDegree).1);
        assert!(mrityu_bhaga_with(Some(Graha::Moon), 25.5, true, BhagaRegion::NthDegree).1);
        // Region: 8 starting there is 8–9°, centred 7.5–8.5°.
        assert!(mrityu_bhaga_with(Some(Graha::Moon), 8.7, false, BhagaRegion::StartsThere).1);
        assert!(!mrityu_bhaga_with(Some(Graha::Moon), 8.7, false, BhagaRegion::MidPoint).1);
    }

    #[test]
    fn baladi_and_tara() {
        assert_eq!(baladi(2.0), "Baala (infant)"); // Aries (odd)
        assert_eq!(baladi(32.0), "Mrita (dead)"); // Taurus (even), reversed
        assert_eq!(baladi(57.0), "Baala (infant)");
        assert_eq!(tara(0, 0).1, "Janma");
        assert_eq!(tara(0, 1).1, "Sampat");
        assert_eq!(tara(5, 4).1, "Parama Mitra");
    }

    #[test]
    fn war_and_combustion() {
        let mut l = [0.0; 9];
        for (i, x) in l.iter_mut().enumerate() {
            *x = i as f64 * 30.0;
        }
        l[4] = 61.0; // Jupiter 1° ahead of Mars (60°)
        let w = graha_yuddha(&l);
        assert_eq!(w[4], (true, false));
        assert_eq!(w[2], (false, true));
        assert!(combust(Graha::Mars, 5.0, 0.0));
        assert!(!combust(Graha::Moon, 1.0, 0.0));
    }
}
