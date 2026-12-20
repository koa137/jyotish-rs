//! Raman's combinations 160–244: speech and the 2nd house, brothers and
//! courage, home and mother, children and intelligence, wife, and fortune.
//! (159 Bhaskara and 161 Saraswathi match JHora's and are not repeated.)

use super::{MRIDU, R};
use crate::yogas::{owns, DEBIL, LORDS, NATURAL};

pub(super) fn bhavas(r: &mut R) {
    speech(r);
    second_house(r);
    brothers(r);
    home_and_mother(r);
    children(r);
    wife_and_fortune(r);
}

fn speech(r: &mut R) {
    if matches!(r.from(6, 5), 5 | 9) && r.from(5, 2) == 5 && matches!(r.from(2, 1), 1 | 4 | 7 | 10) {
        r.add(
            "160",
            "Speech",
            "Marud",
            "Jupiter in the 5th or 9th from Venus, the Moon in the 5th from Jupiter, and the Sun in a kendra from the Moon",
            "A good conversationalist, large-hearted, rich, learned, a successful businessman, a ruler or an equal to him; a protruding belly",
            &[5, 6, 2, 1],
        );
    }
    if r.house(5) == 1 && r.in_kendra(2) && r.from(2, 8) == 2 && r.from(8, 1) == 3 && r.from(8, 3) == 3 {
        r.add(
            "162",
            "Speech",
            "Budha",
            "Jupiter in the lagna, the Moon in a kendra, Rahu in the 2nd from the Moon, and the Sun and Mars in the 3rd from Rahu",
            "Kingly comforts, powerful, famous, aristocratic, learned in the sciences, intelligent and without enemies",
            &[5, 2, 8, 1, 3],
        );
    }
}

