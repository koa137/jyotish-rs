//! Yogas from B.V. Raman's *Three Hundred Important Combinations*, appended
//! to JHora's catalogue (see [`crate::yogas`]). Each carries Raman's number,
//! his definition and his results.
//!
//! Where Raman leaves a term open, these checks settle it as follows:
//! - "Powerful", "strong", "strongly disposed": JHora's strong test (a kendra
//!   or kona, own or exaltation sign, or a friend's sign), as in `yogas.rs`.
//! - "Weak": debilitated or in an enemy's sign.
//! - Benefics are Raman's natural benefics: Jupiter, Venus, Mercury unless it
//!   is with a malefic, and the Moon while waxing. Everything else is malefic.
//! - "Aspect" is graha drishti (full aspects: the 7th, plus Mars 4/8, Jupiter
//!   5/9, Saturn 3/10); the nodes cast none. "Joins", "with", "associated"
//!   mean the same sign, or the same bhava when houses come from the chalit.
//! - Vaiseshikamsa is the Dasavarga count: two or more vargas in own,
//!   exaltation or moolatrikona sign (Paarijaata upwards); Uttamamsa is 3,
//!   Gopuramsa 4, Simhasanamsa 5, Paaraavatamsa (Parvatamsa) 6.
//! - "Deep exaltation" (paramochcha) is within 5° of the exaltation degree.
//! - A Full Moon is within 12° of opposition to the Sun.
//! - "Planets" are the seven, Sun to Saturn, unless Raman names the nodes.
//!
//! Yogas defined in both catalogues whose definitions differ appear twice:
//! JHora's, and Raman's (in [`restated`]) marked with the JHora yoga it
//! differs from.

mod bhavas;
mod raja_arishta;
mod restated;

use crate::yogas::{graha_drishti, owns, rel, Ctx, Sex, DEBIL, LORDS, NATURAL};

/// Deep exaltation longitudes by body (index 0 unused; nodes unused).
const DEEP_EXALT: [f64; 10] = [0.0, 10.0, 33.0, 298.0, 165.0, 95.0, 357.0, 200.0, 0.0, 0.0];
/// Raman's dry signs (Aries, Taurus, Gemini, Leo, Virgo, Sagittarius) and dry
/// planets (Sun, Mars, Saturn, and Mercury "for all practical purposes").
const DRY_SIGNS: [usize; 6] = [0, 1, 2, 4, 5, 8];
const DRY_PLANETS: [usize; 4] = [1, 3, 7, 4];
/// Raman's watery signs (Cancer, Aquarius, Capricorn, Pisces, Scorpio, Libra)
/// and watery planets (the Moon and Venus).
const WATERY_SIGNS: [usize; 6] = [3, 10, 9, 11, 7, 6];
const WATERY_PLANETS: [usize; 2] = [2, 6];

/// Parasara's sixty shashtiamsas in odd-sign order (even signs run in
/// reverse), as JHora names them.
pub const SHASHTIAMSAS: [&str; 60] = [
    "Ghora", "Rakshasa", "Deva", "Kubera", "Yaksha", "Kinnara", "Bhrashta", "Kulaghna", "Garala", "Vahni", "Maya",
    "Pureeshaka", "Apaampati", "Marutvaan", "Kaala", "Sarpa", "Amrita", "Indu", "Mridu", "Komala", "Heramba",
    "Brahma", "Vishnu", "Maheswara", "Deva", "Aardra", "Kali-naasa", "Kshiteesa", "Kamalaakara", "Gulika",
    "Mrityu", "Kaala", "Daavaagni", "Ghora", "Yama", "Kantaka", "Sudha", "Amrita", "Poorna Chandra",
    "Visha-dagdha", "Kula-naasa", "Vamsa-kshaya", "Utpaata", "Kaala", "Saumya", "Komala", "Seetala",
    "Karala-danshtra", "Chandra-mukhi", "Praveena", "Kaala Paavaka", "Dandaayudha", "Nirmala", "Saumya", "Kroora",
    "Ati-seetaka", "Amrita", "Payodhi", "Bhramana", "Chandra-rekha",
];
/// The cruel (krura) shashtiamsas, numbered 1..=60 in odd-sign order: those
/// with malefic names (Ghora, Rakshasa, Bhrashta, … Kroora, Bhramana).
const CRUEL_SHASHTIAMSAS: [u8; 27] =
    [1, 2, 7, 8, 9, 10, 11, 12, 15, 16, 30, 31, 32, 33, 34, 35, 36, 40, 41, 42, 43, 44, 48, 51, 52, 55, 59];
/// Pureeshaka (Raman's "Preta Puriha") and Mridu ("Mrudwamsa").
const PUREESHAKA: u8 = 12;
const MRIDU: u8 = 19;

/// The shashtiamsa (1..=60, odd-sign order) a sidereal longitude falls in.
pub fn shashtiamsa(lon: f64) -> u8 {
    let lon = lon.rem_euclid(360.0);
    let sign = (lon / 30.0) as usize % 12;
    let k = ((lon % 30.0) * 2.0) as u8 % 60 + 1;
    if sign.is_multiple_of(2) {
        k
    } else {
        61 - k
    }
}

/// Raman's reading of the chart: his benefics, aspects and strengths over the
/// shared yoga context.
struct R<'a, 'b> {
    cx: &'a mut Ctx<'b>,
}

