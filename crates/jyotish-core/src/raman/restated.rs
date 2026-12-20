//! Raman's versions of yogas JHora also defines, with different conditions.
//! Each is shown beside JHora's and marked with the JHora yoga it differs
//! from, so the two readings can be compared.

use super::R;
use crate::yogas::{owns, EXALT, LORDS, NATURAL};

impl R<'_, '_> {
    #[allow(clippy::too_many_arguments)]
    fn add_vs(
        &mut self,
        no: &str,
        group: &'static str,
        name: &str,
        def: &str,
        result: &str,
        planets: &[usize],
        jhora: &'static str,
    ) {
        self.add(no, group, name, def, result, planets);
        self.cx.mark_differs(jhora);
    }
    /// Bodies, Sun to Ketu, in house `n` from the lagna.
    fn occupants(&self, n: usize) -> Vec<usize> {
        (1..=9).filter(|&b| self.house(b) == n).collect()
    }
    /// Body `b` occupies its own, exaltation or a friend's navamsa.
    fn good_navamsa(&self, b: usize) -> bool {
        let n = self.cx.c.d9[b];
        owns(b, n) || EXALT[b] == n || (b <= 9 && NATURAL[b - 1][LORDS[n] - 1] == 2)
    }
    fn own_exalt_or_friendly(&self, b: usize) -> bool {
        self.own_or_exalt(b) || self.cx.friendly_sign(b)
    }
    /// Signs `a` and `b`'s lords have swapped.
    fn exchange(&self, a: usize, b: usize) -> bool {
        a != b && owns(a, self.s(b)) && owns(b, self.s(a))
    }
}

pub(super) fn restated(r: &mut R) {
    lunar_and_other(r);
    harihara_brahma(r);
    nabhasa(r);
    dhana(r);
    daridra(r);
}