fn second_house(r: &mut R) {
    let (l1, l2, l6, l10) = (r.lord(1), r.lord(2), r.lord(6), r.lord(10));
    if r.house(l2) == 8 && r.with(l2, 5) {
        r.add("163", "Speech", "Mooka", "The 2nd lord in the 8th with Jupiter", "Becomes dumb", &[l2, 5]);
    }
    let neechamsa = |r: &R, b: usize| r.cx.c.d9[b] == DEBIL[b];
    if (r.house(l10) == 1 && r.house(l6) == 1 && r.house(l2) == 1) || (neechamsa(r, l10) && neechamsa(r, l6)) {
        r.add(
            "164",
            "Speech",
            "Netranasa",
            "The 10th and 6th lords in the lagna with the 2nd lord, or both in their debilitation navamsas",
            "Loses eyesight owing to the displeasure of the rulers",
            &[l10, l6, l2],
        );
    }
    if (r.house(4) == 2 && r.house(2) == 2) || (r.house(l1) == 2 && r.house(l2) == 2 && r.house(1) == 2) {
        r.add(
            "165",
            "Speech",
            "Andha",
            "Mercury and the Moon in the 2nd, or the lagna and 2nd lords in the 2nd with the Sun",
            "Defective sight at night, or born blind",
            &[4, 2, l1, l2],
        );
    }
    const SUMUKHA: &str = "An attractive and smiling face";
    let second_benefics: Vec<usize> = r.benefics().into_iter().filter(|&b| r.house(b) == 2).collect();
    if (r.in_kendra(l2) && r.benefic_aspect(l2)) || !second_benefics.is_empty() {
        r.add(
            "166",
            "Speech",
            "Sumukha",
            "The 2nd lord in a kendra aspected by benefics, or benefics in the 2nd",
            SUMUKHA,
            &[vec![l2], second_benefics].concat(),
        );
    }
    let kendra_lord = r.dispositor(l2);
    if r.in_kendra(l2) && (r.own_or_exalt(l2) || r.cx.friendly_sign(l2)) && r.vaiseshikamsa(kendra_lord, 4) {
        r.add(
            "167",
            "Speech",
            "Sumukha",
            "The 2nd lord in a kendra in own, exaltation or friendly sign, its lord in Gopuramsa",
            SUMUKHA,
            &[l2, kendra_lord],
        );
    }
    const DURMUKHA: &str = "An ugly or repulsive face; angry and irritable";
    let second_malefics: Vec<usize> = r.malefics().into_iter().filter(|&b| r.house(b) == 2).collect();
    let malefic_mate = |r: &R, b: usize| r.malefics().into_iter().any(|m| r.with(b, m));
    if !second_malefics.is_empty() && (malefic_mate(r, l2) || r.debilitated(l2)) {
        r.add(
            "168",
            "Speech",
            "Durmukha",
            "Malefics in the 2nd, and its lord with a malefic or debilitated",
            DURMUKHA,
            &[second_malefics, vec![l2]].concat(),
        );
    }
    let bad_navamsa = |r: &R, b: usize| {
        let n = r.cx.c.d9[b];
        n == DEBIL[b] || NATURAL[b - 1][LORDS[n] - 1] == 4
    };
    if r.malefic(l2) && (r.s(l2) == r.cx.c.gulika || (bad_navamsa(r, l2) && malefic_mate(r, l2))) {
        r.add(
            "169",
            "Speech",
            "Durmukha",
            "A malefic 2nd lord with Gulika, or in an enemy's or debilitation navamsa with malefics",
            DURMUKHA,
            &[l2],
        );
    }
    let touched = |r: &R, b: usize, p: usize| r.joined_or_aspected(b, p);
    if r.strong(l2) && r.vaiseshikamsa(l2, 2) && (r.aspects(5, l2) || r.aspects(6, l2)) {
        r.add(
            "170",
            "Speech",
            "Bhojana Soukhya",
            "A strong 2nd lord in Vaiseshikamsa, aspected by Jupiter or Venus",
            "Becomes rich and always has good and delicious food",
            &[l2],
        );
    }
    if r.vaiseshikamsa(l2, 2) && touched(r, l2, 5) && touched(r, l2, 4) {
        r.add(
            "171",
            "Speech",
            "Annadana",
            "The 2nd lord in Vaiseshikamsa, joined or aspected by Jupiter and Mercury",
            "A hospitable nature; feeds a large number of people",
            &[l2, 5, 4],
        );
    }
    let debilitated_aspect = (1..=7).any(|p| r.debilitated(p) && r.aspects(p, l2));
    if (r.debilitated(l2) || bad_navamsa(r, l2)) && debilitated_aspect {
        r.add(
            "172",
            "Speech",
            "Parannabhojana",
            "The 2nd lord debilitated or in an enemy's navamsa, aspected by a debilitated planet",
            "Lives on food doled out by others, a dependent",
            &[l2],
        );
    }
    if l2 == 7 || r.with(7, l2) || (r.debilitated(7) && r.aspects_sign(7, r.sign_of(2))) {
        r.add(
            "173",
            "Speech",
            "Sraddhannabhuktha",
            "Saturn owns the 2nd or joins its lord, or debilitated Saturn aspects the 2nd",
            "Gets food prepared at obsequies",
            &[7, l2],
        );
    }
    if r.house(8) == 2 && rel_house(r, r.cx.c.mandi) == 2 {
        r.add("174", "Speech", "Sarpaganda", "Rahu in the 2nd with Maandi", "Bitten by a snake", &[8]);
    }
    let no_benefic_on_2nd = r.in_house(2).iter().all(|&b| !r.benefic(b)) && !r.benefic_aspects_house(2);
    if r.malefic(l2) && r.cruel_navamsa(l2) && no_benefic_on_2nd {
        r.add(
            "175",
            "Speech",
            "Vakchalana",
            "A malefic 2nd lord in a cruel navamsa, with no benefic in or aspecting the 2nd",
            "Becomes a stammerer",
            &[l2],
        );
    }
    let malefic_aspect = |r: &R, b: usize| r.malefics().into_iter().any(|m| r.aspects(m, b));
    let second_afflicted = (1..=9).any(|b| r.house(b) == 2 && r.malefic(b)) && r.malefic_aspects_house(2);
    if second_afflicted && r.cruel_navamsa(l2) && malefic_aspect(r, l2) {
        r.add(
            "176",
            "Speech",
            "Vishaprayoga",
            "Malefics in and aspecting the 2nd, and the 2nd lord in a cruel navamsa aspected by a malefic",
            "Poisoned by others",
            &[l2],
        );
    }
}

/// House (1-based) of a sign from the lagna.
fn rel_house(r: &R, sign: usize) -> usize {
    crate::yogas::rel(r.cx.lagna(), sign) + 1
}