impl R<'_, '_> {
    fn s(&self, b: usize) -> usize {
        self.cx.s[b]
    }
    /// House (1-based) of body `b` from the lagna.
    fn house(&self, b: usize) -> usize {
        self.cx.house0(b) + 1
    }
    /// House (1-based) of body `b` counted from body `from`.
    fn from(&self, from: usize, b: usize) -> usize {
        self.cx.from(from, b) + 1
    }
    fn lord(&self, n: usize) -> usize {
        self.cx.lord_of(n)
    }
    /// Lord of the sign body `b` occupies.
    fn dispositor(&self, b: usize) -> usize {
        LORDS[self.s(b)]
    }
    /// Lord of the navamsa body `b` occupies.
    fn navamsa_lord(&self, b: usize) -> usize {
        LORDS[self.cx.c.d9[b]]
    }
    fn with(&self, a: usize, b: usize) -> bool {
        a != b && self.cx.together(a, b)
    }
    /// Body `p` aspects the sign `sign` (graha drishti; nodes none).
    fn aspects_sign(&self, p: usize, sign: usize) -> bool {
        (1..=7).contains(&p) && graha_drishti(p, self.s(p), sign) && self.s(p) != sign
    }
    fn aspects(&self, p: usize, b: usize) -> bool {
        p != b && self.aspects_sign(p, self.s(b))
    }
    fn joined_or_aspected(&self, b: usize, p: usize) -> bool {
        self.with(b, p) || self.aspects(p, b)
    }
    fn waxing(&self) -> bool {
        self.cx.c.moon_phase < 180.0
    }
    fn benefic(&self, b: usize) -> bool {
        match b {
            5 | 6 => true,
            2 => self.waxing(),
            4 => !(1..=9).any(|m| m != 4 && m != 2 && self.malefic_plain(m) && self.with(4, m)),
            _ => false,
        }
    }
    /// The malefics that do not depend on Mercury's company.
    fn malefic_plain(&self, b: usize) -> bool {
        matches!(b, 1 | 3 | 7 | 8 | 9) || (b == 2 && !self.waxing())
    }
    fn malefic(&self, b: usize) -> bool {
        (1..=9).contains(&b) && !self.benefic(b)
    }
    fn benefics(&self) -> Vec<usize> {
        (1..=7).filter(|&b| self.benefic(b)).collect()
    }
    fn malefics(&self) -> Vec<usize> {
        (1..=9).filter(|&b| self.malefic(b)).collect()
    }
    /// Some benefic aspects body `b`.
    fn benefic_aspect(&self, b: usize) -> bool {
        self.benefics().into_iter().any(|p| self.aspects(p, b))
    }
    fn exalted(&self, b: usize) -> bool {
        self.cx.exalted(b)
    }
    fn debilitated(&self, b: usize) -> bool {
        DEBIL[b] == self.s(b)
    }
    fn own_or_exalt(&self, b: usize) -> bool {
        self.cx.own_or_exalt(b)
    }
    fn strong(&self, b: usize) -> bool {
        self.cx.strong(b)
    }
    /// Debilitated or in an enemy's sign.
    fn weak(&self, b: usize) -> bool {
        let l = self.dispositor(b);
        self.debilitated(b) || (l != b && (NATURAL[b - 1][l - 1] == 4 || matches!(self.cx.compound(b, l), 4 | 5)))
    }
    fn deeply_exalted(&self, b: usize) -> bool {
        let d = (self.cx.c.lons[b] - DEEP_EXALT[b]).rem_euclid(360.0);
        (1..=7).contains(&b) && self.exalted(b) && d.min(360.0 - d) <= 5.0
    }
    fn vaiseshikamsa(&self, b: usize, at_least: u8) -> bool {
        self.cx.c.dasavarga[b] >= at_least
    }
    fn in_kendra(&self, b: usize) -> bool {
        self.cx.house0(b).is_multiple_of(3)
    }
    fn in_kendra_or_trikona(&self, b: usize) -> bool {
        self.cx.kendra_kona(b)
    }
    fn in_dusthana(&self, b: usize) -> bool {
        matches!(self.house(b), 6 | 8 | 12)
    }
    fn movable(sign: usize) -> bool {
        sign.is_multiple_of(3)
    }
    /// Bodies among the seven in house `n` from the lagna.
    fn in_house(&self, n: usize) -> Vec<usize> {
        (1..=7usize).filter(|&b| self.house(b) == n).collect()
    }
    /// The sign of house `n` (1-based) from the lagna.
    fn sign_of(&self, n: usize) -> usize {
        self.cx.h(n - 1)
    }
    /// A navamsa owned by a malefic (the Sun, Mars or Saturn).
    fn cruel_navamsa(&self, b: usize) -> bool {
        matches!(LORDS[self.cx.c.d9[b]], 1 | 3 | 7)
    }
    /// A navamsa owned by a benefic (the Moon, Mercury, Jupiter or Venus).
    fn benefic_navamsa(&self, b: usize) -> bool {
        !self.cruel_navamsa(b)
    }
    fn cruel_d60(&self, b: usize) -> bool {
        CRUEL_SHASHTIAMSAS.contains(&self.cx.c.d60[b])
    }
    /// A sign owned by a natural benefic (the Moon, Mercury, Jupiter, Venus).
    fn benefic_sign(sign: usize) -> bool {
        matches!(LORDS[sign], 2 | 4 | 5 | 6)
    }
    /// Malefics on both sides of body `b`.
    fn hemmed(&self, b: usize) -> bool {
        let side = |d: usize| self.malefics().into_iter().any(|m| self.from(b, m) == d);
        side(2) && side(12)
    }
    /// Directional strength: Mercury and Jupiter in the 1st, the Moon and
    /// Venus in the 4th, Saturn in the 7th, the Sun and Mars in the 10th.
    fn digbala(&self, b: usize) -> bool {
        match b {
            4 | 5 => self.house(b) == 1,
            2 | 6 => self.house(b) == 4,
            7 => self.house(b) == 7,
            1 | 3 => self.house(b) == 10,
            _ => false,
        }
    }
    /// Some malefic aspects or joins body `b`.
    fn malefic_touch(&self, b: usize) -> bool {
        self.malefics().into_iter().any(|m| self.joined_or_aspected(b, m))
    }
    fn benefic_touch(&self, b: usize) -> bool {
        self.benefics().into_iter().any(|p| self.joined_or_aspected(b, p))
    }
    /// Some benefic aspects the sign of house `n`.
    fn benefic_aspects_house(&self, n: usize) -> bool {
        self.benefics().into_iter().any(|p| self.aspects_sign(p, self.sign_of(n)))
    }
    fn malefic_aspects_house(&self, n: usize) -> bool {
        self.malefics().into_iter().any(|p| self.aspects_sign(p, self.sign_of(n)))
    }
    fn add(&mut self, no: &str, group: &'static str, name: &str, def: &str, result: &str, planets: &[usize]) {
        self.cx.push_from(format!("Raman {no}"), group, name, def, result, planets);
    }
}

