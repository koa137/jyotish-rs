//! Tajaka (Varshaphala) annual-chart rules: the year length, Muntha, the five
//! office-bearers (Pancha-adhikaris), their strengths (Pancha Vargeeya and
//! Harsha bala), and the year lord chosen from them.
//!
//! Finding the annual moment needs the ephemeris, so that lives with the
//! caller; this module holds the arithmetic and the tables, after JHora's
//! "Tajaka Calculation Options".

use crate::graha::Graha;
use crate::rashi::Rashi;

/// Mean tropical year in days (JHora's value).
pub const TROPICAL_YEAR_DAYS: f64 = 365.242_19;
/// Mean sidereal year in days (JHora's value).
pub const SIDEREAL_YEAR_DAYS: f64 = 365.256_364;

/// Which return marks the start of a Tajaka year.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SolarYear {
    /// The Sun back at its natal tropical longitude (JHora's default).
    #[default]
    Tropical,
    /// The Sun back at its natal sidereal longitude.
    Sidereal,
}

impl SolarYear {
    /// The mean length of this year, in days.
    pub fn mean_days(self) -> f64 {
        match self {
            SolarYear::Tropical => TROPICAL_YEAR_DAYS,
            SolarYear::Sidereal => SIDEREAL_YEAR_DAYS,
        }
    }
}

/// Whether the annual moment follows the true Sun or a uniform mean Sun.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SolarMotion {
    /// The moment the true Sun returns to its natal longitude.
    #[default]
    Exact,
    /// Birth plus whole mean years: no ephemeris search.
    Mean,
}

/// Muntha: the natal lagna progressed one sign per completed year.
/// `natal_lagna` is the lagna sign of whichever chart the Muntha is for — the
/// rasi, or a varga when Muntha is reckoned in each varga chart.
pub fn muntha(natal_lagna: Rashi, years_completed: i32) -> Rashi {
    Rashi::ALL[(natal_lagna.index() as i32 + years_completed).rem_euclid(12) as usize]
}

/// The Tajaka tri-rasi lord of a sign, by day or by night.
pub fn tri_rasi_lord(sign: Rashi, day: bool) -> Graha {
    use Graha::*;
    const DAY: [Graha; 12] = [
        Sun, Venus, Saturn, Venus, Jupiter, Moon, Mercury, Mars, Saturn, Mars, Jupiter, Moon,
    ];
    const NIGHT: [Graha; 12] = [
        Jupiter, Moon, Mercury, Mars, Sun, Venus, Saturn, Venus, Saturn, Mars, Jupiter, Moon,
    ];
    if day {
        DAY[sign.index()]
    } else {
        NIGHT[sign.index()]
    }
}

/// Whether a chart is a day chart: the Sun above the horizon, i.e. in the half
/// of the ecliptic running from the descendant through the MC to the lagna.
pub fn is_day_chart(sun_longitude: f64, lagna_longitude: f64) -> bool {
    (sun_longitude - lagna_longitude).rem_euclid(360.0) >= 180.0
}

/// The five office-bearers of a Tajaka year, from which the year lord
/// (Varsheshvara) is chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OfficeBearers {
    /// Lord of the Muntha sign.
    pub muntha_lord: Graha,
    /// Lord of the natal lagna (Janma lagna).
    pub janma_lagna_lord: Graha,
    /// Lord of the annual lagna (Varsha lagna).
    pub varsha_lagna_lord: Graha,
    /// Tri-rasi lord of the annual lagna.
    pub tri_rasi_lord: Graha,
    /// Day: lord of the Sun's sign; night: lord of the Moon's sign.
    pub dina_ratri_lord: Graha,
    /// Whether the annual chart is a day chart.
    pub day: bool,
}

/// The office-bearers from the D1 natal lagna, the D1 Muntha, and the annual
/// chart's lagna, Sun and Moon (sidereal longitudes).
pub fn office_bearers(
    natal_lagna: Rashi,
    muntha: Rashi,
    annual_lagna: f64,
    annual_sun: f64,
    annual_moon: f64,
) -> OfficeBearers {
    let day = is_day_chart(annual_sun, annual_lagna);
    let lagna_sign = Rashi::from_longitude(annual_lagna);
    let luminary = if day { annual_sun } else { annual_moon };
    OfficeBearers {
        muntha_lord: muntha.lord(),
        janma_lagna_lord: natal_lagna.lord(),
        varsha_lagna_lord: lagna_sign.lord(),
        tri_rasi_lord: tri_rasi_lord(lagna_sign, day),
        dina_ratri_lord: Rashi::from_longitude(luminary).lord(),
        day,
    }
}