fn brothers(r: &mut R) {
    let (l3, l12) = (r.lord(3), r.lord(12));
    let third_touched = r.in_house(3).iter().any(|&b| r.benefic(b)) || r.benefic_aspects_house(3);
    let favoured: Vec<usize> = [l3, 3].into_iter().filter(|&b| r.benefic_touch(b) && r.strong(b)).collect();
    if !favoured.is_empty() || third_touched {
        r.add(
            "177",
            "Siblings",
            "Bhratruvriddhi",
            "The 3rd lord, Mars or the 3rd house joined or aspected by benefics and otherwise strong",
            "Happy on account of his brothers, who attain great prosperity",
            &[vec![l3], favoured].concat(),
        );
    }
    let malefic_aspect = |r: &R, b: usize| r.malefics().into_iter().any(|m| r.aspects(m, b));
    if r.house(3) == 8 && r.house(l3) == 8 && (malefic_aspect(r, 3) || malefic_aspect(r, l3)) {
        r.add(
            "178",
            "Siblings",
            "Sodaranasa",
            "Mars and the 3rd lord in the 8th, aspected by malefics",
            "Devoid of almost all brothers and sisters",
            &[3, l3],
        );
    }
    if r.house(4) == 3 && r.with(l3, 2) && r.with(3, 7) {
        r.add(
            "179",
            "Siblings",
            "Ekabhagini",
            "Mercury in the 3rd, the 3rd lord with the Moon, and Mars with Saturn",
            "Only one sister",
            &[4, l3, 2, 3, 7],
        );
    }
    if r.in_kendra(l3) && r.exalted(3) && r.with(3, 5) && matches!(r.from(l3, 3), 1 | 5 | 9) {
        r.add(
            "180",
            "Siblings",
            "Dwadasa Sahodara",
            "The 3rd lord in a kendra, and exalted Mars with Jupiter in a trikona from the 3rd lord",
            "The third of twelve brothers and sisters",
            &[l3, 3, 5],
        );
    }
    if r.with(l12, 3) && r.house(2) == 3 && r.with(2, 5) && !r.joined_or_aspected(2, 6) {
        r.add(
            "181",
            "Siblings",
            "Sapthasankhya Sahodara",
            "The 12th lord with Mars, and the Moon in the 3rd with Jupiter, free of Venus",
            "Seven brothers",
            &[l12, 3, 2, 5],
        );
    }
    if r.benefic_navamsa(l3) && r.benefic_touch(l3) && R::benefic_sign(r.s(3)) {
        r.add(
            "182",
            "Siblings",
            "Parakrama",
            "The 3rd lord in a benefic navamsa, joined or aspected by benefics, and Mars in a benefic sign",
            "Much courage",
            &[l3, 3],
        );
    }
    let a = r.navamsa_lord(l3);
    let b = r.navamsa_lord(a);
    if owns(b, r.s(b)) || owns(b, r.cx.c.d9[b]) {
        r.add(
            "183",
            "Siblings",
            "Yuddha Praveena",
            "The lord of the navamsa held by the 3rd lord's navamsa lord in its own sign or navamsa",
            "A capable strategist and an expert in warfare",
            &[l3, a, b],
        );
    }
    let malefic_mate = r.malefics().into_iter().any(|m| r.with(l3, m));
    if r.exalted(l3) && malefic_mate && (R::movable(r.s(l3)) || R::movable(r.cx.c.d9[l3])) {
        r.add(
            "184",
            "Siblings",
            "Yuddhatpoorvadridhachitta",
            "The exalted 3rd lord with malefics in a movable sign or navamsa",
            "Courageous before the war begins",
            &[l3],
        );
    }
    let fixed = |sign: usize| sign % 3 == 1;
    if fixed(r.s(l3)) && fixed(r.cx.c.d9[l3]) && r.cruel_d60(l3) && r.debilitated(r.dispositor(l3)) {
        r.add(
            "185",
            "Siblings",
            "Yuddhatpaschaddrudha",
            "The 3rd lord in a fixed sign, a fixed navamsa and a cruel shashtiamsa, with its dispositor debilitated",
            "Gains courage after the war begins",
            &[l3, r.dispositor(l3)],
        );
    }
    if R::benefic_sign(r.sign_of(3)) && r.benefic_aspects_house(3) && r.benefic_navamsa(l3) {
        r.add(
            "186",
            "Siblings",
            "Satkathadisravana",
            "The 3rd a benefic sign aspected by benefics, and the 3rd lord in a benefic navamsa",
            "Always interested in high literature and religious discourses",
            &[l3],
        );
    }
}