/// Append Raman's yogas present in the chart.
pub(crate) fn raman(cx: &mut Ctx) {
    let mut r = R { cx };
    general(&mut r);
    body(&mut r);
    dhana(&mut r);
    speech(&mut r);
    restated::restated(&mut r);
    bhavas::bhavas(&mut r);
    raja_arishta::raja(&mut r);
    raja_arishta::arishta(&mut r);
}

fn general(r: &mut R) {
    if (0..4).all(|k| (1..=7usize).any(|b| r.house(b) == k * 3 + 1)) {
        let ps: Vec<usize> = (1..=7usize).filter(|&b| r.in_kendra(b)).collect();
        r.add(
            "8",
            "Other",
            "Chatussagara",
            "All the kendras are occupied by planets",
            "Good reputation, an equal to a ruler, a long and prosperous life, good children and health; his name will travel to the confines of the four oceans",
            &ps,
        );
    }
    if [5, 6, 4, 2].iter().all(|&b| r.in_kendra(b)) {
        r.add(
            "10",
            "Other",
            "Rajalakshana",
            "Jupiter, Venus, Mercury and the Moon in the lagna or in kendras",
            "An attractive appearance, endowed with all the good qualities of high personages",
            &[5, 6, 4, 2],
        );
    }
    // Vanchana Chora Bheethi: three alternative combinations.
    let lagna_malefics: Vec<usize> = r.malefics().into_iter().filter(|&b| r.house(b) == 1).collect();
    let gulika_house = rel(r.cx.lagna(), r.cx.gulika) + 1;
    let gulika_with = |r: &R, b: usize| r.cx.at[b] == r.cx.gulika;
    let kendra_lord_with_gulika = [4, 7, 10].iter().any(|&n| gulika_with(r, r.lord(n)));
    let kona_lord_with_gulika = [5, 9].iter().any(|&n| gulika_with(r, r.lord(n)));
    let l1 = r.lord(1);
    let lagna_lord_afflicted: Vec<usize> = [8, 7, 9].into_iter().filter(|&m| r.with(l1, m)).collect();
    if (!lagna_malefics.is_empty() && matches!(gulika_house, 5 | 9))
        || (kendra_lord_with_gulika && kona_lord_with_gulika)
        || !lagna_lord_afflicted.is_empty()
    {
        r.add(
            "11",
            "Other",
            "Vanchana Chora Bheethi",
            "A malefic in the lagna with Gulika in a trine; or Gulika with lords of kendras and thrikonas; or the lagna lord with Rahu, Saturn or Ketu",
            "Always suspicious of those around him, afraid of being cheated, swindled and robbed",
            &[lagna_malefics, lagna_lord_afflicted, vec![l1]].concat(),
        );
    }
    if matches!(r.from(5, 2), 6 | 8 | 12) {
        r.add(
            "12",
            "Other",
            "Sakata",
            "The Moon in the 12th, 6th or 8th from Jupiter",
            "Loses fortune and may regain it; ordinary and insignificant, suffers poverty, privation and misery; stubborn and hated by relatives",
            &[2, 5],
        );
    }
    // Mahabhagya reads differently for a man and a woman; with no sex
    // recorded, both readings are tried.
    let odd = |s: usize| s.is_multiple_of(2);
    let trio = [r.cx.lagna(), r.s(1), r.s(2)];
    let male = r.cx.c.day_birth && trio.iter().all(|&s| odd(s));
    let female = !r.cx.c.day_birth && trio.iter().all(|&s| !odd(s));
    let sex = r.cx.c.sex;
    if male && sex != Some(Sex::Female) {
        let name = if sex.is_none() { "Mahabhagya (for a man)" } else { "Mahabhagya" };
        r.add(
            "25",
            "Other",
            name,
            "A man born by day with the Sun, the Moon and the lagna in odd signs",
            "Good character, a source of pleasure to others, liberal, generous, famous, a ruler or an equal to him, lives to a good old age",
            &[1, 2],
        );
    }
    if female && sex != Some(Sex::Male) {
        let name = if sex.is_none() { "Mahabhagya (for a woman)" } else { "Mahabhagya" };
        r.add(
            "25",
            "Other",
            name,
            "A woman born by night with the Sun, the Moon and the lagna in even signs",
            "Blessed with long-lived children and wealth, and of good conduct",
            &[1, 2],
        );
    }
    let (l7, l11) = (r.lord(7), r.lord(11));
    if r.house(l7) == 11 && r.with(l7, 2) && r.aspects(l11, l7) {
        r.add(
            "48",
            "Other",
            "Gaja",
            "The lord of the 9th from the 11th (the 7th lord) in the 11th with the Moon, aspected by the 11th lord",
            "Commands cattle, elephants and horses; happy and rich throughout life",
            &[l7, 2, l11],
        );
    }
    let moon_d9_lord = r.navamsa_lord(2);
    if r.exalted(moon_d9_lord) && r.cx.c.day_birth && r.waxing() {
        r.add(
            "66",
            "Other",
            "Garuda",
            "The lord of the Moon's navamsa exalted, born by day with the Moon waxing",
            "Respected by the pious, polished speech, feared by enemies, strong; danger from poison in the 34th year",
            &[2, moon_d9_lord],
        );
    }
    let full = (r.cx.c.moon_phase - 180.0).abs() <= 12.0;
    if full && r.house(2) == 9 && r.with(2, 5) && r.with(2, 6) && r.cx.c.d9[4] == r.cx.c.d9[0] {
        r.add(
            "68",
            "Other",
            "Gola",
            "The Full Moon in the 9th with Jupiter and Venus, and Mercury in the navamsa lagna",
            "Polite, learned, a magistrate or head of a village, long-lived and eating wholesome food",
            &[2, 5, 6, 4],
        );
    }
    let l10 = r.lord(10);
    if r.in_dusthana(l10) {
        r.add(
            "103",
            "Other",
            "Duryoga",
            "The 10th lord in the 6th, 8th or 12th",
            "Does not derive the fruits of his own exertion, looked down on, selfish and intent on deceiving others; lives in a foreign place",
            &[l10],
        );
    }
    let l11 = r.lord(11);
    if r.in_dusthana(l11) {
        r.add(
            "104",
            "Daridra",
            "Daridra",
            "The 11th lord in the 6th, 8th or 12th",
            "Huge debts, very poor, auditory troubles, mean, commits sinful and criminal deeds",
            &[l11],
        );
    }
}