fn lunar_and_other(r: &mut R) {
    let (l1, l4, l6, l7, l9, l10, l11) =
        (r.lord(1), r.lord(4), r.lord(6), r.lord(7), r.lord(9), r.lord(10), r.lord(11));
    let flank = |r: &R, d: usize| (3..=7).filter(|&b| r.from(2, b) == d).count();
    // Raman's summary: cancelled by a planet in a kendra from the lagna or the Moon.
    let kendra_occupied =
        (1..=7).filter(|&b| b != 2).any(|b| r.in_kendra(b) || matches!(r.from(2, b), 4 | 7 | 10));
    if flank(r, 2) == 0 && flank(r, 12) == 0 && !kendra_occupied {
        r.add_vs(
            "5",
            "Lunar",
            "Kemadruma",
            "No planets (the Sun and the nodes aside) in the 2nd or 12th from the Moon, and no planet in a kendra from the lagna or the Moon",
            "Dirty, sorrowful, doing unrighteous deeds, poor, dependent, a rogue and a swindler",
            &[2],
            "Kemadruma",
        );
    }
    let gap = (r.cx.c.lons[1] - r.cx.c.lons[4]).rem_euclid(360.0);
    if r.with(1, 4) && gap.min(360.0 - gap) > 10.0 {
        r.add_vs(
            "24",
            "Solar",
            "Budha-Aditya",
            "Mercury with the Sun, but more than 10° from him (Raman's summary)",
            "Highly intelligent, skilful in all works, good reputation, personal respect, surrounded by all comforts and happiness",
            &[1, 4],
            "Nipuna (Budha-Aditya)",
        );
    }
    const UPACHAYA: [usize; 4] = [3, 6, 10, 11];
    let mut vasu: Vec<usize> = r.benefics().into_iter().filter(|&b| UPACHAYA.contains(&r.house(b))).collect();
    vasu.extend(r.benefics().into_iter().filter(|&b| b != 2 && UPACHAYA.contains(&r.from(2, b))));
    if !vasu.is_empty() {
        r.add_vs(
            "9",
            "Other",
            "Vasumathi",
            "Benefics in the upachayas (3, 6, 10, 11) from the lagna or from the Moon",
            "Not a dependent; always commands plenty of wealth (two benefics give less, one ordinary wealth)",
            &vasu,
            "Vasumati",
        );
    }
    let tenth: Vec<usize> =
        r.benefics().into_iter().filter(|&b| r.house(b) == 10 || (b != 2 && r.from(2, b) == 10)).collect();
    if !tenth.is_empty() {
        r.add_vs(
            "13",
            "Other",
            "Amala",
            "A benefic in the 10th from the lagna or the Moon",
            "Lasting fame and reputation, a spotless character and a prosperous life",
            &tenth,
            "Amala",
        );
    }
    let kendra_benefics: Vec<usize> = r.benefics().into_iter().filter(|&b| r.in_kendra(b)).collect();
    let clean = |r: &R, n: usize| r.occupants(n).iter().all(|&b| r.benefic(b));
    if !kendra_benefics.is_empty() && clean(r, 6) && clean(r, 8) {
        r.add_vs(
            "14",
            "Other",
            "Parvata",
            "Benefics in kendras, with the 6th and 8th empty or holding only benefics",
            "Wealthy, prosperous, liberal, charitable, humorous, head of a town or village; passionate",
            &kendra_benefics,
            "Parvata",
        );
    }
    if l4 != l9 && matches!(r.from(l4, l9), 1 | 4 | 7 | 10) && r.strong(l1) {
        r.add_vs(
            "15",
            "Other",
            "Kahala",
            "The 4th and 9th lords in mutual kendras, with a strong lagna lord",
            "Stubborn, not well informed, daring, head of a small army and a few villages",
            &[l4, l9, l1],
            "Kaahala",
        );
    }
    if r.strong(l1) && r.own_or_exalt(l9) && r.in_kendra_or_trikona(l9) {
        r.add_vs(
            "27",
            "Other",
            "Lakshmi",
            "A strong lagna lord, and the 9th lord in own or exaltation sign in a kendra or trikona",
            "Wealthy, noble, learned, of high integrity and reputation, handsome, a good ruler, enjoying all the pleasures and comforts of life",
            &[l1, l9],
            "Lakshmi",
        );
    }
    if r.exalted(l7) && r.house(l7) == 10 && r.house(l10) == 9 {
        r.add_vs(
            "31",
            "Other",
            "Sreenatha",
            "The exalted 7th lord in the 10th, and the 10th lord in the 9th",
            "Bears the insignia of Vishnu, an agreeable speaker, godly, a good wife and children, loved by all",
            &[l7, l10],
            "Sreenatha",
        );
    }
    let mridanga: Vec<usize> = (1..=7)
        .filter(|&p| r.exalted(p))
        .map(|p| r.navamsa_lord(p))
        .filter(|&l| r.in_kendra_or_trikona(l) && r.own_exalt_or_friendly(l))
        .collect();
    if !mridanga.is_empty() && r.strong(l1) {
        r.add_vs(
            "46",
            "Other",
            "Mridanga",
            "The navamsa lord of an exalted planet in a kendra or trikona in a friendly or exaltation sign, with a strong lagna lord",
            "Respected by rulers, famous, attractive and commanding much influence",
            &[mridanga, vec![l1]].concat(),
            "Mridanga",
        );
    }
    let d = r.dispositor(l1);
    let (x1, x2) = (r.dispositor(d), r.navamsa_lord(d));
    let placed = |r: &R, x: usize| r.in_kendra_or_trikona(x) || r.own_or_exalt(x);
    let pari: Vec<usize> = [x1, x2].into_iter().filter(|&x| placed(r, x)).collect();
    if !pari.is_empty() {
        r.add_vs(
            "47",
            "Other",
            "Parijatha",
            "The lord of the sign holding the lagna lord's dispositor, or of that dispositor's navamsa, in a kendra, trikona, own or exaltation sign",
            "Happy in the middle and last parts of life, honoured by rulers, fond of wars, generous and famous",
            &pari,
            "Kalpadruma/Parijata",
        );
    }
    if matches!(r.house(5), 2 | 5)
        && [4, 6].iter().all(|&b| r.joined_or_aspected(5, b))
        && matches!(r.dispositor(5), 4 | 6)
    {
        r.add_vs(
            "49",
            "Other",
            "Kalanidhi",
            "Jupiter in the 2nd or 5th in a sign of Mercury or Venus, joined or aspected by Mercury and Venus",
            "Highly passionate, good-natured, favoured by rulers, owning many conveyances and free of disease",
            &[5, 4, 6],
            "Kalanidhi",
        );
    }
    if r.in_kendra(5) && r.in_kendra(6) && R::movable(r.cx.lagna()) && r.exalted(7) && r.in_kendra(7) {
        r.add_vs(
            "50",
            "Other",
            "Amsavatara",
            "Venus and Jupiter in kendras, a movable lagna, and Saturn exalted in a kendra",
            "Unsullied fame, versatile learning, passions under control, an authority on philosophy, a ruler or an equal to him",
            &[6, 5, 7],
            "Amsavatara",
        );
    }
    if r.house(5) == 1 && r.house(2) == 7 && r.from(2, 1) == 8 {
        r.add_vs(
            "52",
            "Other",
            "Kusuma",
            "Jupiter in the lagna, the Moon in the 7th, and the Sun in the 8th from the Moon",
            "A ruler or equal to one, protector of kith and kin, founder of a town or a headman, of unsullied reputation",
            &[5, 2, 1],
            "Kusuma",
        );
    }
    let has = |r: &R, n: usize, benefic: bool| r.occupants(n).iter().any(|&b| r.benefic(b) == benefic);
    if has(r, 1, false)
        && has(r, 9, false)
        && has(r, 5, false)
        && has(r, 5, true)
        && has(r, 4, false)
        && has(r, 8, false)
    {
        let ps: Vec<usize> = [1, 9, 5, 4, 8].iter().flat_map(|&n| r.occupants(n)).collect();
        r.add_vs(
            "53",
            "Other",
            "Matsya",
            "Malefics in the lagna and 9th, malefics and benefics in the 5th, and malefics in the 4th and 8th",
            "An ocean of love, good-natured, of strong character, famous, religious and learned",
            &ps,
            "Matsya",
        );
    }
    let kurma = |r: &R, houses: [usize; 3], dignified: &dyn Fn(&R, usize) -> bool| {
        houses.iter().all(|&n| {
            let occ = r.occupants(n);
            !occ.is_empty() && occ.iter().all(|&b| r.benefic(b) && dignified(r, b))
        })
    };
    let by_navamsa = kurma(r, [5, 6, 7], &|r, b| r.good_navamsa(b));
    let by_sign = kurma(r, [1, 3, 11], &|r, b| r.own_exalt_or_friendly(b));
    if by_navamsa || by_sign {
        let houses: &[usize] = if by_navamsa { &[5, 6, 7] } else { &[1, 3, 11] };
        let ps: Vec<usize> = houses.iter().flat_map(|&n| r.occupants(n)).collect();
        r.add_vs(
            "54",
            "Other",
            "Kurma",
            "Benefics in the 5th, 6th and 7th in own, exaltation or friendly navamsas; or benefics in the 1st, 3rd and 11th in own, exaltation or friendly signs",
            "World famous, princely enjoyments, righteous, courageous, happy, helpful, a leader of men of mild temperament",
            &ps,
            "Koorma",
        );
    }
    if r.debilitated(l6) && r.deeply_exalted(l10) {
        r.add_vs(
            "58",
            "Other",
            "Jaya",
            "The 6th lord debilitated and the 10th lord deeply exalted",
            "Happy, victorious over enemies, successful in all ventures and long-lived",
            &[l6, l10],
            "Jaya",
        );
    }
    if l11 != 6 && r.deeply_exalted(l11) && r.with(l11, 6) && matches!(r.from(l1, l11), 1 | 4 | 7 | 10) {
        r.add_vs(
            "59",
            "Other",
            "Vidyut",
            "The 11th lord deeply exalted, with Venus, in a kendra from the lagna lord",
            "Charitable, pleasure-loving, a treasurer or controller of wealth, a great ruler or an equal to him",
            &[l11, 6, l1],
            "Vidyut",
        );
    }
}