/// Tajaka friendship: the planets fall in two camps — Sun, Moon, Mars and
/// Jupiter against Mercury, Venus and Saturn. Friends within a camp, enemies
/// across it. (As JHora tabulates it for Pancha Vargeeya Bala.)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TajakaRelation {
    Own,
    Friend,
    Enemy,
}

/// The Tajaka relation of `planet` to `lord` (the lord of a sign it occupies).
/// Only the seven planets take part; a node on either side counts as enemy.
pub fn tajaka_relation(planet: Graha, lord: Graha) -> TajakaRelation {
    use Graha::*;
    let camp = |g: Graha| match g {
        Sun | Moon | Mars | Jupiter => Some(0),
        Mercury | Venus | Saturn => Some(1),
        Rahu | Ketu => None,
    };
    if planet == lord {
        TajakaRelation::Own
    } else if camp(planet).is_some() && camp(planet) == camp(lord) {
        TajakaRelation::Friend
    } else {
        TajakaRelation::Enemy
    }
}

/// The Hadda (term) lords and the degree each term ends at, per sign — the
/// Egyptian terms, as JHora tabulates them.
const HADDA: [([Graha; 5], [f64; 4]); 12] = {
    use Graha::*;
    [
        (
            [Jupiter, Venus, Mercury, Mars, Saturn],
            [6.0, 12.0, 20.0, 25.0],
        ),
        (
            [Venus, Mercury, Jupiter, Saturn, Mars],
            [8.0, 14.0, 22.0, 27.0],
        ),
        (
            [Mercury, Venus, Jupiter, Mars, Saturn],
            [6.0, 12.0, 17.0, 24.0],
        ),
        (
            [Mars, Venus, Mercury, Jupiter, Saturn],
            [7.0, 13.0, 19.0, 26.0],
        ),
        (
            [Jupiter, Venus, Saturn, Mercury, Mars],
            [6.0, 11.0, 18.0, 24.0],
        ),
        (
            [Mercury, Venus, Jupiter, Mars, Saturn],
            [7.0, 17.0, 21.0, 28.0],
        ),
        (
            [Saturn, Mercury, Jupiter, Venus, Mars],
            [6.0, 14.0, 21.0, 28.0],
        ),
        (
            [Mars, Venus, Mercury, Jupiter, Saturn],
            [7.0, 11.0, 19.0, 24.0],
        ),
        (
            [Jupiter, Venus, Mercury, Mars, Saturn],
            [12.0, 17.0, 21.0, 26.0],
        ),
        (
            [Mercury, Jupiter, Venus, Saturn, Mars],
            [7.0, 14.0, 22.0, 26.0],
        ),
        (
            [Mercury, Venus, Jupiter, Mars, Saturn],
            [7.0, 13.0, 20.0, 25.0],
        ),
        (
            [Venus, Jupiter, Mercury, Mars, Saturn],
            [12.0, 16.0, 19.0, 28.0],
        ),
    ]
};

/// The lord of the Hadda (term) a sidereal longitude falls in. A degree on a
/// boundary belongs to the next term.
pub fn hadda_lord(longitude: f64) -> Graha {
    let lon = longitude.rem_euclid(360.0);
    let (lords, ends) = &HADDA[(lon / 30.0) as usize % 12];
    let deg = lon % 30.0;
    lords[ends.iter().take_while(|&&e| deg >= e).count()]
}

/// Uchcha (exaltation) bala in virupas, 0–60: the distance from the planet's
/// debilitation point, divided by 3.
pub fn uchcha_virupas(planet: Graha, longitude: f64) -> f64 {
    const DEBILITATION: [f64; 7] = [190.0, 213.0, 118.0, 345.0, 275.0, 177.0, 20.0];
    let Some(&deb) = DEBILITATION.get(planet.index()) else {
        return 0.0;
    };
    let d = (longitude - deb).rem_euclid(360.0);
    (if d > 180.0 { 360.0 - d } else { d }) / 3.0
}