fn body(r: &mut R) {
    let l1 = r.lord(1);
    let in_kendra: Vec<usize> = [l1, 5, 6].into_iter().filter(|&b| r.in_kendra(b)).collect();
    if !in_kendra.is_empty() {
        r.add(
            "108",
            "Body",
            "Sareera Soukhya",
            "The lagna lord, Jupiter or Venus in a kendra",
            "Long life, wealth and political favours",
            &in_kendra,
        );
    }
    if R::movable(r.s(l1)) && r.benefic_aspect(l1) {
        r.add(
            "109",
            "Body",
            "Dehapushti",
            "The lagna lord in a movable sign, aspected by a benefic",
            "Happy, a well-developed body, becomes rich and enjoys life",
            &[l1],
        );
    }
    let with_malefic: Vec<usize> = r.malefics().into_iter().filter(|&m| r.with(l1, m)).collect();
    if !with_malefic.is_empty() || r.house(l1) == 8 {
        r.add(
            "110",
            "Body",
            "Dehakashta",
            "The lagna lord with a malefic or in the 8th",
            "Devoid of bodily comforts",
            &[vec![l1], with_malefic].concat(),
        );
    }
    let dusthana_lords: Vec<usize> =
        [6, 8, 12].into_iter().map(|n| r.lord(n)).filter(|&l| l != l1 && r.with(l1, l)).collect();
    if (r.house(l1) == 1 && !dusthana_lords.is_empty()) || (r.weak(l1) && r.in_kendra_or_trikona(l1)) {
        r.add(
            "111",
            "Body",
            "Rogagrastha",
            "The lagna lord in the lagna with the 6th, 8th or 12th lord; or a weak lagna lord in a kendra or trikona",
            "A weak constitution, sickly",
            &[vec![l1], dusthana_lords].concat(),
        );
    }
    if DRY_SIGNS.contains(&r.s(l1)) || DRY_PLANETS.contains(&r.dispositor(l1)) {
        r.add(
            "112",
            "Body",
            "Krisanga",
            "The lagna lord in a dry sign or a sign owned by a dry planet",
            "An emaciated or lean body, bodily pains",
            &[l1],
        );
    }
    let lagna_malefics: Vec<usize> = r.malefics().into_iter().filter(|&b| r.house(b) == 1).collect();
    if DRY_PLANETS.contains(&LORDS[r.cx.c.d9[0]]) && !lagna_malefics.is_empty() {
        r.add(
            "113",
            "Body",
            "Krisanga",
            "The navamsa lagna owned by a dry planet, with malefics in the lagna",
            "An emaciated or lean body, bodily pains",
            &lagna_malefics,
        );
    }
    let nl = r.navamsa_lord(l1);
    if WATERY_SIGNS.contains(&r.s(l1)) && WATERY_SIGNS.contains(&r.s(nl)) {
        r.add(
            "114",
            "Body",
            "Dehasthoulya",
            "The lagna lord and the lord of its navamsa in watery signs",
            "A stout, corpulent body",
            &[l1, nl],
        );
    }
    if r.house(5) == 1 || (WATERY_SIGNS.contains(&r.s(5)) && r.aspects_sign(5, r.cx.lagna())) {
        r.add(
            "115",
            "Body",
            "Dehasthoulya",
            "Jupiter in the lagna, or aspecting it from a watery sign",
            "A stout, corpulent body",
            &[5],
        );
    }
    let lagna_benefics: Vec<usize> = r.benefics().into_iter().filter(|&b| r.house(b) == 1).collect();
    if (WATERY_SIGNS.contains(&r.cx.lagna()) && !lagna_benefics.is_empty()) || WATERY_PLANETS.contains(&l1) {
        r.add(
            "116",
            "Body",
            "Dehasthoulya",
            "A watery lagna with benefics in it, or a watery planet (Moon, Venus) as lagna lord",
            "A stout, corpulent body",
            &[vec![l1], lagna_benefics].concat(),
        );
    }
    let disp = r.dispositor(l1);
    if R::movable(r.s(l1)) || R::movable(r.s(disp)) {
        r.add(
            "117",
            "Body",
            "Sada Sanchara",
            "The lagna lord, or the lord of the sign it occupies, in a movable sign",
            "Almost always a wanderer",
            &[l1, disp],
        );
    }
}