fn home_and_mother(r: &mut R) {
    let [l1, l4, l7, l9, l10] = [1, 4, 7, 9, 10].map(|n| r.lord(n));
    let benefic_mate = |r: &R, b: usize| r.benefics().into_iter().any(|p| r.with(b, p));
    let malefic_mate = |r: &R, b: usize| r.malefics().into_iter().any(|m| r.with(b, m));
    let malefic_aspect = |r: &R, b: usize| r.malefics().into_iter().any(|m| r.aspects(m, b));
    if benefic_mate(r, l4) && r.in_kendra_or_trikona(l4) {
        r.add(
            "187",
            "Home",
            "Uttama Griha",
            "The 4th lord with benefics in a kendra or trikona",
            "Possesses good houses",
            &[l4],
        );
    }
    let group: Vec<usize> = {
        let mut g = vec![l4, l10, 7, 3];
        g.sort_unstable();
        g.dedup();
        g
    };
    if group.len() > 1 && group.iter().all(|&b| r.s(b) == r.s(l4)) {
        r.add(
            "188",
            "Home",
            "Vichitra Saudha Prakara",
            "The 4th and 10th lords together with Saturn and Mars",
            "Acquires innumerable mansions",
            &group,
        );
    }
    const AYATNA: &str = "Acquires substantial house property with hardly any effort";
    if [l1, l7].iter().all(|&b| matches!(r.house(b), 1 | 4) && r.benefic_aspect(b)) {
        r.add(
            "189",
            "Home",
            "Ayatna Griha Prapta",
            "The lagna and 7th lords in the lagna or 4th, aspected by benefics",
            AYATNA,
            &[l1, l7],
        );
    }
    if r.in_kendra(l9) && r.own_or_exalt(l4) {
        r.add(
            "190",
            "Home",
            "Ayatna Griha Prapta",
            "The 9th lord in a kendra, and the 4th lord in exaltation, moolatrikona or own sign",
            AYATNA,
            &[l9, l4],
        );
    }
    const GRIHANASA: &str = "Loses all house property";
    if r.house(l4) == 12 && malefic_aspect(r, l4) {
        r.add("191", "Home", "Grihanasa", "The 4th lord in the 12th, aspected by a malefic", GRIHANASA, &[l4]);
    }
    let n4 = r.navamsa_lord(l4);
    if r.house(n4) == 12 {
        r.add("192", "Home", "Grihanasa", "The lord of the 4th lord's navamsa in the 12th", GRIHANASA, &[l4, n4]);
    }
    const PUJYA: &str = "Respected by relatives and friends";
    if r.benefic(l4) && r.benefics().into_iter().any(|p| p != l4 && r.aspects(p, l4)) && r.house(4) == 1 {
        r.add(
            "193",
            "Home",
            "Bandhu Pujya",
            "A benefic 4th lord aspected by another benefic, with Mercury in the lagna",
            PUJYA,
            &[l4, 4],
        );
    }
    if r.joined_or_aspected(l4, 5) || r.house(5) == 4 || r.aspects_sign(5, r.sign_of(4)) {
        r.add(
            "194",
            "Home",
            "Bandhu Pujya",
            "The 4th house or its lord joined or aspected by Jupiter",
            PUJYA,
            &[l4, 5],
        );
    }
    if malefic_mate(r, l4) || r.cruel_d60(l4) || r.weak(l4) {
        r.add(
            "195",
            "Home",
            "Bandhubhisthyaktha",
            "The 4th lord with malefics, in a cruel shashtiamsa, or in an enemy's or debilitation sign",
            "Deserted by his relatives",
            &[l4],
        );
    }
    const LONG_LIVED: &str = "The mother lives long";
    let fourth_benefic = r.in_house(4).into_iter().any(|b| r.benefic(b));
    if fourth_benefic && r.exalted(l4) && r.strong(2) {
        r.add(
            "196",
            "Home",
            "Matrudeerghayur",
            "A benefic in the 4th, the 4th lord exalted, and the Moon strong",
            LONG_LIVED,
            &[l4, 2],
        );
    }
    if r.strong(n4) && r.in_kendra(n4) && matches!(r.from(2, n4), 1 | 4 | 7 | 10) {
        r.add(
            "197",
            "Home",
            "Matrudeerghayur",
            "The lord of the 4th lord's navamsa strong, in a kendra from the lagna and from the Moon",
            LONG_LIVED,
            &[n4],
        );
    }
    const EARLY_LOSS: &str = "The mother dies very early";
    if r.hemmed(2) || malefic_aspect(r, 2) || malefic_mate(r, 2) {
        r.add(
            "198",
            "Home",
            "Matrunasa",
            "The Moon hemmed in between, aspected by or associated with malefics",
            EARLY_LOSS,
            &[2],
        );
    }
    let nn4 = r.navamsa_lord(n4);
    if r.in_dusthana(nn4) {
        r.add(
            "199",
            "Home",
            "Matrunasa",
            "The lord of the navamsa held by the 4th lord's navamsa lord in the 6th, 8th or 12th",
            EARLY_LOSS,
            &[l4, n4, nn4],
        );
    }
    let fourth_malefic = (1..=9).any(|b| r.house(b) == 4 && r.malefic(b));
    let afflicted_in_kendra: Vec<usize> =
        [2, 6].into_iter().filter(|&b| r.in_kendra(b) && r.malefic_touch(b)).collect();
    if !afflicted_in_kendra.is_empty() && fourth_malefic {
        r.add(
            "200",
            "Home",
            "Matrugami",
            "The Moon or Venus in a kendra joined or aspected by a malefic, with a malefic in the 4th",
            "Guilty of committing adultery with his own mother",
            &afflicted_in_kendra,
        );
    }
    if r.house(l7) == 4 && r.with(l7, 6) && (r.malefic_touch(l7) || r.cruel_d60(l7) || r.cruel_d60(6)) {
        r.add(
            "201",
            "Home",
            "Sahodareesangama",
            "The 7th lord and Venus together in the 4th, afflicted by malefics or in cruel shashtiamsas",
            "Guilty of intercourse with his own sisters",
            &[l7, 6],
        );
    }
    const KAPATA: &str = "Becomes a hypocrite";
    if fourth_malefic && (r.malefic_touch(l4) || r.hemmed(l4)) {
        r.add(
            "202",
            "Home",
            "Kapata",
            "A malefic in the 4th, and the 4th lord joined or aspected by malefics or hemmed in between them",
            KAPATA,
            &[l4],
        );
    }
    if [7, 3, 8].iter().all(|&b| r.house(b) == 4) && r.malefic(l10) && r.house(l10) == 4 && malefic_aspect(r, l10)
    {
        r.add(
            "203",
            "Home",
            "Kapata",
            "Saturn, Mars, Rahu and a malefic 10th lord in the 4th, the 10th lord aspected by malefics",
            KAPATA,
            &[7, 3, 8, l10],
        );
    }
    if r.with(l4, 7) && r.with(l4, 8) && r.s(l4) == r.cx.c.mandi && malefic_aspect(r, l4) {
        r.add(
            "204",
            "Home",
            "Kapata",
            "The 4th lord with Saturn, Maandi and Rahu, aspected by malefics",
            KAPATA,
            &[l4, 7, 8],
        );
    }
    const NISHKAPATA: &str = "Pure-hearted; hates secrecy and hypocrisy";
    let dignified_in_4th =
        r.in_house(4).into_iter().any(|b| r.benefic(b) || r.own_or_exalt(b) || r.cx.friendly_sign(b));
    if dignified_in_4th || R::benefic_sign(r.sign_of(4)) {
        r.add(
            "205",
            "Home",
            "Nishkapata",
            "A benefic, or a planet in exaltation, own or friendly sign, in the 4th; or the 4th a benefic sign",
            NISHKAPATA,
            &r.in_house(4),
        );
    }
    if r.house(l1) == 4 && (r.benefic_touch(l1) || r.vaiseshikamsa(l1, 3)) {
        r.add(
            "206",
            "Home",
            "Nishkapata",
            "The lagna lord in the 4th, joined or aspected by a benefic or in Uttamamsa or better",
            NISHKAPATA,
            &[l1],
        );
    }
    if l1 == 4 && l4 == 4 && r.malefic_touch(4) {
        r.add(
            "207",
            "Home",
            "Matru Satrutwa",
            "Mercury, lord of the lagna and the 4th, joined or aspected by a malefic",
            "Hates his mother",
            &[4],
        );
    }
    let friends = l1 == l4
        || NATURAL[l1 - 1][l4 - 1] == 2
        || matches!(r.cx.compound(l1, l4), 1 | 2)
        || (r.benefic_aspect(l1) && r.benefic_aspect(l4));
    if friends {
        r.add(
            "208",
            "Home",
            "Matru Sneha",
            "The 1st and 4th houses share a lord, or their lords are friends, or both are aspected by benefics",
            "Cordial relations between mother and son",
            &[l1, l4],
        );
    }
    const VAHANA: &str = "Material comforts and conveyances";
    if matches!(r.house(l1), 4 | 9 | 11) {
        r.add("209", "Home", "Vahana", "The lagna lord in the 4th, 9th or 11th", VAHANA, &[l1]);
    }
    let exalt_lord = r.dispositor(l4);
    if r.exalted(l4) && r.in_kendra_or_trikona(exalt_lord) {
        r.add(
            "210",
            "Home",
            "Vahana",
            "The 4th lord exalted, and the lord of its exaltation sign in a kendra or trikona",
            VAHANA,
            &[l4, exalt_lord],
        );
    }
}