/// Pancha Vargeeya Bala (five-fold strength) of one of the seven planets, in
/// the units JHora shows (0–20):
/// `(kshetra + uchcha/3 + hadda + drekkana + navamsa) / 4`, where the four
/// sign-based parts score own / friend / enemy (Tajaka relation with the
/// lord): kshetra 30/15/7.5, hadda 15/7.5/3.75, drekkana 10/5/2.5, navamsa
/// 5/2.5/1.25. `d3_sign` and `d9_sign` are the planet's drekkana and navamsa.
pub fn pancha_vargeeya_bala(planet: Graha, longitude: f64, d3_sign: Rashi, d9_sign: Rashi) -> f64 {
    let score = |lord: Graha, own: f64| match tajaka_relation(planet, lord) {
        TajakaRelation::Own => own,
        TajakaRelation::Friend => own / 2.0,
        TajakaRelation::Enemy => own / 4.0,
    };
    let kshetra = score(Rashi::from_longitude(longitude).lord(), 30.0);
    let hadda = score(hadda_lord(longitude), 15.0);
    let drekkana = score(d3_sign.lord(), 10.0);
    let navamsa = score(d9_sign.lord(), 5.0);
    (kshetra + uchcha_virupas(planet, longitude) / 3.0 + hadda + drekkana + navamsa) / 4.0
}

/// JHora's label for a Pancha Vargeeya Bala value: 0 (below 5), 1 Ordinary,
/// 2 Powerful, 3 Very Strong, 4 Extraordinary (20 and over).
pub fn pancha_vargeeya_class(bala: f64) -> u8 {
    [5.0, 10.0, 15.0, 20.0]
        .iter()
        .take_while(|&&t| bala >= t)
        .count() as u8
}

/// Harsha Bala (0–20 in steps of 5) of one of the seven planets in an annual
/// chart, by the four classical Tajaka conditions:
/// 1. in its house of joy — Sun 9th, Moon 3rd, Mars 6th, Mercury 1st,
///    Jupiter 11th, Venus 5th, Saturn 12th from the annual lagna;
/// 2. in its own or exaltation sign;
/// 3. a feminine planet (Moon, Mercury, Venus, Saturn) in a feminine house
///    (1–3, 7–9) or a masculine one (Sun, Mars, Jupiter) in 4–6, 10–12;
/// 4. a masculine planet in a day chart, or a feminine one at night.
///
/// `house` is 1–12 from the annual lagna. Classical rule set; JHora's own
/// routine has not yet been located to confirm it.
pub fn harsha_bala(planet: Graha, house: u8, sign: Rashi, day: bool) -> u8 {
    use Graha::*;
    const JOY: [u8; 7] = [9, 3, 6, 1, 11, 5, 12];
    let Some(&joy) = JOY.get(planet.index()) else {
        return 0;
    };
    let masculine = matches!(planet, Sun | Mars | Jupiter);
    let feminine_house = matches!(house, 1..=3 | 7..=9);
    let own_or_exalted = crate::dignity::natural_strength(planet, sign) >= 4;
    let mut score = 0;
    if house == joy {
        score += 5;
    }
    if own_or_exalted {
        score += 5;
    }
    if masculine != feminine_house {
        score += 5;
    }
    if masculine == day {
        score += 5;
    }
    score
}

/// Whether a planet in `house` (1–12 from the lagna) aspects the lagna in
/// Tajaka: every relation but the 2/12 and 6/8 ones (conjunction included).
pub fn tajaka_aspects_lagna(house: u8) -> bool {
    !matches!(house, 2 | 6 | 8 | 12)
}

/// The year lord (Varsheshvara): of the office-bearers, the strongest by
/// Pancha Vargeeya Bala among those aspecting the annual lagna; if none
/// aspects it, the strongest of all. Ties keep the office order (Muntha lord,
/// Janma lagna lord, Varsha lagna lord, tri-rasi lord, dina-ratri lord).
/// `strength` and `house_of` give each graha's bala and house from the annual
/// lagna. Classical rule — JHora shows the strengths but names no year lord.
pub fn year_lord(
    bearers: &OfficeBearers,
    strength: impl Fn(Graha) -> f64,
    house_of: impl Fn(Graha) -> u8,
) -> Graha {
    let candidates = [
        bearers.muntha_lord,
        bearers.janma_lagna_lord,
        bearers.varsha_lagna_lord,
        bearers.tri_rasi_lord,
        bearers.dina_ratri_lord,
    ];
    let strongest = |pool: &mut dyn Iterator<Item = Graha>| {
        pool.fold(None::<Graha>, |best, g| match best {
            Some(b) if strength(b) >= strength(g) => Some(b),
            _ => Some(g),
        })
    };
    strongest(
        &mut candidates
            .iter()
            .copied()
            .filter(|&g| tajaka_aspects_lagna(house_of(g))),
    )
    .or_else(|| strongest(&mut candidates.iter().copied()))
    .expect("five candidates")
}