fn dhana(r: &mut R) {
    let (l1, l2, l11) = (r.lord(1), r.lord(2), r.lord(11));
    if r.house(l1) == 2 && r.house(l2) == 11 && r.house(l11) == 1 {
        r.add(
            "129",
            "Dhana",
            "Bahudravyarjana",
            "The lagna lord in the 2nd, the 2nd lord in the 11th and the 11th lord in the lagna",
            "Earns a lot of money and amasses a good fortune",
            &[l1, l2, l11],
        );
    }
    const SWAVEERYA: &str = "Earns money by his own efforts and exertions";
    if r.strong(l1) && r.in_kendra(l1) && r.with(l1, 5) && r.vaiseshikamsa(l2, 2) {
        r.add(
            "130",
            "Dhana",
            "Swaveeryaddhana",
            "A strong lagna lord in a kendra with Jupiter, and the 2nd lord in Vaiseshikamsa",
            SWAVEERYA,
            &[l1, 5, l2],
        );
    }
    let x = r.dispositor(r.navamsa_lord(l1));
    if r.strong(x) && (matches!(r.from(l2, x), 1 | 4 | 5 | 7 | 9 | 10) || r.own_or_exalt(x)) {
        r.add(
            "131",
            "Dhana",
            "Swaveeryaddhana",
            "The lord of the sign holding the lagna lord's navamsa lord is strong, and in a kendra or trikona from the 2nd lord or in own or exaltation sign",
            SWAVEERYA,
            &[x],
        );
    }
    let exalted_mate = (1..=7).any(|b| r.with(l2, b) && r.exalted(b));
    if matches!(r.from(l1, l2), 1 | 4 | 5 | 7 | 9 | 10)
        || (r.benefic(l2) && (r.deeply_exalted(l2) || exalted_mate))
    {
        r.add(
            "132",
            "Dhana",
            "Swaveeryaddhana",
            "The 2nd lord in a kendra or trikona from the lagna lord; or a benefic 2nd lord deeply exalted or with an exalted planet",
            SWAVEERYA,
            &[l2],
        );
    }
    let benefic_aspect_on_2nd = r.benefic_aspect(l2);
    if r.strong(l2) && r.with(l2, l1) && r.with(l2, l11) && r.in_kendra_or_trikona(l2) && benefic_aspect_on_2nd {
        r.add(
            "133",
            "Dhana",
            "Madhya Vayasi Dhana",
            "A strong 2nd lord with the lagna and 11th lords in a kendra or trikona, aspected by benefics",
            "Acquires money by self-effort towards the middle of life",
            &[l2, l1, l11],
        );
    }
    let natural_benefic_with = [4, 5, 6, 2].into_iter().any(|b| b != l1 && b != l2 && r.with(l1, b));
    let owner = r.dispositor(l1);
    if r.with(l1, l2) && natural_benefic_with && r.house(owner) == 1 && r.strong(owner) {
        r.add(
            "134",
            "Dhana",
            "Anthya Vayasi Dhana",
            "The lord of the sign holding the 2nd and lagna lords with a natural benefic is strong in the lagna",
            "Acquires finance through various means towards the last part of life",
            &[l1, l2, owner],
        );
    }
    let l10 = r.lord(10);
    let nl1 = r.navamsa_lord(l1);
    if r.with(l2, l10) && r.in_kendra(l2) && (r.aspects(nl1, l2) || r.with(nl1, l2)) {
        r.add(
            "135",
            "Dhana",
            "Balya Dhana",
            "The 2nd and 10th lords together in a kendra, aspected by the lord of the lagna lord's navamsa",
            "Acquires immense riches in the early part of life",
            &[l2, l10, nl1],
        );
    }
    const BHRATRU: &str = "Gets money through brothers and relatives";
    if r.house(l1) == 3 && r.house(l2) == 3 && r.benefic_aspect(l1) {
        r.add(
            "136",
            "Dhana",
            "Bhratrumooladdhanaprapti",
            "The lagna and 2nd lords in the 3rd, aspected by benefics",
            BHRATRU,
            &[l1, l2],
        );
    }
    let l3 = r.lord(3);
    if r.house(l3) == 2 && r.with(l3, 5) && r.joined_or_aspected(l3, l1) && r.vaiseshikamsa(l1, 2) {
        r.add(
            "137",
            "Dhana",
            "Bhratrumooladdhanaprapti",
            "The 3rd lord in the 2nd with Jupiter, joined or aspected by the lagna lord in Vaiseshikamsa",
            BHRATRU,
            &[l3, 5, l1],
        );
    }
    let l4 = r.lord(4);
    if l4 != l2 && r.joined_or_aspected(l2, l4) {
        r.add(
            "138",
            "Dhana",
            "Matrumooladdhana",
            "The 2nd lord joined or aspected by the 4th lord",
            "Earns money with the help of the mother",
            &[l2, l4],
        );
    }
    let l5 = r.lord(5);
    if r.strong(l2) && (r.with(l2, l5) || r.with(l2, 5)) && r.vaiseshikamsa(l1, 2) {
        r.add(
            "139",
            "Dhana",
            "Putramooladdhana",
            "A strong 2nd lord with the 5th lord or Jupiter, and the lagna lord in Vaiseshikamsa",
            "Gets wealth through his sons",
            &[l2, l5, l1],
        );
    }
    let l6 = r.lord(6);
    if r.strong(l2) && (r.with(l2, l6) || r.with(l2, 3)) && r.strong(l1) && r.vaiseshikamsa(l1, 2) {
        r.add(
            "140",
            "Dhana",
            "Satrumooladdhana",
            "A strong 2nd lord with the 6th lord or Mars, and a strong lagna lord in Vaiseshikamsa",
            "Earns money through his enemies",
            &[l2, l6, l1],
        );
    }
    let l7 = r.lord(7);
    if r.strong(l2) && r.joined_or_aspected(l2, l7) && r.joined_or_aspected(l2, 6) && r.strong(l1) {
        r.add(
            "141",
            "Dhana",
            "Kalatramooladdhana",
            "A strong 2nd lord joined or aspected by the 7th lord and Venus, with a strong lagna lord",
            "Earns money through the wife",
            &[l2, l7, 6],
        );
    }
    let in_second = r.in_house(2);
    let wealthy = |r: &R, b: usize| r.strong(b) || r.own_or_exalt(b);
    if in_second.len() >= 2 && wealthy(r, l2) && wealthy(r, 5) {
        r.add(
            "142",
            "Dhana",
            "Amaranantha Dhana",
            "Several planets in the 2nd, with the wealth-giving planets (the 2nd lord and Jupiter) strong",
            "Enjoys wealth throughout life",
            &[in_second, vec![l2, 5]].concat(),
        );
    }
    if l1 != l2 && owns(l1, r.s(l2)) && owns(l2, r.s(l1)) {
        r.add(
            "143",
            "Dhana",
            "Ayatnadhanalabha",
            "The lagna and 2nd lords exchange signs",
            "Earns wealth without much effort",
            &[l1, l2],
        );
    }
}

