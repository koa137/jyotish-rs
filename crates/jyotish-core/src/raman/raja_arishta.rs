//! Raman's Raja yogas (245–263), Arishta yogas (264–297), Raja yoga bhangas
//! (298–299) and Gohanta (300).

use super::{PUREESHAKA, R};
use crate::yogas::{rel, DEBIL, EXALT, LORDS, NATURAL};

const RULER: &str = "Becomes a ruler or an equal to him";

pub(super) fn raja(r: &mut R) {
    let [l1, l9, l10, l11] = [1, 9, 10, 11].map(|n| r.lord(n));
    let strong_kendra: Vec<usize> = (1..=7).filter(|&b| r.own_or_exalt(b) && r.in_kendra(b)).collect();
    if strong_kendra.len() >= 3 {
        r.add(
            "245",
            "Raja",
            "Raja",
            "Three or more planets in exaltation or own sign in kendras",
            "Becomes a famous ruler",
            &strong_kendra,
        );
    }
    let bright: Vec<usize> = (1..=7)
        .filter(|&b| r.debilitated(b) && (!r.cx.c.combust[b] || r.cx.c.retro[b]) && r.in_kendra_or_trikona(b))
        .collect();
    if !bright.is_empty() {
        r.add(
            "246",
            "Raja",
            "Raja",
            "A debilitated planet with bright rays (not combust) or retrograde, well placed in a kendra or trikona",
            "A position equal to a ruler's, with all the insignia of royalty",
            &bright,
        );
    }
    let dig: Vec<usize> = (1..=7).filter(|&b| r.digbala(b)).collect();
    if (2..=4).contains(&dig.len()) {
        r.add(
            "247",
            "Raja",
            "Raja",
            "Two, three or four planets with directional strength (digbala)",
            "Even if born in an ordinary family, becomes a ruler",
            &dig,
        );
    }
    let exalted_clean: Vec<usize> =
        (1..=7).filter(|&b| r.exalted(b) && !r.cruel_navamsa(b) && !r.cruel_d60(b)).collect();
    if r.cx.lagna() == 10 && r.house(6) == 1 && exalted_clean.len() >= 4 {
        r.add(
            "248",
            "Raja",
            "Raja",
            "An Aquarius lagna with Venus in it, and four planets exalted outside evil navamsas and shashtiamsas",
            RULER,
            &[vec![6], exalted_clean].concat(),
        );
    }
    if r.house(2) == 1 && r.house(5) == 4 && r.house(6) == 10 && r.own_or_exalt(7) {
        r.add(
            "249",
            "Raja",
            "Raja",
            "The Moon in the lagna, Jupiter in the 4th, Venus in the 10th, and Saturn exalted or in own sign",
            RULER,
            &[2, 5, 6, 7],
        );
    }
    // Neechabhanga: the lord of a debilitated planet's sign, or the planet
    // exalted there, in a kendra from the Moon or the lagna.
    let mut bhanga = Vec::new();
    for b in (1..=7).filter(|&b| r.debilitated(b)) {
        let sign = r.s(b);
        let exalted_there = (1..=7).find(|&p| EXALT[p] == sign);
        for c in [Some(LORDS[sign]), exalted_there].into_iter().flatten() {
            if r.in_kendra(c) || matches!(r.from(2, c), 1 | 4 | 7 | 10) {
                bhanga.extend([b, c]);
            }
        }
    }
    if !bhanga.is_empty() {
        r.add(
            "250",
            "Raja",
            "Neechabhanga Raja",
            "The lord of a debilitated planet's sign, or the planet exalted there, in a kendra from the Moon or the lagna",
            RULER,
            &bhanga,
        );
    }
    const GREAT: &str = "Becomes a ruler or an equal to him in wealth, power and influence";
    if r.in_kendra(2) && r.house(2) != 1 && r.aspects(5, 2) && r.strong(2) {
        r.add(
            "251",
            "Raja",
            "Raja",
            "The Moon strong in a kendra other than the lagna, aspected by Jupiter",
            GREAT,
            &[2, 5],
        );
    }
    let raised: Vec<usize> = (1..=7).filter(|&b| r.debilitated(b) && r.cx.c.d9[b] == EXALT[b]).collect();
    if !raised.is_empty() {
        r.add("252", "Raja", "Raja", "Planets debilitated in the rasi but exalted in the navamsa", GREAT, &raised);
    }
    if r.house(5) == 1 && r.aspects(l9, 5) && r.in_kendra(4) && r.aspects(l11, 4) {
        r.add(
            "253",
            "Raja",
            "Raja",
            "Jupiter in the lagna aspected by the 9th lord, and Mercury in a kendra aspected by the 11th lord",
            GREAT,
            &[5, l9, 4, l11],
        );
    }
    if matches!(r.s(7), 6 | 10) && r.in_kendra_or_trikona(7) && r.aspects(l10, 7) {
        r.add(
            "254",
            "Raja",
            "Raja",
            "Saturn in exaltation or moolatrikona in a kendra or trikona, aspected by the 10th lord",
            RULER,
            &[7, l10],
        );
    }
    if matches!(r.house(2), 2 | 3) && r.with(2, 3) && r.house(8) == 5 {
        r.add(
            "255",
            "Raja",
            "Raja",
            "The Moon with Mars in the 2nd or 3rd, and Rahu in the 5th",
            RULER,
            &[2, 3, 8],
        );
    }
    let n10 = r.cx.c.d9[l10];
    let good_navamsa = n10 == EXALT[l10] || NATURAL[l10 - 1][LORDS[n10] - 1] == 2;
    if r.house(l10) == 9 && good_navamsa && r.vaiseshikamsa(l10, 3) {
        r.add(
            "256",
            "Raja",
            "Raja",
            "The 10th lord in the 9th, in an exalted or friendly navamsa, having attained Uttamamsa",
            RULER,
            &[l10],
        );
    }
    let fixed_lagna = r.cx.lagna() % 3 == 1;
    if r.house(5) == 5 && matches!(r.from(2, 5), 1 | 4 | 7 | 10) && fixed_lagna && r.house(l1) == 10 {
        r.add(
            "257",
            "Raja",
            "Raja",
            "Jupiter in the 5th and in a kendra from the Moon, with a fixed lagna whose lord is in the 10th",
            RULER,
            &[5, l1],
        );
    }
    let nm = r.navamsa_lord(2);
    if r.in_kendra_or_trikona(nm) || matches!(r.from(4, nm), 1 | 4 | 5 | 7 | 9 | 10) {
        r.add(
            "258",
            "Raja",
            "Raja",
            "The lord of the Moon's navamsa in a kendra or trikona from the lagna or from Mercury",
            RULER,
            &[2, nm],
        );
    }
    if r.cx.lagna() == 1 && r.house(2) == 1 && r.house(7) == 10 && r.house(1) == 4 && r.house(5) == 7 {
        r.add(
            "259",
            "Raja",
            "Raja",
            "A Taurus lagna with the Moon in it, Saturn in the 10th, the Sun in the 4th and Jupiter in the 7th",
            "Becomes a commander or an equal to a ruler",
            &[2, 7, 1, 5],
        );
    }
    let lifted: Vec<usize> = (1..=7)
        .filter(|&b| r.debilitated(b))
        .map(|b| r.navamsa_lord(b))
        .filter(|&n| r.in_kendra_or_trikona(n))
        .collect();
    if !lifted.is_empty() && R::movable(r.cx.lagna()) && R::movable(r.s(l1)) {
        r.add(
            "260",
            "Raja",
            "Raja",
            "The navamsa lord of a debilitated planet in a kendra or trikona from a movable lagna, whose lord is in a movable sign",
            RULER,
            &[lifted, vec![l1]].concat(),
        );
    }
    let debilitated_mate = (1..=7).any(|b| b != l1 && r.debilitated(b) && r.with(l1, b));
    if debilitated_mate && r.house(8) == 10 && r.house(7) == 10 && r.aspects(l9, 7) {
        r.add(
            "261",
            "Raja",
            "Raja",
            "The lagna lord with a debilitated planet, and Rahu and Saturn in the 10th aspected by the 9th lord",
            RULER,
            &[l1, 8, 7, l9],
        );
    }
    let from_moon: Vec<usize> =
        [11, 9, 2].map(|n| r.lord(n)).into_iter().filter(|&l| matches!(r.from(2, l), 1 | 4 | 7 | 10)).collect();
    if !from_moon.is_empty() && [2, 5, 11].iter().any(|&n| r.lord(n) == 5) {
        r.add(
            "262",
            "Raja",
            "Raja",
            "One of the 11th, 9th and 2nd lords in a kendra from the Moon, with Jupiter lord of the 2nd, 5th or 11th",
            "Becomes a great man or a respected ruler",
            &[from_moon, vec![5]].concat(),
        );
    }
    let friendly =
        |r: &R, b: usize| (1..=7).any(|p| p != b && NATURAL[b - 1][p - 1] == 2 && r.joined_or_aspected(b, p));
    let ninth: Vec<usize> =
        [5, 4, 6, 2].into_iter().filter(|&b| r.house(b) == 9 && !r.cx.c.combust[b] && friendly(r, b)).collect();
    if !ninth.is_empty() {
        r.add(
            "263",
            "Raja",
            "Raja",
            "Jupiter, Mercury, Venus or the Moon in the 9th, free from combustion, joined or aspected by friends",
            "Becomes a great man or a respected ruler",
            &ninth,
        );
    }
}