/// One Patyayini period: the body (0 = lagna, 1–7 = Sun..Saturn), its share
/// of the cycle (0–1), and its sub-periods in the same form.
#[derive(Debug, Clone, PartialEq)]
pub struct PatyayiniPeriod {
    pub body: usize,
    pub share: f64,
    pub antars: Vec<(usize, f64)>,
}

/// Patyayini dasa for an annual chart, as JHora computes it: the lagna and the
/// seven planets ordered by degrees within their signs (ascending; ties keep
/// lagna, Sun..Saturn order); each body's period is its degree less the
/// previous body's, the first's its own degree, as a share of the largest.
/// Antardasas run through the same order starting from the mahadasa lord,
/// each the mahadasa's length times the antardasa lord's share.
/// `degrees[0]` is the lagna, `degrees[1..8]` Sun..Saturn.
pub fn patyayini(degrees: [f64; 8]) -> Vec<PatyayiniPeriod> {
    let mut order: Vec<usize> = (0..8).collect();
    order.sort_by(|&a, &b| degrees[a].total_cmp(&degrees[b]));
    let total = degrees[*order.last().unwrap()];
    let shares: Vec<f64> = order
        .iter()
        .enumerate()
        .map(|(i, &b)| {
            let prev = if i == 0 { 0.0 } else { degrees[order[i - 1]] };
            if total > 0.0 {
                (degrees[b] - prev) / total
            } else {
                1.0 / 8.0
            }
        })
        .collect();
    (0..8)
        .map(|i| PatyayiniPeriod {
            body: order[i],
            share: shares[i],
            antars: (0..8)
                .map(|j| (order[(i + j) % 8], shares[i] * shares[(i + j) % 8]))
                .collect(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn muntha_advances_a_sign_a_year_and_wraps() {
        assert_eq!(muntha(Rashi::Mesha, 0), Rashi::Mesha);
        assert_eq!(muntha(Rashi::Mesha, 1), Rashi::Vrishabha);
        assert_eq!(muntha(Rashi::Simha, 24), Rashi::Simha);
        assert_eq!(muntha(Rashi::Meena, 25), Rashi::Mesha);
        assert_eq!(muntha(Rashi::Vrishabha, -2), Rashi::Meena);
    }

    #[test]
    fn tri_rasi_lords_match_the_tajaka_table() {
        assert_eq!(tri_rasi_lord(Rashi::Mesha, true), Graha::Sun);
        assert_eq!(tri_rasi_lord(Rashi::Mesha, false), Graha::Jupiter);
        assert_eq!(tri_rasi_lord(Rashi::Simha, false), Graha::Sun);
        assert_eq!(tri_rasi_lord(Rashi::Vrishchika, false), Graha::Venus);
        assert_eq!(tri_rasi_lord(Rashi::Meena, true), Graha::Moon);
    }

    #[test]
    fn day_chart_is_sun_above_the_horizon() {
        // Sun 90° behind the lagna sits on the MC side: day.
        assert!(is_day_chart(10.0, 100.0));
        // Sun 90° ahead of the lagna sits on the IC side: night.
        assert!(!is_day_chart(190.0, 100.0));
    }

    #[test]
    fn office_bearers_by_day_and_night() {
        // Lagna 5° Aries; Sun 280° (Capricorn, above the horizon): day.
        let b = office_bearers(Rashi::Karka, Rashi::Kanya, 5.0, 280.0, 50.0);
        assert!(b.day);
        assert_eq!(b.muntha_lord, Graha::Mercury);
        assert_eq!(b.janma_lagna_lord, Graha::Moon);
        assert_eq!(b.varsha_lagna_lord, Graha::Mars);
        assert_eq!(b.tri_rasi_lord, Graha::Sun);
        assert_eq!(b.dina_ratri_lord, Graha::Saturn);
        // Sun 100° (Cancer, below): night — the Moon (Taurus) rules.
        let n = office_bearers(Rashi::Karka, Rashi::Kanya, 5.0, 100.0, 50.0);
        assert!(!n.day);
        assert_eq!(n.tri_rasi_lord, Graha::Jupiter);
        assert_eq!(n.dina_ratri_lord, Graha::Venus);
    }

    #[test]
    fn tajaka_camps() {
        use Graha::*;
        assert_eq!(tajaka_relation(Sun, Sun), TajakaRelation::Own);
        assert_eq!(tajaka_relation(Sun, Jupiter), TajakaRelation::Friend);
        assert_eq!(tajaka_relation(Venus, Saturn), TajakaRelation::Friend);
        assert_eq!(tajaka_relation(Mars, Mercury), TajakaRelation::Enemy);
        assert_eq!(tajaka_relation(Saturn, Moon), TajakaRelation::Enemy);
    }

    #[test]
    fn hadda_terms() {
        use Graha::*;
        assert_eq!(hadda_lord(0.0), Jupiter); // Aries 0°
        assert_eq!(hadda_lord(5.99), Jupiter);
        assert_eq!(hadda_lord(6.0), Venus); // boundary goes to the next term
        assert_eq!(hadda_lord(29.9), Saturn);
        assert_eq!(hadda_lord(30.0 + 8.5), Mercury); // Taurus 8.5°
        assert_eq!(hadda_lord(330.0 + 13.0), Jupiter); // Pisces 12–16°
    }

    #[test]
    fn uchcha_peaks_at_exaltation() {
        assert!((uchcha_virupas(Graha::Sun, 10.0) - 60.0).abs() < 1e-9);
        assert!(uchcha_virupas(Graha::Sun, 190.0).abs() < 1e-9);
        assert!((uchcha_virupas(Graha::Saturn, 200.0) - 60.0).abs() < 1e-9);
    }

    #[test]
    fn pancha_vargeeya_extremes_and_classes() {
        use Graha::*;
        // Sun exalted at 10° Aries: kshetra (Mars, friend) 15, uchcha 60/3 = 20,
        // hadda (Venus, enemy) 3.75, drekkana Leo (own) 10, navamsa Leo (own) 5.
        let b = pancha_vargeeya_bala(Sun, 10.0, Rashi::Simha, Rashi::Simha);
        assert!((b - (15.0 + 20.0 + 3.75 + 10.0 + 5.0) / 4.0).abs() < 1e-9);
        assert_eq!(pancha_vargeeya_class(4.9), 0);
        assert_eq!(pancha_vargeeya_class(5.0), 1);
        assert_eq!(pancha_vargeeya_class(13.4), 2);
        assert_eq!(pancha_vargeeya_class(20.0), 4);
    }

    #[test]
    fn harsha_conditions() {
        use Graha::*;
        // Sun in Leo (own) in the 9th by day: joy + own + day; 9th is a
        // feminine house, so not the gender condition — 15.
        assert_eq!(harsha_bala(Sun, 9, Rashi::Simha, true), 15);
        // Venus in Pisces (exalted) in the 5th at night: joy + exalted +
        // night; the 5th is masculine — 15.
        assert_eq!(harsha_bala(Venus, 5, Rashi::Meena, false), 15);
        // Moon in Libra in the 2nd by day: feminine house only — 5.
        assert_eq!(harsha_bala(Moon, 2, Rashi::Tula, true), 5);
    }

    #[test]
    fn year_lord_prefers_aspecting_strength() {
        use Graha::*;
        let b = office_bearers(Rashi::Karka, Rashi::Kanya, 5.0, 280.0, 50.0);
        // Candidates: Mercury, Moon, Mars, Sun, Saturn. Make Saturn strongest
        // but in the 8th (no aspect): Mars, next strongest, wins.
        let strength = |g: Graha| match g {
            Saturn => 18.0,
            Mars => 12.0,
            Sun => 11.0,
            _ => 5.0,
        };
        let house = |g: Graha| match g {
            Saturn => 8,
            _ => 1,
        };
        assert_eq!(year_lord(&b, strength, house), Mars);
        // Nobody aspects: the strongest overall.
        assert_eq!(year_lord(&b, strength, |_| 6), Saturn);
    }

    #[test]
    fn patyayini_orders_by_degree() {
        // Lagna 10°, Sun 25°, Moon 5°, Mars 25° (tie: Sun first), others spread.
        let p = patyayini([10.0, 25.0, 5.0, 25.0, 1.0, 29.0, 15.0, 20.0]);
        let order: Vec<usize> = p.iter().map(|x| x.body).collect();
        assert_eq!(order, vec![4, 2, 0, 6, 7, 1, 3, 5]);
        // Shares: 1, 4, 5, 5, 5, 5, 0, 4 out of 29.
        let want = [1.0, 4.0, 5.0, 5.0, 5.0, 5.0, 0.0, 4.0];
        for (x, w) in p.iter().zip(want) {
            assert!((x.share - w / 29.0).abs() < 1e-12);
        }
        assert!((p.iter().map(|x| x.share).sum::<f64>() - 1.0).abs() < 1e-12);
        // Antardasas start from the mahadasa lord and fill it.
        assert_eq!(p[2].antars[0].0, 0);
        assert_eq!(p[2].antars[1].0, 6);
        let sum: f64 = p[2].antars.iter().map(|a| a.1).sum();
        assert!((sum - p[2].share).abs() < 1e-12);
    }
}