fn speech(r: &mut R) {
    const VAGMI: &str = "An eloquent and skilled speaker";
    let l2 = r.lord(2);
    let benefic_mate = r.benefics().into_iter().any(|b| r.with(l2, b));
    if (benefic_mate && r.in_kendra_or_trikona(l2)) || (r.exalted(l2) && r.with(l2, 5)) {
        r.add(
            "154",
            "Speech",
            "Yukthi Samanwithavagmi",
            "The 2nd lord with a benefic in a kendra or trikona, or exalted and with Jupiter",
            VAGMI,
            &[l2],
        );
    }
    let throne = [5, 6].into_iter().find(|&b| r.vaiseshikamsa(b, 5));
    if r.in_kendra(l2) && r.deeply_exalted(l2) && r.vaiseshikamsa(l2, 6) {
        if let Some(b) = throne {
            r.add(
                "155",
                "Speech",
                "Yukthi Samanwithavagmi",
                "The lord of speech (the 2nd lord) deeply exalted in a kendra in Parvatamsa, with Jupiter or Venus in Simhasanamsa",
                VAGMI,
                &[l2, b],
            );
        }
    }
    let sun_d9_lord = r.navamsa_lord(1);
    if r.vaiseshikamsa(sun_d9_lord, 2) && r.house(sun_d9_lord) == 2 {
        r.add(
            "156",
            "Speech",
            "Parihasaka",
            "The lord of the Sun's navamsa in Vaiseshikamsa and in the 2nd",
            "A humorous and witty speaker",
            &[sun_d9_lord],
        );
    }
    let malefic_kendra = r.malefics().into_iter().any(|b| r.in_kendra(b));
    let malefic_kona = r.malefics().into_iter().any(|b| matches!(r.house(b), 5 | 9));
    if [7, 3].contains(&r.dispositor(l2)) && malefic_kendra && malefic_kona {
        r.add(
            "157",
            "Speech",
            "Asatyavadi",
            "The 2nd lord in a sign of Saturn or Mars, with malefics in kendras and trikonas",
            "A liar",
            &[l2],
        );
    }
    let malefic_mates: Vec<usize> = r.malefics().into_iter().filter(|&m| r.with(l2, m)).collect();
    let sun_mandi_2nd = r.house(1) == 2 && rel(r.cx.lagna(), r.cx.mandi) == 1;
    if (r.house(l2) == 10 && !malefic_mates.is_empty()) || sun_mandi_2nd {
        r.add(
            "158",
            "Speech",
            "Jada",
            "The 2nd lord in the 10th with malefics, or the Sun and Maandi in the 2nd",
            "Nervous in public assemblies",
            &[vec![l2], malefic_mates].concat(),
        );
    }
}

#[cfg(test)]
mod tests {
    use crate::yogas::{yogas, Sex, YogaChart};

    /// A chart from D1 signs (lagna, Sun..Ketu); vargas copy the rasi.
    fn chart(d1: [usize; 10]) -> YogaChart {
        YogaChart {
            d1,
            d9: d1,
            d2: d1,
            d3: d1,
            d12: d1,
            d30: d1,
            lagna_degree: 10.0,
            arudha_lagna: d1[0],
            a9: 0,
            hora_lagna: d1[0],
            ghati_lagna: d1[0],
            ak: 1,
            amk: 2,
            pik: Some(3),
            pk: Some(4),
            lons: d1.map(|x| x as f64 * 30.0 + 10.0),
            sex: None,
            day_birth: true,
            moon_phase: 90.0,
            gulika: 11,
            mandi: 11,
            dasavarga: [0; 10],
            d60: [3; 10],
            combust: [false; 10],
            retro: [false; 10],
            chalit: None,
            a12: d1[0],
        }
    }
    /// Raman's yogas in the chart as (name, source).
    fn raman(c: &YogaChart) -> Vec<(String, String)> {
        yogas(c).into_iter().filter(|y| y.source.starts_with("Raman")).map(|y| (y.name, y.source)).collect()
    }
    fn has(c: &YogaChart, name: &str) -> bool {
        raman(c).iter().any(|(n, _)| n == name)
    }