fn children(r: &mut R) {
    let [l1, l3, l4, l5, l7, l8] = [1, 3, 4, 5, 7, 8].map(|n| r.lord(n));
    let fifth = r.sign_of(5);
    if [5, l1, l7, l5].iter().all(|&b| r.weak(b)) {
        r.add(
            "211",
            "Children",
            "Anapathya",
            "Jupiter and the lords of the lagna, 7th and 5th all weak",
            "No issues",
            &[5, l1, l7, l5],
        );
    }
    const SARPA: &str = "Death of children through the curse of serpents";
    let mars_sign = matches!(fifth, 0 | 7);
    if r.house(8) == 5 && (r.aspects(3, 8) || mars_sign) {
        r.add(
            "212",
            "Children",
            "Sarpasapa",
            "Rahu in the 5th aspected by Mars, or Rahu in the 5th when it is a sign of Mars",
            SARPA,
            &[8, 3],
        );
    }
    if r.with(l5, 8) && r.house(7) == 5 && r.joined_or_aspected(7, 2) {
        r.add(
            "213",
            "Children",
            "Sarpasapa",
            "The 5th lord with Rahu, and Saturn in the 5th joined or aspected by the Moon",
            SARPA,
            &[l5, 8, 7, 2],
        );
    }
    if r.with(5, 3) && r.house(8) == 1 && r.in_dusthana(l5) {
        r.add(
            "214",
            "Children",
            "Sarpasapa",
            "Jupiter (karaka for children) with Mars, Rahu in the lagna, and the 5th lord in a dusthana",
            SARPA,
            &[5, 3, 8, l5],
        );
    }
    if mars_sign && r.house(8) == 5 && r.joined_or_aspected(8, 4) {
        r.add(
            "215",
            "Children",
            "Sarpasapa",
            "Rahu in the 5th, a sign of Mars, joined or aspected by Mercury",
            SARPA,
            &[8, 4],
        );
    }
    if r.house(1) == 5 && (r.debilitated(1) || matches!(r.cx.c.d9[1], 9 | 10) || r.hemmed(1)) {
        r.add(
            "216",
            "Children",
            "Pitrusapa Sutakshaya",
            "The Sun in the 5th debilitated, in a Capricorn or Aquarius navamsa, or hemmed in by malefics",
            "Loses issues through the father's wrath",
            &[1],
        );
    }
    if r.house(l8) == 5 && r.house(l5) == 8 && r.house(2) == 6 && r.house(l4) == 6 {
        r.add(
            "217",
            "Children",
            "Matrusapa Sutakshaya",
            "The 8th lord in the 5th, the 5th lord in the 8th, and the Moon and 4th lord in the 6th",
            "Loss of children through the mother's curse",
            &[l8, l5, 2, l4],
        );
    }
    if r.house(l1) == 8 && r.house(l5) == 8 && r.house(l3) == 5 && r.house(3) == 5 && r.house(8) == 5 {
        r.add(
            "218",
            "Children",
            "Bhratrusapa Sutakshaya",
            "The lagna and 5th lords in the 8th, and the 3rd lord with Mars and Rahu in the 5th",
            "Death of children through curses from brothers",
            &[l1, l5, l3, 3, 8],
        );
    }
    let weak_moon = !r.waxing() || r.weak(2);
    if r.house(1) == 5 && r.house(7) == 5 && r.house(2) == 7 && weak_moon && r.house(8) == 1 && r.house(5) == 12 {
        r.add(
            "219",
            "Children",
            "Pretasapa",
            "The Sun and Saturn in the 5th, a weak Moon in the 7th, Rahu in the lagna and Jupiter in the 12th",
            "Children die through the curse of the departed",
            &[1, 7, 2, 8, 5],
        );
    }
    const BAHU: &str = "A large number of children";
    if r.house(8) == 5 && !matches!(r.cx.c.d9[8], 9 | 10) {
        r.add("220", "Children", "Bahuputra", "Rahu in the 5th, in a navamsa not of Saturn", BAHU, &[8]);
    }
    let bahu: Vec<usize> = (1..=9)
        .filter(|&p| p != l7 && r.with(p, l7))
        .map(|p| r.navamsa_lord(p))
        .filter(|&n| matches!(r.house(n), 1 | 2 | 5))
        .collect();
    if !bahu.is_empty() {
        r.add(
            "221",
            "Children",
            "Bahuputra",
            "The navamsa lord of a planet with the 7th lord in the 1st, 2nd or 5th",
            BAHU,
            &[vec![l7], bahu].concat(),
        );
    }
    const DATTA: &str = "Has adopted children";
    if r.house(3) == 5 && r.house(7) == 5 && matches!(r.s(l1), 2 | 5) && r.joined_or_aspected(l1, 4) {
        r.add(
            "222",
            "Children",
            "Dattaputra",
            "Mars and Saturn in the 5th, and the lagna lord in a sign of Mercury, joined or aspected by Mercury",
            DATTA,
            &[3, 7, l1],
        );
    }
    let benefic_mate = |r: &R, b: usize| r.benefics().into_iter().any(|p| p != b && r.with(b, p));
    if r.house(l7) == 11 && benefic_mate(r, l5) && (r.house(3) == 5 || r.house(7) == 5) {
        r.add(
            "223",
            "Children",
            "Dattaputra",
            "The 7th lord in the 11th, the 5th lord with a benefic, and Mars or Saturn in the 5th",
            DATTA,
            &[l7, l5],
        );
    }
    if r.in_dusthana(l5) {
        r.add("224", "Children", "Aputra", "The 5th lord in a dusthana", "No issues", &[l5]);
    }
    if r.in_kendra_or_trikona(l5) {
        r.add("225", "Children", "Ekaputra", "The 5th lord in a kendra or trikona", "Only one son", &[l5]);
    }
    if l5 == 5 && r.strong(1) {
        r.add(
            "226",
            "Children",
            "Suputra",
            "Jupiter lord of the 5th, and the Sun favourably placed",
            "A worthy son",
            &[5, 1],
        );
    }
    const PUTRA: &str = "Begets a son in the 32nd, 33rd or 40th year";
    if r.house(5) == 5 && r.with(l5, 6) {
        r.add(
            "227",
            "Children",
            "Kalanirdesat Putra",
            "Jupiter in the 5th, and the 5th lord with Venus",
            PUTRA,
            &[5, l5, 6],
        );
    }
    if r.house(5) == 9 && r.from(5, 6) == 9 && r.with(6, l1) {
        r.add(
            "228",
            "Children",
            "Kalanirdesat Putra",
            "Jupiter in the 9th, and Venus in the 9th from Jupiter with the lagna lord",
            PUTRA,
            &[5, 6, l1],
        );
    }
    const PUTRANASA: &str = "Loss of issues in the 32nd and 40th years";
    let malefic_mate = |r: &R, b: usize| r.malefics().into_iter().any(|m| m != b && r.with(b, m));
    if r.house(8) == 5 && malefic_mate(r, l5) && r.debilitated(5) {
        r.add(
            "229",
            "Children",
            "Kalanirdesat Putranasa",
            "Rahu in the 5th, the 5th lord with a malefic, and Jupiter debilitated",
            PUTRANASA,
            &[8, l5, 5],
        );
    }
    let malefic_in =
        |r: &R, from_sign: usize| r.malefics().into_iter().any(|m| crate::yogas::rel(from_sign, r.s(m)) == 4);
    if malefic_in(r, r.s(5)) && malefic_in(r, r.cx.lagna()) {
        r.add(
            "230",
            "Children",
            "Kalanirdesat Putranasa",
            "Malefics in the 5th from Jupiter and from the lagna",
            PUTRANASA,
            &[5],
        );
    }
    if r.benefic(l5) && (r.benefics().into_iter().any(|p| p != l5 && r.aspects(p, l5)) || R::benefic_sign(r.s(l5)))
    {
        r.add(
            "231",
            "Children",
            "Buddhimaturya",
            "A benefic 5th lord aspected by another benefic or in a benefic sign",
            "A man of great intelligence and character",
            &[l5],
        );
    }
    let n5 = r.navamsa_lord(l5);
    if r.benefic(l5) && r.benefic_aspect(n5) {
        r.add(
            "232",
            "Children",
            "Theevrabuddhi",
            "A benefic 5th lord whose navamsa lord is aspected by benefics",
            "Precociously intelligent",
            &[l5, n5],
        );
    }
    if r.malefic_touch(l1) && r.house(7) == 5 && r.aspects(7, l1) {
        r.add(
            "233",
            "Children",
            "Buddhi Jada",
            "The lagna lord joined or aspected by malefics, Saturn in the 5th aspecting the lagna lord",
            "A dunce",
            &[l1, 7],
        );
    }
    let mridu_own = r.cx.c.d60[5] == MRIDU && owns(5, r.cx.c.d9[5]);
    if (mridu_own || r.vaiseshikamsa(5, 4)) && r.benefic_aspect(5) {
        r.add(
            "234",
            "Children",
            "Thrikalagnana",
            "Jupiter in Mridu shashtiamsa in his own navamsa, or in Gopuramsa, aspected by a benefic",
            "Able to read the past, present and future",
            &[5],
        );
    }
    let fifth_benefics: Vec<usize> = r.benefics().into_iter().filter(|&b| r.house(b) == 5).collect();
    if (r.house(5) == 5 && r.house(6) == 5)
        || r.house(4) == 5
        || (R::benefic_sign(fifth) && !fifth_benefics.is_empty())
    {
        r.add(
            "235",
            "Children",
            "Putra Sukha",
            "Jupiter and Venus in the 5th, or Mercury there, or benefics in the 5th when it is a benefic sign",
            "Happiness through children",
            &[vec![5, 6, 4], fifth_benefics].concat().into_iter().filter(|&b| r.house(b) == 5).collect::<Vec<_>>(),
        );
    }
}