fn harihara_brahma(r: &mut R) {
    const RESULT: &str = "An eminent scholar in the Vedas, truthful, surrounded by pleasures, a pleasing speaker, conqueror of enemies, helpful and virtuous";
    let (l1, l2, l7) = (r.lord(1), r.lord(2), r.lord(7));
    let hari: Vec<usize> =
        r.benefics().into_iter().filter(|&b| b != l2 && matches!(r.from(l2, b), 8 | 12)).collect();
    if !hari.is_empty() {
        r.add_vs(
            "51",
            "Other",
            "Harihara Brahma",
            "Benefics in the 8th or 12th from the 2nd lord",
            RESULT,
            &[hari, vec![l2]].concat(),
            "Hari",
        );
    }
    if r.from(l7, 5) == 4 && r.from(l7, 2) == 9 && r.from(l7, 4) == 8 {
        r.add_vs(
            "51",
            "Other",
            "Harihara Brahma",
            "Jupiter, the Moon and Mercury in the 4th, 9th and 8th from the 7th lord",
            RESULT,
            &[5, 2, 4, l7],
            "Hara",
        );
    }
    if r.from(l1, 1) == 4 && r.from(l1, 6) == 10 && r.from(l1, 3) == 11 {
        r.add_vs(
            "51",
            "Other",
            "Harihara Brahma",
            "The Sun, Venus and Mars in the 4th, 10th and 11th from the lagna lord",
            RESULT,
            &[1, 6, 3, l1],
            "Brahma",
        );
    }
}