    #[test]
    fn kendra_yogas_are_numbered_from_the_book() {
        // Aries lagna; Moon 1st, Jupiter 4th, Venus 7th, Mercury and Sun 10th.
        let c = chart([0, 9, 0, 1, 9, 3, 6, 4, 2, 8]);
        let found = raman(&c);
        assert!(found.contains(&("Chatussagara".into(), "Raman 8".into())));
        assert!(found.contains(&("Rajalakshana".into(), "Raman 10".into())));
        // Mercury leaves the kendras: no Rajalakshana.
        let c = chart([0, 9, 0, 1, 10, 3, 6, 4, 2, 8]);
        assert!(!has(&c, "Rajalakshana"));
    }

    #[test]
    fn mahabhagya_follows_the_recorded_sex() {
        // Aries lagna, Sun in Leo, Moon in Sagittarius: all odd, born by day.
        let mut c = chart([0, 4, 8, 1, 4, 3, 6, 4, 2, 8]);
        assert!(has(&c, "Mahabhagya (for a man)"));
        c.sex = Some(Sex::Male);
        assert!(has(&c, "Mahabhagya"));
        c.sex = Some(Sex::Female);
        assert!(!raman(&c).iter().any(|(n, _)| n.starts_with("Mahabhagya")));
        // A woman needs a night birth with all three in even signs.
        let mut c = chart([1, 5, 9, 1, 4, 3, 6, 4, 2, 8]);
        c.day_birth = false;
        assert!(has(&c, "Mahabhagya (for a woman)"));
    }

    #[test]
    fn sakata_and_gaja() {
        // Moon in Virgo, the 6th from Jupiter in Aries.
        let c = chart([0, 9, 5, 1, 9, 0, 6, 4, 2, 8]);
        assert!(has(&c, "Sakata"));
        // Aries lagna: 7th lord Venus in the 11th (Aquarius) with the Moon;
        // the 11th lord Saturn aspects it from Sagittarius (its 3rd).
        let c = chart([0, 9, 10, 1, 9, 3, 10, 8, 2, 8]);
        assert!(has(&c, "Gaja"));
    }

    #[test]
    fn wealth_from_lord_placements() {
        // Aries lagna: Mars (1st) in the 2nd, Venus (2nd) in the 11th, Saturn
        // (11th) in the lagna.
        let c = chart([0, 4, 4, 1, 4, 4, 10, 0, 2, 8]);
        assert!(has(&c, "Bahudravyarjana"));
        // Mars and Venus exchange Aries and Taurus.
        let c = chart([0, 4, 4, 1, 4, 4, 0, 4, 2, 8]);
        assert!(has(&c, "Ayatnadhanalabha"));
    }

    #[test]
    fn poverty_and_misfortune_by_dusthana_lords() {
        // Aries lagna: Saturn (10th and 11th lord) in Virgo, the 6th.
        let c = chart([0, 4, 4, 1, 4, 4, 0, 5, 2, 8]);
        assert!(has(&c, "Duryoga"));
        assert!(has(&c, "Daridra"));
    }

    #[test]
    fn a_waning_moon_is_a_malefic_for_raman() {
        // Taurus lagna: Venus (lagna lord) with the Moon in Leo.
        let mut c = chart([1, 0, 4, 0, 0, 0, 4, 0, 2, 8]);
        assert!(!has(&c, "Dehakashta"));
        c.moon_phase = 270.0;
        assert!(has(&c, "Dehakashta"));
    }

    #[test]
    fn jada_reads_maandi() {
        // Aries lagna with the Sun in Taurus; Maandi joins it.
        let mut c = chart([0, 1, 4, 0, 4, 4, 0, 4, 2, 8]);
        assert!(!has(&c, "Jada"));
        c.mandi = 1;
        assert!(has(&c, "Jada"));
    }
    /// (source, differs_from) of each yoga named `name`.
    fn versions(c: &YogaChart, name: &str) -> Vec<(String, Option<&'static str>)> {
        yogas(c).into_iter().filter(|y| y.name == name).map(|y| (y.source, y.differs_from)).collect()
    }

    #[test]
    fn kemadruma_by_raman_is_also_cancelled_from_the_moon() {
        // Aries lagna, Moon in Taurus with nothing beside it and the lagna's
        // kendras empty; Jupiter, the Sun and Mercury in Leo, a kendra from the
        // Moon, cancel Raman's Kemadruma but not JHora's.
        let c = chart([0, 4, 1, 5, 4, 4, 5, 8, 10, 4]);
        assert_eq!(versions(&c, "Kemadruma"), vec![("JHora".to_string(), None)]);
        // Move them to Virgo, out of the Moon's kendras: both readings hold.
        let c = chart([0, 5, 1, 5, 5, 5, 5, 8, 10, 4]);
        assert_eq!(
            versions(&c, "Kemadruma"),
            vec![("JHora".to_string(), None), ("Raman 5".to_string(), Some("Kemadruma"))]
        );
    }

    #[test]
    fn budha_aditya_by_raman_wants_mercury_clear_of_the_sun() {
        let mut c = chart([0, 4, 1, 5, 4, 4, 5, 8, 10, 4]);
        c.lons[1] = 125.0;
        c.lons[4] = 130.0;
        assert!(!versions(&c, "Budha-Aditya").iter().any(|(s, _)| s.starts_with("Raman")));
        c.lons[4] = 140.0;
        assert!(versions(&c, "Budha-Aditya").contains(&("Raman 24".to_string(), Some("Nipuna (Budha-Aditya)"))));
    }