fn wife_and_fortune(r: &mut R) {
    let [l1, l2, l5, l6, l7, l8, l9, l10, l12] = [1, 2, 5, 6, 7, 8, 9, 10, 12].map(|n| r.lord(n));
    if [l10, l2, l7].iter().all(|&b| r.house(b) == 10) {
        r.add(
            "236",
            "Marriage",
            "Jara",
            "The lords of the 10th, 2nd and 7th in the 10th",
            "Extra-marital relations with a number of women",
            &[l10, l2, l7],
        );
    }
    if r.strong(l5) && r.strong(l7) && r.with(l5, l6) && r.with(l7, l6) && r.benefic_aspect(l6) {
        r.add(
            "237",
            "Marriage",
            "Jarajaputra",
            "Strong 5th and 7th lords with the 6th lord, aspected by benefics",
            "Lacks the power of procreation, while the wife has a son by another man",
            &[l5, l7, l6],
        );
    }
    if l1 != l7 && (r.with(l1, l7) || (r.aspects(l1, l7) && r.aspects(l7, l1))) {
        r.add(
            "238",
            "Marriage",
            "Bahu Stree",
            "The lagna and 7th lords together or in mutual aspect",
            "Many wives",
            &[l1, l7],
        );
    }
    let virtuous: Vec<usize> =
        [l7, 6].into_iter().filter(|&b| [5, 4].iter().any(|&p| r.joined_or_aspected(b, p))).collect();
    if !virtuous.is_empty() {
        r.add(
            "239",
            "Marriage",
            "Satkalatra",
            "The 7th lord or Venus joined or aspected by Jupiter or Mercury",
            "A noble and virtuous wife",
            &virtuous,
        );
    }
    if r.house(l7) == 4 && r.with(l7, 6) {
        r.add(
            "240",
            "Marriage",
            "Bhaga Chumbana",
            "The 7th lord in the 4th with Venus",
            "Indulges in bhaga chumbana (caressing the pudendum muliebre)",
            &[l7, 6],
        );
    }
    let bhagya: Vec<usize> = r
        .benefics()
        .into_iter()
        .filter(|&b| r.strong(b) && matches!(r.house(b), 1 | 3 | 5) && r.aspects_sign(b, r.sign_of(9)))
        .collect();
    if !bhagya.is_empty() {
        r.add(
            "241",
            "Fortune",
            "Bhagya",
            "A strong benefic in the lagna, 3rd or 5th, aspecting the 9th",
            "Extremely fortunate, pleasure-loving and rich",
            &bhagya,
        );
    }
    if r.in_dusthana(1) && r.house(l8) == 9 && r.house(l12) == 1 && r.house(l6) == 5 {
        r.add(
            "242",
            "Fortune",
            "Jananatpurvam Pitru Marana",
            "The Sun in the 6th, 8th or 12th, the 8th lord in the 9th, the 12th lord in the lagna and the 6th lord in the 5th",
            "A posthumous child",
            &[1, l8, l12, l6],
        );
    }
    let ninth_benefic = r.in_house(9).into_iter().any(|b| r.benefic(b));
    if r.exalted(l9) && r.benefic_aspect(l9) && ninth_benefic {
        r.add(
            "243",
            "Fortune",
            "Dhatrutwa",
            "The 9th lord exalted and aspected by a benefic, with a benefic in the 9th",
            "An embodiment of generosity",
            &[l9],
        );
    }
    let afflicted = |r: &R, b: usize| r.cruel_navamsa(b) || r.malefics().into_iter().any(|m| r.aspects(m, b));
    if r.house(1) == 10 && r.house(7) == 10 && afflicted(r, 1) && afflicted(r, 7) {
        r.add(
            "244",
            "Fortune",
            "Apakeerti",
            "The Sun and Saturn in the 10th, in malefic navamsas or aspected by malefics",
            "A bad reputation",
            &[1, 7],
        );
    }
}