fn nabhasa(r: &mut R) {
    let kendra: Vec<usize> = (1..=9).filter(|&b| r.in_kendra(b)).collect();
    let benefics = r.benefics();
    if !benefics.is_empty() && benefics.iter().all(|&b| r.in_kendra(b)) && kendra.iter().all(|&b| r.benefic(b)) {
        r.add_vs(
            "101",
            "Nabhasa",
            "Srik (Mala)",
            "All the benefics in kendras, which hold only benefics",
            "Lives in comfort, possesses conveyances and has many enjoyments",
            &benefics,
            "Maalaa",
        );
    }
    let malefics = r.malefics();
    if malefics.iter().all(|&b| r.in_kendra(b)) && kendra.iter().all(|&b| r.malefic(b)) {
        r.add_vs(
            "102",
            "Nabhasa",
            "Sarpa",
            "All the malefics in kendras, which hold only malefics",
            "Miserable in many ways, cruel and stupid",
            &malefics,
            "Sarpa",
        );
    }
}

fn dhana(r: &mut R) {
    const MUCH: &str = "Acquires much wealth";
    const IMMENSE: &str = "Acquires immense wealth";
    let fifth = r.cx.h(4);
    let lagna = r.cx.lagna();
    // (number, test, definition, planets)
    let by_fifth: [(&str, bool, &str, [usize; 3]); 5] = [
        (
            "118",
            matches!(fifth, 1 | 6) && r.house(6) == 5 && r.house(7) == 11,
            "The 5th a sign of Venus with Venus in it, and Saturn in the 11th",
            [6, 7, 0],
        ),
        (
            "119",
            owns(4, fifth) && r.house(4) == 5 && r.house(2) == 11 && r.house(3) == 11,
            "Mercury in his own sign in the 5th, the Moon and Mars in the 11th",
            [4, 2, 3],
        ),
        (
            "120",
            owns(7, fifth) && r.house(7) == 5 && r.house(4) == 11 && r.house(3) == 11,
            "Saturn in his own sign in the 5th, Mercury and Mars in the 11th",
            [7, 4, 3],
        ),
        (
            "121",
            fifth == 4 && r.house(1) == 5 && r.house(5) == 11 && r.house(2) == 11,
            "The Sun in his own sign in the 5th, Jupiter and the Moon in the 11th",
            [1, 5, 2],
        ),
        (
            "122",
            owns(5, fifth) && r.house(5) == 5 && r.house(3) == 11 && r.house(2) == 11,
            "Jupiter in his own sign in the 5th, Mars and the Moon in the 11th",
            [5, 3, 2],
        ),
    ];
    for (no, hit, def, ps) in by_fifth {
        if hit {
            r.add_vs(no, "Dhana", "Dhana", def, MUCH, &ps, "Dhana");
        }
    }
    // A planet in its own sign as lagna, joined or aspected by others.
    let in_lagna = |r: &R, p: usize, signs: &[usize], others: &[usize], aspect_only: bool| {
        signs.contains(&lagna)
            && r.house(p) == 1
            && others.iter().all(|&o| if aspect_only { r.aspects(o, p) } else { r.joined_or_aspected(p, o) })
    };
    let by_lagna: [LagnaDhana; 6] = [
        ("123", 1, &[4], &[3, 5], false, "The Sun in a Leo lagna, joined or aspected by Mars and Jupiter"),
        ("124", 2, &[3], &[5, 3], true, "The Moon in a Cancer lagna, aspected by Jupiter and Mars"),
        (
            "125",
            3,
            &[0, 7],
            &[2, 6, 7],
            false,
            "Mars in an Aries or Scorpio lagna, joined or aspected by the Moon, Venus and Saturn",
        ),
        (
            "126",
            4,
            &[2, 5],
            &[7, 6],
            false,
            "Mercury in his own sign as lagna, joined or aspected by Saturn and Venus",
        ),
        (
            "127",
            5,
            &[8, 11],
            &[4, 3],
            false,
            "Jupiter in his own sign as lagna, joined or aspected by Mercury and Mars",
        ),
        (
            "128",
            6,
            &[1, 6],
            &[7, 4],
            false,
            "Venus in her own sign as lagna, joined or aspected by Saturn and Mercury",
        ),
    ];
    for (no, p, signs, others, aspect_only, def) in by_lagna {
        if in_lagna(r, p, signs, others, aspect_only) {
            r.add_vs(no, "Dhana", "Dhana", def, IMMENSE, &[&[p][..], others].concat(), "Dhana");
        }
    }
}