    #[test]
    fn lakshmi_by_raman_allows_a_trikona() {
        // Aries lagna: Jupiter (9th lord) in own Sagittarius, the 9th; Mars
        // (lagna lord) strong in its own sign.
        let c = chart([0, 4, 4, 0, 4, 8, 4, 4, 2, 8]);
        let v = versions(&c, "Lakshmi");
        assert!(v.contains(&("Raman 27".to_string(), Some("Lakshmi"))));
        assert!(!v.iter().any(|(s, _)| s == "JHora"), "JHora wants a kendra");
    }

    #[test]
    fn dhana_by_the_fifth_sign_differs_from_jhora() {
        // Capricorn lagna: Venus in Taurus (the 5th), Saturn in Scorpio (11th).
        let c = chart([9, 0, 0, 0, 0, 0, 1, 7, 2, 8]);
        let v = versions(&c, "Dhana");
        assert_eq!(v, vec![("Raman 118".to_string(), Some("Dhana"))]);
    }

    #[test]
    fn matsya_takes_malefics_in_the_lagna_and_ninth() {
        // Aries lagna: Mars in the lagna, Saturn in the 9th, the Sun and
        // Jupiter in the 5th, a waning Moon in the 4th, Rahu in the 8th.
        let mut c = chart([0, 4, 3, 0, 6, 4, 6, 8, 7, 1]);
        c.moon_phase = 300.0;
        assert!(versions(&c, "Matsya").contains(&("Raman 53".to_string(), Some("Matsya"))));
        // With the Moon waxing the 4th holds no malefic.
        c.moon_phase = 60.0;
        assert!(!versions(&c, "Matsya").iter().any(|(s, _)| s.starts_with("Raman")));
    }

    #[test]
    fn only_restated_yogas_name_a_jhora_counterpart() {
        let c = chart([0, 9, 0, 1, 9, 3, 6, 4, 2, 8]);
        for y in yogas(&c) {
            if y.source == "JHora" {
                assert!(y.differs_from.is_none(), "{y:?}");
            }
        }
    }
    #[test]
    fn shashtiamsas_run_forward_in_odd_signs_and_back_in_even() {
        use super::{shashtiamsa, SHASHTIAMSAS};
        assert_eq!(shashtiamsa(0.1), 1);
        assert_eq!(shashtiamsa(0.6), 2);
        assert_eq!(shashtiamsa(29.9), 60);
        assert_eq!(shashtiamsa(30.1), 60, "Taurus starts at the last");
        assert_eq!(shashtiamsa(59.9), 1);
        assert_eq!(SHASHTIAMSAS[shashtiamsa(5.7) as usize - 1], "Pureeshaka");
    }

    #[test]
    fn raja_yogas_of_dignity_and_neechabhanga() {
        // Aries lagna: Mars in Aries, Jupiter exalted in Cancer, Saturn exalted
        // in Libra, all in kendras.
        let c = chart([0, 1, 1, 0, 1, 3, 1, 6, 2, 8]);
        assert!(raman(&c).contains(&("Raja".into(), "Raman 245".into())));
        // The Sun debilitated in Libra with Venus, its sign lord, in Cancer, a
        // kendra.
        let c = chart([0, 6, 1, 1, 1, 1, 3, 1, 2, 8]);
        assert!(has(&c, "Neechabhanga Raja"));
    }

    #[test]
    fn arishta_yogas_by_placement() {
        // Aries lagna: Jupiter in the lagna, Saturn in the 7th, the Moon with it.
        let c = chart([0, 4, 6, 4, 4, 0, 4, 6, 2, 8]);
        assert!(has(&c, "Vatharoga"));
        assert!(has(&c, "Nishturabhashi"));
        // The arudha lagna's and the 12th arudha's lords together.
        let mut c = chart([0, 4, 6, 4, 4, 0, 3, 6, 2, 8]);
        c.arudha_lagna = 4; // Leo: the Sun
        c.a12 = 1; // Taurus: Venus
        assert!(!has(&c, "Rajabhrashta"));
        c.d1[6] = 4; // Venus joins the Sun in Leo
        assert!(has(&c, "Rajabhrashta"));
    }

    #[test]
    fn every_check_holds_up_on_arbitrary_charts() {
        // A small LCG: charts across all signs, navamsas, shashtiamsas and
        // phases, checking every yoga is fully described and nothing panics.
        let mut x: u64 = 0x2545_F491_4F6C_DD1D;
        let mut next = |m: u64| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((x >> 33) % m) as usize
        };
        for _ in 0..5000 {
            let mut d1 = [0usize; 10];
            for s in d1.iter_mut().take(9) {
                *s = next(12);
            }
            d1[9] = (d1[8] + 6) % 12;
            let mut c = chart(d1);
            for b in 0..10 {
                c.d9[b] = next(12);
                c.d60[b] = next(60) as u8 + 1;
                c.dasavarga[b] = next(11) as u8;
                c.lons[b] = c.d1[b] as f64 * 30.0 + next(30) as f64;
                c.combust[b] = next(4) == 0;
                c.retro[b] = next(4) == 0;
            }
            c.moon_phase = next(360) as f64;
            c.day_birth = next(2) == 0;
            c.gulika = next(12);
            c.mandi = next(12);
            c.arudha_lagna = next(12);
            c.a12 = next(12);
            c.sex = [None, Some(Sex::Male), Some(Sex::Female)][next(3)];
            for y in yogas(&c) {
                assert!(!y.name.is_empty() && !y.definition.is_empty() && !y.result.is_empty(), "{y:?}");
            }
        }
    }
}