pub(super) fn arishta(r: &mut R) {
    let [l1, l3, l6, l7, l8] = [1, 3, 6, 7, 8].map(|n| r.lord(n));
    let house_of = |r: &R, sign: usize| rel(r.cx.lagna(), sign) + 1;
    let mandi = r.cx.mandi;
    let malefic_aspect = |r: &R, b: usize| r.malefics().into_iter().any(|m| r.aspects(m, b));
    if (house_of(r, mandi) == 3 && r.house(8) == 3) || (r.house(3) == 3 && r.cx.c.d60[3] == PUREESHAKA) {
        r.add(
            "264",
            "Arishta",
            "Galakarna",
            "Maandi and Rahu in the 3rd, or Mars there in the Pureeshaka (Preta Puriha) shashtiamsa",
            "Ear troubles",
            &[8, 3],
        );
    }
    if matches!(l6, 1 | 3 | 7) && matches!(r.house(l6), 1 | 8 | 10) {
        r.add(
            "265",
            "Arishta",
            "Vrana",
            "A malefic 6th lord in the lagna, 8th or 10th",
            "Suffers from the dreadful disease of cancer",
            &[l6],
        );
    }
    if r.house(4) == 1 && r.with(4, l6) && r.with(4, l8) {
        r.add(
            "266",
            "Arishta",
            "Sisnavyadhi",
            "Mercury in the lagna with the 6th and 8th lords",
            "Incurable sexual diseases",
            &[4, l6, l8],
        );
    }
    if r.house(l7) == 6 && r.with(l7, 6) {
        r.add(
            "267",
            "Arishta",
            "Kalatrashanda",
            "The 7th lord in the 6th with Venus",
            "The wife will be frigid",
            &[l7, 6],
        );
    }
    const KUSHTA: &str = "Suffers from leprosy";
    if matches!(r.house(l1), 4 | 12) && r.with(l1, 3) && r.with(l1, 4) {
        r.add(
            "268",
            "Arishta",
            "Kushtaroga",
            "The lagna lord in the 4th or 12th with Mars and Mercury",
            KUSHTA,
            &[l1, 3, 4],
        );
    }
    if r.house(5) == 6 && r.with(5, 7) && r.with(5, 2) {
        r.add("269", "Arishta", "Kushtaroga", "Jupiter in the 6th with Saturn and the Moon", KUSHTA, &[5, 7, 2]);
    }
    if r.house(8) == 6 && matches!(house_of(r, mandi), 1 | 4 | 7 | 10) && r.house(l1) == 8 {
        r.add(
            "270",
            "Arishta",
            "Kshayaroga",
            "Rahu in the 6th, Maandi in a kendra and the lagna lord in the 8th",
            "Suffers from tuberculosis",
            &[8, l1],
        );
    }
    let jailers: Vec<usize> = [7, 8, 9].into_iter().filter(|&m| m != l1 && r.with(l1, m)).collect();
    if l1 != l6 && r.with(l1, l6) && r.in_kendra_or_trikona(l1) && !jailers.is_empty() {
        r.add(
            "271",
            "Arishta",
            "Bandhana",
            "The lagna and 6th lords in a kendra or trikona with Saturn, Rahu or Ketu",
            "Will be incarcerated",
            &[vec![l1, l6], jailers].concat(),
        );
    }
    if r.house(7) == 9 && r.house(5) == 3 {
        r.add(
            "272",
            "Arishta",
            "Karascheda",
            "Saturn in the 9th and Jupiter in the 3rd",
            "The hands are cut off",
            &[7, 5],
        );
    }
    let beheader: Vec<usize> = [1, 7].into_iter().filter(|&b| r.with(b, 8) && r.cruel_d60(b)).collect();
    if r.with(l6, 6) && !beheader.is_empty() {
        r.add(
            "273",
            "Arishta",
            "Sirachcheda",
            "The 6th lord with Venus, and the Sun or Saturn with Rahu in a cruel shashtiamsa",
            "Death by the head being cut off",
            &[vec![l6, 6, 8], beheader].concat(),
        );
    }
    let moon_mates = [7, 8].into_iter().any(|m| r.with(2, m)) || r.cx.at[2] == mandi;
    if r.aspects(l1, 2) && r.in_dusthana(2) && moon_mates {
        r.add(
            "274",
            "Arishta",
            "Durmarana",
            "The Moon, aspected by the lagna lord, in the 6th, 8th or 12th with Saturn, Maandi or Rahu",
            "Meets with an unnatural death",
            &[2, l1],
        );
    }
    let mars_companions = [8, 7].into_iter().any(|m| r.with(3, m)) || r.cx.at[3] == mandi;
    if (l6 == 3 || l8 == 3) && l3 != 3 && r.with(3, l3) && mars_companions && r.cruel_d60(3) {
        r.add(
            "275",
            "Arishta",
            "Yuddhe Marana",
            "Mars, lord of the 6th or 8th, with the 3rd lord and Rahu, Saturn or Maandi, in a cruel shashtiamsa",
            "Killed in battle",
            &[3, l3],
        );
    }
    const MANY: &str = "Dies with many others";
    let eighth_evil: Vec<usize> = r
        .malefics()
        .into_iter()
        .filter(|&b| {
            r.house(b) == 8 && (matches!(r.s(b), 0 | 7) || matches!(r.cx.c.d9[b], 0 | 7)) && r.cruel_d60(b)
        })
        .collect();
    if eighth_evil.len() >= 2 {
        r.add(
            "276",
            "Arishta",
            "Sanghataka Marana",
            "Several malefics in the 8th, in a Martian sign or navamsa and in cruel shashtiamsas",
            MANY,
            &eighth_evil,
        );
    }
    if [1, 8, 7].iter().all(|&b| r.aspects(l8, b) && r.cruel_d60(b)) {
        r.add(
            "277",
            "Arishta",
            "Sanghataka Marana",
            "The Sun, Rahu and Saturn aspected by the 8th lord, in cruel shashtiamsas",
            MANY,
            &[1, 8, 7, l8],
        );
    }
    let twelfth_malefic = (1..=9).any(|b| b != 7 && b != 2 && r.house(b) == 12 && r.malefic(b));
    if r.house(2) == 6 && r.house(7) == 8 && twelfth_malefic && r.cruel_navamsa(l1) {
        r.add(
            "278",
            "Arishta",
            "Peenasaroga",
            "The Moon in the 6th, Saturn in the 8th, a malefic in the 12th, and the lagna lord in a malefic navamsa",
            "Inflammation of the nasal membrane",
            &[2, 7, l1],
        );
    }
    let sun_with_malefic = r.malefics().into_iter().any(|m| m != 1 && r.with(1, m));
    if r.house(1) == 6 && sun_with_malefic && malefic_aspect(r, 1) {
        r.add(
            "279",
            "Arishta",
            "Pittaroga",
            "The 6th occupied by the Sun with a malefic, aspected by another malefic",
            "Bilious complaints",
            &[1],
        );
    }
    if r.with(6, 1) && matches!(r.house(6), 5 | 7 | 9) {
        r.add(
            "280",
            "Arishta",
            "Vikalangapatni",
            "Venus and the Sun in the 7th, 9th or 5th",
            "The wife will have deformed limbs",
            &[6, 1],
        );
    }
    let malefic_in = |r: &R, n: usize| (1..=9).any(|b| b != 2 && r.house(b) == n && r.malefic(b));
    if !r.waxing() && r.house(2) == 5 && malefic_in(r, 12) && malefic_in(r, 7) && malefic_in(r, 1) {
        r.add(
            "281",
            "Arishta",
            "Putrakalatraheena",
            "The waning Moon in the 5th, with malefics in the 12th, 7th and lagna",
            "Deprived of family and children",
            &[2],
        );
    }
    if r.house(2) == 7 && [6, 7, 3].iter().all(|&b| r.with(2, b)) {
        r.add(
            "282",
            "Arishta",
            "Bharyasahavyabhichara",
            "Venus, Saturn and Mars with the Moon in the 7th",
            "Husband and wife both guilty of adultery",
            &[2, 6, 7, 3],
        );
    }
    if r.house(2) == 10 && r.house(6) == 7 && malefic_in(r, 4) {
        r.add(
            "283",
            "Arishta",
            "Vamsacheda",
            "The Moon in the 10th, Venus in the 7th and malefics in the 4th",
            "The extinguisher of his family",
            &[2, 6],
        );
    }
    let moon_malefics = r.malefics().into_iter().any(|m| m != 2 && r.with(2, m));
    if moon_malefics && matches!(r.cx.c.d9[2], 3 | 7) {
        r.add(
            "284",
            "Arishta",
            "Guhyaroga",
            "The Moon with malefics in a Cancer or Scorpio navamsa",
            "Diseases in the private parts",
            &[2],
        );
    }
    if r.from(1, 2) == 10 && r.from(1, 3) == 7 && r.from(1, 7) == 2 {
        r.add(
            "285",
            "Arishta",
            "Angaheena",
            "The Moon in the 10th, Mars in the 7th and Saturn in the 2nd from the Sun",
            "Loss of limbs",
            &[2, 3, 7, 1],
        );
    }
    let pair = |r: &R, a: usize, b: usize, x: usize, y: usize| {
        (r.house(a) == x && r.house(b) == y) || (r.house(a) == y && r.house(b) == x)
    };
    if pair(r, 3, 7, 2, 12) && r.house(2) == 1 && r.house(1) == 7 {
        r.add(
            "286",
            "Arishta",
            "Swetakushta",
            "Mars and Saturn in the 2nd and 12th, the Moon in the lagna and the Sun in the 7th",
            "Suffers from white leprosy",
            &[3, 7, 2, 1],
        );
    }
    let trine_malefics = r.malefics().into_iter().any(|m| matches!(r.house(m), 5 | 9));
    if r.house(8) == 1 && r.house(2) == 1 && trine_malefics {
        r.add(
            "287",
            "Arishta",
            "Pisacha Grastha",
            "Rahu with the Moon in the lagna, and malefics in trines",
            "Suffers from the attacks of spirits",
            &[8, 2],
        );
    }
    const ANDHA: &str = "Born stone-blind";
    if r.house(1) == 1 && r.house(8) == 1 && trine_malefics {
        r.add(
            "288",
            "Arishta",
            "Andha",
            "The Sun rising with Rahu in the lagna, and malefics in trines",
            ANDHA,
            &[1, 8],
        );
    }
    if r.house(3) == 2 && r.house(2) == 6 && r.house(7) == 12 && r.house(1) == 8 {
        r.add(
            "289",
            "Arishta",
            "Andha",
            "Mars, the Moon, Saturn and the Sun in the 2nd, 6th, 12th and 8th",
            ANDHA,
            &[3, 2, 7, 1],
        );
    }
    if r.house(5) == 1 && r.house(7) == 7 {
        r.add(
            "290",
            "Arishta",
            "Vatharoga",
            "Jupiter in the lagna and Saturn in the 7th",
            "Windy complaints",
            &[5, 7],
        );
    }
    const MAD: &str = "Becomes insane";
    if r.house(5) == 1 && r.house(3) == 7 {
        r.add("291", "Arishta", "Matibhramana", "Jupiter in the lagna and Mars in the 7th", MAD, &[5, 3]);
    }
    if r.house(7) == 1 && matches!(r.house(3), 5 | 7 | 9) {
        r.add(
            "292",
            "Arishta",
            "Matibhramana",
            "Saturn in the lagna, and Mars in the 9th, 5th or 7th",
            MAD,
            &[7, 3],
        );
    }
    if r.house(7) == 12 && r.with(7, 2) && !r.waxing() {
        r.add("293", "Arishta", "Matibhramana", "Saturn in the 12th with the waning Moon", MAD, &[7, 2]);
    }
    let touched = (1..=9).any(|p| p != 2 && p != 4 && (r.joined_or_aspected(2, p) || r.joined_or_aspected(4, p)));
    if r.with(2, 4) && r.in_kendra(2) && touched {
        r.add(
            "294",
            "Arishta",
            "Matibhramana",
            "The Moon and Mercury together in a kendra, joined or aspected by another planet",
            MAD,
            &[2, 4],
        );
    }
    let lagna = r.cx.lagna();
    let lagna_aspected_by_malefic = r.malefics().into_iter().any(|m| r.aspects_sign(m, lagna));
    if matches!(lagna, 0 | 4 | 7 | 9 | 10 | 8 | 1) && lagna_aspected_by_malefic {
        r.add(
            "295",
            "Arishta",
            "Khalwata",
            "A malefic sign (Aries, Leo, Scorpio, Capricorn, Aquarius), Sagittarius or Taurus rising, aspected by malefics",
            "Bald-headed",
            &[],
        );
    }
    if r.with(2, 7) {
        r.add("296", "Arishta", "Nishturabhashi", "The Moon with Saturn", "Harsh in speech", &[2, 7]);
    }
    let (al, a12) = (LORDS[r.cx.c.arudha_lagna], LORDS[r.cx.c.a12]);
    if al != a12 && r.with(al, a12) {
        r.add(
            "297",
            "Arishta",
            "Rajabhrashta",
            "The lords of the arudha lagna and the 12th house's arudha together",
            "Suffers a fall from high position",
            &[al, a12],
        );
    }
    const BHANGA: &str = "Though born in a royal family, bereft of fortune and social position";
    if lagna == 4 && r.exalted(7) && (r.cx.c.d9[7] == DEBIL[7] || r.benefic_aspect(7)) {
        r.add(
            "298",
            "Raja",
            "Raja Yoga Bhanga",
            "A Leo lagna, with Saturn exalted in a debilitated navamsa or aspected by benefics",
            BHANGA,
            &[7],
        );
    }
    let sun = r.cx.c.lons[1];
    if (189.0..190.0).contains(&sun.rem_euclid(360.0)) {
        r.add(
            "299",
            "Raja",
            "Raja Yoga Bhanga",
            "The Sun in the 10th degree of Libra (deep debilitation)",
            BHANGA,
            &[1],
        );
    }
    let butcher: Vec<usize> =
        r.malefics().into_iter().filter(|&m| r.in_kendra(m) && !r.benefic_aspect(m)).collect();
    if !butcher.is_empty() && r.house(5) == 8 {
        r.add(
            "300",
            "Arishta",
            "Gohanta",
            "A malefic in a kendra without benefic aspect, and Jupiter in the 8th",
            "Becomes a butcher",
            &[butcher, vec![5]].concat(),
        );
    }
}