/// A Dhana yoga by a planet in its own sign as lagna: (number, planet, the
/// signs, the planets joining or aspecting it, aspect only, definition).
type LagnaDhana = (&'static str, usize, &'static [usize], &'static [usize], bool, &'static str);

fn daridra(r: &mut R) {
    const POOR: &str = "Dire poverty, financial straits, wretchedness and miseries";
    let [l1, l2, l5, l6, l7, l8, l12] = [1, 2, 5, 6, 7, 8, 12].map(|n| r.lord(n));
    let marakas = |r: &R, b: usize| r.joined_or_aspected(b, l2) || r.joined_or_aspected(b, l7);
    let mut hits: Vec<(&str, &str, Vec<usize>)> = Vec::new();
    if r.exchange(l12, l1) && (r.joined_or_aspected(l12, l7) || r.joined_or_aspected(l1, l7)) {
        hits.push((
            "144",
            "The 12th and lagna lords exchange signs, joined or aspected by the 7th lord",
            vec![l12, l1, l7],
        ));
    }
    if r.exchange(l6, l1) && (r.aspects(l2, 2) || r.aspects(l7, 2)) {
        hits.push((
            "145",
            "The 6th and lagna lords exchange signs, and the Moon is aspected by the 2nd or 7th lord",
            vec![l6, l1, 2],
        ));
    }
    if r.house(9) == 1 && r.house(2) == 1 {
        hits.push(("146", "Ketu and the Moon in the lagna", vec![9, 2]));
    }
    if r.house(l1) == 8 && marakas(r, l1) {
        hits.push(("147", "The lagna lord in the 8th, joined or aspected by the 2nd or 7th lord", vec![l1]));
    }
    let malefic_mate = r.malefics().into_iter().any(|m| r.with(l1, m));
    if r.in_dusthana(l1) && malefic_mate && marakas(r, l1) {
        hits.push((
            "148",
            "The lagna lord in the 6th, 8th or 12th with a malefic, joined or aspected by the 2nd or 7th lord",
            vec![l1],
        ));
    }
    let dusthana_lords = [l6, l8, l12];
    let malefic_aspect = |r: &R, b: usize| r.malefics().into_iter().any(|m| r.aspects(m, b));
    if dusthana_lords.iter().any(|&l| r.with(l1, l)) && malefic_aspect(r, l1) {
        hits.push(("149", "The lagna lord with the 6th, 8th or 12th lord, under malefic aspect", vec![l1]));
    }
    let benefic_touch = r.benefic_aspect(l5) || r.benefics().into_iter().any(|b| r.with(l5, b));
    if dusthana_lords.iter().any(|&l| r.with(l5, l)) && !benefic_touch {
        hits.push((
            "150",
            "The 5th lord with the 6th, 8th or 12th lord, with no benefic aspect or conjunction",
            vec![l5],
        ));
    }
    if matches!(r.house(l5), 6 | 10) && [l2, l6, l7, l8, l12].iter().any(|&l| r.aspects(l, l5)) {
        hits.push((
            "151",
            "The 5th lord in the 6th or 10th, aspected by the 2nd, 6th, 7th, 8th or 12th lord",
            vec![l5],
        ));
    }
    let (h9, h10) = (r.cx.h(8), r.cx.h(9));
    let lagna_malefics: Vec<usize> = [1, 3, 7, 8, 9]
        .into_iter()
        .filter(|&m| r.house(m) == 1 && !owns(m, h9) && !owns(m, h10) && marakas(r, m))
        .collect();
    if !lagna_malefics.is_empty() {
        hits.push(("152", "Natural malefics not owning the 9th or 10th in the lagna, joined or aspected by the maraka (2nd, 7th) lords", lagna_malefics));
    }
    let nl = LORDS[r.cx.c.d9[0]];
    if r.in_dusthana(l1) && r.in_dusthana(nl) && marakas(r, l1) && marakas(r, nl) {
        hits.push(("153", "The lords of the lagna and navamsa lagna in the 6th, 8th or 12th, joined or aspected by the 2nd or 7th lord", vec![l1, nl]));
    }
    for (no, def, ps) in hits {
        r.add_vs(no, "Daridra", "Daridra", def, POOR, &ps, "Daridra");
    }
}
