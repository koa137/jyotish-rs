//! Conditional nakshatra dasha applicability and strength — PVR Narasimha
//! Rao's "Unified Nakshatra Dasa Approach" (2014), as a scoring heuristic.
//!
//! Parasara's condition for each of the nine conditional dashas is treated as
//! *necessary but not sufficient*: a conditional dasha overrides Vimshottari
//! only when its **controlling planet** is also strong. Each condition is
//! tested on whichever chart is passed in (D1 or a varga treated as a rasi
//! chart, with its own D9/D12 for the navamsa and dwadasamsa tests), and each
//! controlling planet gets a strength score built from labelled factors so the
//! reasoning stays visible. The scores are a judgement aid, not a verdict.
//!
//! The same module rates the three possible dasha seeds (Moon, lagna, Sun).

use crate::angle::normalize_degrees;
use crate::aspect::drishti_percent;
use crate::compare::bhava_chalit;
use crate::dasha::{
    DashaScheme, ASHTOTTARI, CHATURASHITI_SAMA, DWADASOTTARI, DWISAPTATI_SAMA, PANCHOTTARI, SHASHTIHAYANI,
    SHATABDIKA, SHATTRIMSA_SAMA, SHODASOTTARI, VIMSHOTTARI,
};
use crate::details::{pushkara_bhaga_with, pushkara_vargottama, pushkaramsa};
use crate::dignity::{dignity, is_combust, Dignity};
use crate::friendship::{compound_relationship, Relationship};
use crate::graha::Graha;
use crate::rashi::Rashi;
use crate::varga::{varga_position, Varga};

/// A controlling planet scoring at least this much is "strong" enough for its
/// dasha to override Vimshottari (a clean friend's sign scores exactly this).
pub const STRONG_THRESHOLD: f64 = 2.0;

/// How house-based conditions (lord in a house, Rahu from the lagna lord) are
/// reckoned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HouseRule {
    /// Met if it holds by whole-sign houses or by the equal bhava chalit.
    Either,
    /// Whole-sign houses only.
    Sign,
    /// Equal bhava chalit only (lagna at the middle of the 1st house).
    Chalit,
    /// Rao's practice in his examples: by sign, but not when the degrees put the
    /// graha clearly (more than [`RAO_TOLERANCE`]) into another house.
    Rao,
}

/// How far past an equal-bhava cusp Rao still lets a sign placement count.
pub const RAO_TOLERANCE: f64 = 2.5;

/// Whether `test` holds for the equal-bhava house (1-based) of a point `d`
/// degrees past the reference, or of one within [`RAO_TOLERANCE`] of it.
fn near_bhava(d: f64, test: impl Fn(usize) -> bool) -> bool {
    [0.0, RAO_TOLERANCE, -RAO_TOLERANCE]
        .iter()
        .any(|&t| test((normalize_degrees(d + t + 15.0) / 30.0) as usize % 12 + 1))
}

/// The chart being assessed: the lagna and the nine grahas (in
/// [`Graha::ALL`] order) as sign-frame longitudes of one chart — the rasi or
/// a varga. `retrograde` comes from the rasi chart.
#[derive(Debug, Clone, Copy)]
pub struct ChartPoints {
    pub lagna: f64,
    pub grahas: [f64; 9],
    pub retrograde: [bool; 9],
    /// Each graha's chalit house (0 = the first) from the lagna by the chosen
    /// bhava method; `None` for equal bhavas with the lagna mid-house.
    pub chalit: Option<[usize; 9]>,
    /// Pushkara bhagas by C.S. Patel's table instead of Jataka Parijata's.
    pub pushkara_patel: bool,
}

/// One labelled contribution to a strength score.
#[derive(Debug, Clone, PartialEq)]
pub struct Factor {
    pub label: String,
    pub weight: f64,
}

/// The verdict for one conditional dasha.
#[derive(Debug, Clone)]
pub struct ConditionalCheck {
    pub scheme: &'static DashaScheme,
    /// Rao's controlling planet for this dasha.
    pub controller: Graha,
    /// Whether Parasara's condition is met.
    pub applies: bool,
    /// What the condition test found, in words.
    pub reason: String,
    /// Sum of `factors`.
    pub strength: f64,
    pub factors: Vec<Factor>,
}

/// A candidate dasha seed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeedPoint {
    Moon,
    Lagna,
    Sun,
}

/// A seed candidate's rating.
#[derive(Debug, Clone)]
pub struct SeedCheck {
    pub seed: SeedPoint,
    pub score: f64,
    pub factors: Vec<Factor>,
}

/// The full assessment for one chart.
#[derive(Debug, Clone)]
pub struct ConditionalAssessment {
    /// The nine conditional dashas, in Rao's table order.
    pub checks: Vec<ConditionalCheck>,
    /// The applicable dasha with the strongest controller at or above
    /// [`STRONG_THRESHOLD`], else Vimshottari.
    pub recommended: &'static DashaScheme,
    /// Moon, lagna and Sun, in that order.
    pub seeds: Vec<SeedCheck>,
    pub recommended_seed: SeedPoint,
}

/// Rao's dashas and controlling planets, in the order of his table.
const CONTROLLERS: [(&DashaScheme, Graha); 9] = [
    (&SHODASOTTARI, Graha::Jupiter),
    (&DWADASOTTARI, Graha::Ketu),
    (&ASHTOTTARI, Graha::Mars),
    (&PANCHOTTARI, Graha::Venus),
    (&SHATABDIKA, Graha::Sun),
    (&CHATURASHITI_SAMA, Graha::Saturn),
    (&DWISAPTATI_SAMA, Graha::Rahu),
    (&SHASHTIHAYANI, Graha::Moon),
    (&SHATTRIMSA_SAMA, Graha::Mercury),
];

/// Exaltation sign and deep-exaltation longitude for Sun..Saturn.
const EXALTATION: [(usize, f64); 7] =
    [(0, 10.0), (1, 33.0), (9, 298.0), (5, 165.0), (3, 95.0), (11, 357.0), (6, 200.0)];

/// Marana karaka sthana houses (Mercury in both the 4th and the 7th).
const MKS: [&[usize]; 9] = [&[12], &[8], &[7], &[4, 7], &[3], &[6], &[1], &[9], &[4]];

const KENDRA_TRIKONA: [usize; 6] = [1, 4, 5, 7, 9, 10];

fn sign_of(lon: f64) -> usize {
    (normalize_degrees(lon) / 30.0) as usize % 12
}

/// House of `lon` counted whole-sign from `from` (1-based).
fn sign_house(from: f64, lon: f64) -> usize {
    (sign_of(lon) + 12 - sign_of(from)) % 12 + 1
}

/// Separation of two longitudes, `[0, 180]`.
fn separation(a: f64, b: f64) -> f64 {
    let d = normalize_degrees(a - b);
    d.min(360.0 - d)
}

/// The Moon's distance from the Sun on the bright side: 0 at new, 180 at full.
fn brightness(moon: f64, sun: f64) -> f64 {
    separation(moon, sun)
}

/// In the gandanta zone: the last 3°20′ of a water sign or the first 3°20′ of
/// a fire sign.
fn in_gandanta(lon: f64) -> bool {
    let s = sign_of(lon);
    let d = normalize_degrees(lon) - 30.0 * s as f64;
    (s % 4 == 3 && d > 30.0 - 10.0 / 3.0) || (s.is_multiple_of(4) && d < 10.0 / 3.0)
}

/// Within 1° of a water–fire junction.
fn deep_gandanta(lon: f64) -> bool {
    [0.0, 120.0, 240.0].iter().any(|&j| separation(lon, j) < 1.0)
}

/// The penalty for a graha near a sign boundary. Within 1° of either edge it
/// is too weak to count; within 2° it is clearly weakened. Gandanta (scored at
/// `gandanta`) stands in when it is the larger penalty, so the two never stack.
/// A Pushkara vargottama placement cancels the edge weakness (not gandanta,
/// which it never coincides with).
fn edge_factor(lon: f64, gandanta: f64) -> Option<Factor> {
    let deg = normalize_degrees(lon) % 30.0;
    let edge = deg.min(30.0 - deg);
    let band = if pushkara_vargottama(lon) {
        None
    } else if edge < 1.0 {
        Some(factor("Within 1° of the sign's edge", -5.0))
    } else if edge < 2.0 {
        Some(factor("Within 2° of the sign's edge", -0.5))
    } else {
        None
    };
    let g = in_gandanta(lon).then(|| factor("In gandanta", gandanta));
    match (band, g) {
        (Some(b), Some(g)) => Some(if b.weight < g.weight { b } else { g }),
        (b, g) => b.or(g),
    }
}

/// Weights for the Pushkara placements (not in Rao's paper). The bhaga counts
/// most, then a vargottama Pushkara navamsa (which also cancels the sign-edge
/// weakness, see [`edge_factor`]), then any other Pushkara navamsa. A point
/// counts once, at its strongest.
const PUSHKARA_BHAGA_WEIGHT: f64 = 3.0;
const PUSHKARA_VARGOTTAMA_WEIGHT: f64 = 2.0;
const PUSHKARA_NAVAMSA_WEIGHT: f64 = 1.0;

/// The Pushkara strength of a point, if it is in a Pushkara spot.
fn pushkara_factor(lon: f64, patel: bool) -> Option<Factor> {
    if pushkara_bhaga_with(lon, patel).1 {
        Some(factor("Pushkara bhaga", PUSHKARA_BHAGA_WEIGHT))
    } else if pushkara_vargottama(lon) {
        let deg = normalize_degrees(lon) % 30.0;
        let label = if deg.min(30.0 - deg) < 2.0 {
            "Pushkara vargottama (cancels the sign-edge weakness)"
        } else {
            "Pushkara vargottama"
        };
        Some(factor(label, PUSHKARA_VARGOTTAMA_WEIGHT))
    } else if pushkaramsa(lon) {
        Some(factor("Pushkara navamsa", PUSHKARA_NAVAMSA_WEIGHT))
    } else {
        None
    }
}

struct Chart<'a> {
    p: &'a ChartPoints,
    signs: [usize; 9],
    rule: HouseRule,
}

impl Chart<'_> {
    fn lon(&self, g: Graha) -> f64 {
        self.p.grahas[g.index()]
    }

    fn ws(&self, lon: f64) -> usize {
        sign_house(self.p.lagna, lon)
    }

    /// A graha's chalit house (1-based): the given one for that graha's
    /// longitude, else equal bhavas from the lagna's middle.
    fn chalit(&self, lon: f64) -> usize {
        if let (Some(h), Some(g)) = (self.p.chalit, self.p.grahas.iter().position(|&x| x == lon)) {
            return h[g] + 1;
        }
        bhava_chalit(lon, self.p.lagna) + 1
    }

    /// Whether `test` holds for the graha's house under the house rule.
    fn house_holds(&self, lon: f64, test: impl Fn(usize) -> bool) -> bool {
        match self.rule {
            HouseRule::Sign => test(self.ws(lon)),
            HouseRule::Chalit => test(self.chalit(lon)),
            HouseRule::Either => test(self.ws(lon)) || test(self.chalit(lon)),
            HouseRule::Rao => test(self.ws(lon)) && near_bhava(lon - self.p.lagna, &test),
        }
    }

    /// [`Self::house_holds`] counted from another point (the Moon or the
    /// Sun): whole signs from its sign, or equal houses with it at the middle
    /// of the 1st. From the lagna it is `house_holds` itself.
    fn house_holds_from(&self, from: f64, lon: f64, test: impl Fn(usize) -> bool) -> bool {
        if from == self.p.lagna {
            return self.house_holds(lon, test);
        }
        let (ws, chalit) = (sign_house(from, lon), bhava_chalit(lon, from) + 1);
        match self.rule {
            HouseRule::Sign => test(ws),
            HouseRule::Chalit => test(chalit),
            HouseRule::Either => test(ws) || test(chalit),
            HouseRule::Rao => test(ws) && near_bhava(lon - from, &test),
        }
    }

    /// "WS-H4 / ch-H5" style label for a graha's houses.
    fn houses_label(&self, lon: f64) -> String {
        let (w, c) = (self.ws(lon), self.chalit(lon));
        if w == c {
            format!("H{w}")
        } else {
            format!("H{w} by sign, H{c} by chalit")
        }
    }

    /// The lords of house `h` (1-based), with the node co-lords of Scorpio
    /// (Ketu) and Aquarius (Rahu).
    fn lords_of(&self, h: usize) -> Vec<Graha> {
        let sign = (sign_of(self.p.lagna) + h - 1) % 12;
        let mut lords = vec![Rashi::ALL[sign].lord()];
        match sign {
            7 => lords.push(Graha::Ketu),
            10 => lords.push(Graha::Rahu),
            _ => {}
        }
        lords
    }

    /// Classical lord of the house a longitude falls in by chalit.
    fn chalit_house_lord(&self, lon: f64) -> Graha {
        Rashi::ALL[(sign_of(self.p.lagna) + self.chalit(lon) - 1) % 12].lord()
    }

    fn aspect(&self, from: Graha, to: Graha) -> u8 {
        drishti_percent(normalize_degrees(self.lon(to) - self.lon(from)), from)
    }

    /// Rasi parivartana: each sits in a sign the other owns.
    fn sign_exchange(&self, a: Graha, b: Graha) -> bool {
        a != b && Rashi::ALL[self.signs[a.index()]].lord() == b && Rashi::ALL[self.signs[b.index()]].lord() == a
    }

    fn conjunct(&self, a: Graha, b: Graha) -> bool {
        a != b && self.signs[a.index()] == self.signs[b.index()]
    }

    /// Dignity, with a graha in its exaltation sign counted as exalted (Rao
    /// treats Mercury anywhere in Virgo as exalted).
    fn dignity(&self, g: Graha) -> Dignity {
        let i = g.index();
        // Rao's node dignities: Rahu exalted in Taurus, Ketu in Scorpio, each
        // debilitated opposite, and own in Aquarius and Scorpio (Examples 11, 17, 31).
        if matches!(g, Graha::Rahu | Graha::Ketu) {
            let (ex, own) = if g == Graha::Rahu { (1, 10) } else { (7, 7) };
            let s = self.signs[i];
            if s == ex {
                return Dignity::Exalted;
            }
            if s == (ex + 6) % 12 {
                return Dignity::Debilitated;
            }
            if s == own {
                return Dignity::Own;
            }
            return match compound_relationship(g, Rashi::ALL[s].lord(), &self.signs) {
                Relationship::BestFriend => Dignity::BestFriendSign,
                Relationship::Friend => Dignity::FriendSign,
                Relationship::Neutral => Dignity::NeutralSign,
                Relationship::Enemy => Dignity::EnemySign,
                Relationship::WorstEnemy => Dignity::WorstEnemySign,
            };
        }
        if i < 7 && self.signs[i] == EXALTATION[i].0 {
            return Dignity::Exalted;
        }
        dignity(g, &self.signs, normalize_degrees(self.lon(g)) % 30.0)
    }

    /// A partner too weak to lend strength: debilitated, combust, within 1° of
    /// its sign's edge, or a dark Moon.
    /// Neecha Bhanga Raja Yoga for a debilitated graha, described by what
    /// cancels it. Any of these counts (kendras by the house rule):
    /// - the lord of its sign in a kendra from the lagna or the Moon;
    /// - the graha exalted in its sign in such a kendra (Raman's rule is
    ///   these two);
    /// - the lord of its exaltation sign in such a kendra;
    /// - the graha exalted in its sign conjunct it.
    ///
    /// A Moon canceller counts only from the lagna.
    fn neecha_bhanga(&self, g: Graha) -> Option<String> {
        if g.index() >= 7 || self.dignity(g) != Dignity::Debilitated {
            return None;
        }
        let sign = self.signs[g.index()];
        let exalted_there = Graha::ALL.iter().copied().take(7).find(|q| EXALTATION[q.index()].0 == sign);
        // The Moon is always in the 1st from itself, so a Moon canceller
        // (Cancer's lord, for Mars and Jupiter) counts from the lagna only.
        let in_kendra = |q: Graha| {
            let froms: &[f64] =
                if q == Graha::Moon { &[self.p.lagna] } else { &[self.p.lagna, self.lon(Graha::Moon)] };
            froms.iter().any(|&from| self.house_holds_from(from, self.lon(q), |h| [1, 4, 7, 10].contains(&h)))
        };
        let candidates = [
            (Some(Rashi::ALL[sign].lord()), "lord of its sign"),
            (exalted_there, "exalted in its sign"),
            (Some(Rashi::ALL[EXALTATION[g.index()].0].lord()), "lord of its exaltation sign"),
        ];
        if let Some((q, why)) =
            candidates.iter().find_map(|&(q, why)| q.filter(|&q| q != g && in_kendra(q)).map(|q| (q, why)))
        {
            return Some(format!("{q}, {why}, in a kendra"));
        }
        exalted_there.filter(|&q| self.conjunct(g, q)).map(|q| format!("conjunct {q}, exalted in its sign"))
    }

    fn feeble(&self, g: Graha) -> bool {
        let deg = normalize_degrees(self.lon(g)) % 30.0;
        self.dignity(g) == Dignity::Debilitated
            || (deg.min(30.0 - deg) < 1.0 && !pushkara_vargottama(self.lon(g)))
            || (g != Graha::Sun && is_combust(g, self.lon(g), self.lon(Graha::Sun)))
            || (g == Graha::Moon && brightness(self.lon(Graha::Moon), self.lon(Graha::Sun)) <= 12.0)
    }
}

fn base_factor(d: Dignity) -> Factor {
    let (label, weight) = match d {
        Dignity::Exalted => ("Exalted", 6.0),
        Dignity::Moolatrikona => ("Moolatrikona", 5.0),
        Dignity::Own => ("Own sign", 4.0),
        Dignity::BestFriendSign => ("Great friend's sign", 3.0),
        Dignity::FriendSign => ("Friend's sign", 2.0),
        Dignity::NeutralSign => ("Neutral sign", 0.0),
        Dignity::EnemySign => ("Enemy's sign", -1.0),
        Dignity::WorstEnemySign => ("Great enemy's sign", -2.0),
        Dignity::Debilitated => ("Debilitated", -6.0),
    };
    Factor { label: label.into(), weight }
}

/// What a debilitated graha with Neecha Bhanga Raja Yoga scores instead of
/// the debilitation penalty.
const NEECHA_BHANGA_WEIGHT: f64 = 2.0;

/// The dignity factor, with Neecha Bhanga Raja Yoga replacing debilitation.
fn dignity_factor(c: &Chart, g: Graha) -> Factor {
    match c.neecha_bhanga(g) {
        Some(by) => neecha_bhanga_factor(&by, NEECHA_BHANGA_WEIGHT),
        None => base_factor(c.dignity(g)),
    }
}

fn neecha_bhanga_factor(by: &str, weight: f64) -> Factor {
    factor(format!("Debilitated, cancelled by Neecha Bhanga Raja Yoga ({by})"), weight)
}

fn factor(label: impl Into<String>, weight: f64) -> Factor {
    Factor { label: label.into(), weight }
}

/// Strength factors for a controlling planet.
fn strength_factors(c: &Chart, g: Graha) -> Vec<Factor> {
    let i = g.index();
    let lon = c.lon(g);
    let node = matches!(g, Graha::Rahu | Graha::Ketu);
    let dig = c.dignity(g);
    let bhanga = c.neecha_bhanga(g).is_some();
    let mut f = vec![dignity_factor(c, g)];

    if i < 7 {
        let deep = EXALTATION[i].1;
        if dig == Dignity::Exalted && separation(lon, deep) <= 2.0 {
            f.push(factor("At deep exaltation", 1.0));
        }
        if dig == Dignity::Debilitated && !bhanga && separation(lon, deep + 180.0) <= 2.0 {
            f.push(factor("At deep debilitation", -1.0));
        }
    }

    f.extend(edge_factor(lon, -1.5));
    f.extend(pushkara_factor(lon, c.p.pushkara_patel));

    if let Some(h) = MKS[i].iter().find(|&&h| c.house_holds(lon, |x| x == h)) {
        f.push(factor(format!("Marana karaka sthana (H{h})"), -3.0));
    }

    if !node && g != Graha::Sun && is_combust(g, lon, c.lon(Graha::Sun)) {
        if separation(lon, c.lon(Graha::Sun)) < 1.0 {
            f.push(factor("Deeply combust", -3.0));
        } else {
            f.push(factor("Combust", -1.5));
        }
    }
    if !node && c.p.retrograde[i] {
        f.push(factor("Retrograde", -1.0));
    }

    // Association with the 9th or 10th lord (Rao: "extra strong"), or with the
    // 1st or 5th lord. Counted once, at its strongest form; a feeble partner
    // lends half.
    const LORD_HOUSES: [usize; 4] = [1, 5, 9, 10];
    let mut partners: Vec<Graha> = Vec::new();
    for h in LORD_HOUSES {
        for p in c.lords_of(h) {
            if !partners.contains(&p) {
                partners.push(p);
            }
        }
    }
    // The other node is never a partner: Rahu and Ketu share a sign in some
    // vargas, which is not an association.
    partners.retain(|&p| p != g && !(node && matches!(p, Graha::Rahu | Graha::Ketu)));
    // Rao (Example 10): an enemy lord afflicts rather than strengthens.
    partners.retain(|&p| {
        node || !matches!(compound_relationship(g, p, &c.signs), Relationship::Enemy | Relationship::WorstEnemy)
    });
    let mut best: Option<Factor> = None;
    for &p in &partners {
        let which = match LORD_HOUSES.iter().find(|&&h| c.lords_of(h).contains(&p)) {
            Some(1) => "1st",
            Some(5) => "5th",
            Some(9) => "9th",
            _ => "10th",
        };
        let cand = if c.conjunct(g, p) {
            Some((format!("Conjunct the {which} lord {p}"), 2.0))
        } else if !node && c.sign_exchange(g, p) {
            Some((format!("Rasi parivartana with the {which} lord {p}"), 2.0))
        } else if !node && c.chalit_house_lord(lon) == p && c.chalit_house_lord(c.lon(p)) == g {
            Some((format!("Chalit house exchange with the {which} lord {p}"), 2.0))
        } else if c.aspect(p, g) >= 75 {
            Some((format!("Aspected by the {which} lord {p} ({}%)", c.aspect(p, g)), 1.0))
        } else {
            None
        };
        if let Some((label, mut w)) = cand {
            if c.feeble(p) {
                w /= 2.0;
            }
            if best.as_ref().is_none_or(|b| w > b.weight) {
                best = Some(factor(label, w));
            }
        }
    }
    f.extend(best);

    // Parivartana with any other of the seven grahas (the 1st, 5th, 9th and
    // 10th lords count above, as association). Rao leaves a plain rasi exchange out of his
    // judgement (Example 29), so it counts for less than a chalit house
    // exchange; a feeble partner lends half.
    if !node {
        for q in Graha::ALL.iter().copied().take(7).filter(|&q| q != g && !partners.contains(&q)) {
            let scale = if c.feeble(q) { 0.5 } else { 1.0 };
            if c.sign_exchange(g, q) {
                f.push(factor(format!("Rasi parivartana with {q}"), 0.75 * scale));
            } else if c.chalit_house_lord(lon) == q && c.chalit_house_lord(c.lon(q)) == g {
                f.push(factor(format!("Chalit house parivartana with {q}"), 1.5 * scale));
            }
        }
    }

    // Aspected by its own dispositor; a feeble dispositor lends half.
    let dispositor = Rashi::ALL[c.signs[i]].lord();
    if dispositor != g && c.aspect(dispositor, g) >= 50 {
        f.push(factor(
            format!("Aspected by its dispositor {dispositor} ({}%)", c.aspect(dispositor, g)),
            if c.feeble(dispositor) { 0.5 } else { 1.0 },
        ));
    }

    if node {
        let company: Vec<Graha> = Graha::ALL.iter().copied().take(7).filter(|&q| c.conjunct(g, q)).collect();
        if !company.is_empty() {
            let names: Vec<String> = company.iter().map(|q| q.to_string()).collect();
            f.push(factor(format!("Node with {}", names.join(", ")), 2.0));
            if g == Graha::Rahu && matches!(c.signs[i], 3 | 4) {
                f.push(factor("Rahu with company in a luminary's sign", 1.0));
            }
        } else {
            let strong = Graha::ALL.iter().take(7).filter(|&&q| c.aspect(q, g) >= 75).count();
            if strong >= 2 {
                f.push(factor(format!("Node aspected strongly by {strong} grahas"), 1.0));
            } else {
                f.push(factor("Node alone", -1.0));
            }
        }
    } else {
        // Afflictions: nodes in the same sign, the 6th/8th lords, strong enemies.
        // Rao (Examples 22 and 32): a node within a few degrees afflicts badly.
        if let Some(&n) = [Graha::Rahu, Graha::Ketu].iter().find(|&&n| c.conjunct(g, n)) {
            if separation(lon, c.lon(n)) < 3.0 {
                f.push(factor(format!("Closely afflicted by {n}"), -2.0));
            } else {
                f.push(factor("Afflicted by a node in the same sign", -1.0));
            }
        }
        let mut dusthana: Vec<Graha> = c.lords_of(6);
        dusthana.extend(c.lords_of(8));
        dusthana.retain(|d| !matches!(d, Graha::Rahu | Graha::Ketu));
        if let Some(&d) = dusthana.iter().find(|&&d| d != g && c.conjunct(g, d)) {
            f.push(factor(format!("Conjunct the 6th/8th lord {d}"), -1.0));
        } else if let Some(&d) = dusthana.iter().find(|&&d| d != g && c.aspect(d, g) >= 75) {
            f.push(factor(format!("Aspected by the 6th/8th lord {d} ({}%)", c.aspect(d, g)), -1.0));
        }
        let enemies = Graha::ALL
            .iter()
            .copied()
            .take(7)
            .filter(|&q| q != g && !dusthana.contains(&q))
            .filter(|&q| c.conjunct(g, q) || c.aspect(q, g) >= 75)
            .filter(|&q| {
                matches!(compound_relationship(g, q, &c.signs), Relationship::Enemy | Relationship::WorstEnemy)
            })
            .count();
        if enemies > 0 {
            f.push(factor(format!("Strong aspects from {enemies} enemy graha(s)"), -0.5 * enemies.min(2) as f64));
        }
    }
    f
}

/// Test Parasara's condition for one dasha; returns `(applies, reason)`.
fn condition(c: &Chart, scheme: &DashaScheme) -> (bool, String) {
    let lg = c.p.lagna;
    let (sun, moon) = (c.lon(Graha::Sun), c.lon(Graha::Moon));
    let lsign = sign_of(lg);
    let odd = lsign.is_multiple_of(2);
    let sun_hora = (normalize_degrees(lg) % 30.0 < 15.0) == odd;
    let hora = if sun_hora { "Sun's hora" } else { "Moon's hora" };
    let sukla = normalize_degrees(moon - sun) < 180.0;
    let day = normalize_degrees(lg - sun) < 180.0;
    let d9 = varga_position(lg, Varga::D9, 1).rashi;
    let d12 = varga_position(lg, Varga::D12, 1).rashi;
    let ll = Rashi::ALL[lsign].lord();

    match scheme.name {
        "Shodasottari" => {
            (sun_hora == sukla, format!("Lagna in {hora}, {} paksha", if sukla { "Sukla" } else { "Krishna" }))
        }
        "Dwadasottari" => (matches!(d9.index(), 1 | 6), format!("Lagna navamsa {d9}")),
        "Ashtottari" => {
            let rahu = c.lon(Graha::Rahu);
            let by_sign = (KENDRA_TRIKONA.contains(&sign_house(c.lon(ll), rahu)), c.ws(rahu) != 1);
            // Rao counts Rahu's house from the lagna lord's own degree, with the
            // lord at the middle of the first house (Examples 15 and 28).
            let rel = (normalize_degrees(rahu - c.lon(ll) + 15.0) / 30.0) as usize % 12 + 1;
            let by_chalit = (KENDRA_TRIKONA.contains(&rel), c.chalit(rahu) != 1);
            let ok = |(kt, out): (bool, bool)| kt && out;
            let applies = match c.rule {
                HouseRule::Sign => ok(by_sign),
                HouseRule::Chalit => ok(by_chalit),
                HouseRule::Either => ok(by_sign) || ok(by_chalit),
                HouseRule::Rao => {
                    ok(by_sign)
                        && near_bhava(rahu - c.lon(ll), |h| KENDRA_TRIKONA.contains(&h))
                        && near_bhava(rahu - lg, |h| h != 1)
                }
            };
            (
                applies,
                format!(
                    "Rahu is H{} from lagna lord {ll} by sign, H{rel} by chalit; Rahu in {}",
                    sign_house(c.lon(ll), rahu),
                    c.houses_label(rahu)
                ),
            )
        }
        "Panchottari" => (d12.index() == 3, format!("Lagna dwadasamsa {d12}")),
        "Shatabdika" => (d9.index() == lsign, format!("Lagna {} in rasi, {d9} in navamsa", Rashi::ALL[lsign])),
        "Chaturashiti Sama" => {
            let lords = c.lords_of(10);
            let hit = lords.iter().any(|&l| c.house_holds(c.lon(l), |h| h == 10));
            let where_: Vec<String> =
                lords.iter().map(|&l| format!("{l} in {}", c.houses_label(c.lon(l)))).collect();
            (hit, format!("10th lord {}", where_.join("; ")))
        }
        "Dwisaptati Sama" => {
            let l7 = Rashi::ALL[(lsign + 6) % 12].lord();
            let hit = c.house_holds(c.lon(ll), |h| h == 7) || c.house_holds(c.lon(l7), |h| h == 1);
            (
                hit,
                format!(
                    "Lagna lord {ll} in {}; 7th lord {l7} in {}",
                    c.houses_label(c.lon(ll)),
                    c.houses_label(c.lon(l7))
                ),
            )
        }
        "Shashtihayani" => (c.house_holds(sun, |h| h == 1), format!("Sun in {}", c.houses_label(sun))),
        "Shattrimsa Sama" => {
            (sun_hora == day, format!("Lagna in {hora}, {} birth", if day { "day" } else { "night" }))
        }
        _ => (false, String::new()),
    }
}

fn seed_factors(c: &Chart, seed: SeedPoint) -> Vec<Factor> {
    let (sun, moon, lg) = (c.lon(Graha::Sun), c.lon(Graha::Moon), c.p.lagna);
    // Only the seven grahas lend a seed support; Rahu and Ketu don't.
    let occupied = |from: f64, houses: &[usize]| -> Vec<Graha> {
        Graha::ALL
            .iter()
            .copied()
            .filter(|g| !matches!(g, Graha::Rahu | Graha::Ketu))
            .filter(|&g| Some(g) != seed_graha(seed) || from != c.lon(g))
            .filter(|&g| c.house_holds_from(from, c.lon(g), |h| houses.contains(&h)))
            .collect()
    };
    let names = |gs: &[Graha]| gs.iter().map(|g| g.to_string()).collect::<Vec<_>>().join(", ");
    let mut f = Vec::new();
    match seed {
        SeedPoint::Moon => {
            let b = brightness(moon, sun);
            if b <= 12.0 {
                f.push(factor("Dark Moon, near the Sun", -3.0));
            } else if b >= 120.0 {
                f.push(factor(format!("Bright Moon ({b:.0}° from the Sun)"), 1.5));
            }
            match c.dignity(Graha::Moon) {
                Dignity::Exalted | Dignity::Moolatrikona | Dignity::Own => f.push(factor("Strong in sign", 1.0)),
                // Neecha Bhanga Raja Yoga cancels the penalty, deep or not. It
                // adds nothing more: an exalted Moon only scores 1 here.
                Dignity::Debilitated => f.push(match c.neecha_bhanga(Graha::Moon) {
                    Some(by) => neecha_bhanga_factor(&by, 0.0),
                    None if separation(moon, 213.0) <= 5.0 => factor("Deep debilitation", -2.0),
                    None => factor("Debilitated", -1.0),
                }),
                _ => {}
            }
            let kendras = occupied(moon, &[1, 4, 7, 10]);
            if kendras.is_empty() {
                f.push(factor("No grahas in kendras from the Moon", -1.0));
            } else {
                f.push(factor(format!("Kendras from the Moon occupied ({})", names(&kendras)), 1.0));
            }
            if c.house_holds(moon, |h| h == 8) {
                f.push(factor("In the 8th (marana karaka sthana)", -2.0));
            }
            if [Graha::Rahu, Graha::Ketu].iter().any(|&n| separation(moon, c.lon(n)) < 12.0) {
                f.push(factor("Closely afflicted by a node", -1.5));
            }
            f.extend(edge_factor(moon, -2.0));
            f.extend(pushkara_factor(moon, c.p.pushkara_patel));
            let jup = c.aspect(Graha::Jupiter, Graha::Moon);
            if c.conjunct(Graha::Moon, Graha::Jupiter) || jup >= 75 {
                f.push(factor("Supported by Jupiter", 1.0));
            }
        }
        SeedPoint::Lagna => {
            if deep_gandanta(lg) {
                f.push(factor("Lagna in deep gandanta", -3.0));
            } else if in_gandanta(lg) {
                f.push(factor("Lagna in gandanta", -1.5));
            }
            let support = occupied(lg, &KENDRA_TRIKONA);
            if !support.is_empty() {
                let w = (0.5 * support.len() as f64).min(2.0);
                f.push(factor(format!("Grahas in kendras/trikonas ({})", names(&support)), w));
            }
            let ll = Rashi::ALL[sign_of(lg)].lord();
            if matches!(c.dignity(ll), Dignity::Exalted | Dignity::Moolatrikona | Dignity::Own) {
                f.push(factor(format!("Lagna lord {ll} strong in sign"), 1.0));
            }
            if [Graha::Rahu, Graha::Ketu].iter().any(|&n| c.ws(c.lon(n)) == 1) {
                f.push(factor("Node in the lagna", -1.0));
            }
        }
        SeedPoint::Sun => {
            f.push(dignity_factor(c, Graha::Sun));
            f.extend(edge_factor(sun, -1.5));
            f.extend(pushkara_factor(sun, c.p.pushkara_patel));
            let trines = occupied(sun, &[1, 5, 9]);
            if !trines.is_empty() {
                let w = (0.5 * trines.len() as f64).min(1.5);
                f.push(factor(format!("Grahas in trines from the Sun ({})", names(&trines)), w));
            }
            if [Graha::Rahu, Graha::Ketu].iter().any(|&n| c.conjunct(Graha::Sun, n)) {
                f.push(factor("Afflicted by a node", -1.0));
            }
        }
    }
    f
}

fn seed_graha(seed: SeedPoint) -> Option<Graha> {
    match seed {
        SeedPoint::Moon => Some(Graha::Moon),
        SeedPoint::Sun => Some(Graha::Sun),
        SeedPoint::Lagna => None,
    }
}

fn total(f: &[Factor]) -> f64 {
    f.iter().map(|x| x.weight).sum()
}

/// Assess every conditional dasha and the three seeds for one chart.
pub fn assess(points: &ChartPoints, rule: HouseRule) -> ConditionalAssessment {
    let signs = std::array::from_fn(|i| sign_of(points.grahas[i]));
    let c = Chart { p: points, signs, rule };

    let checks: Vec<ConditionalCheck> = CONTROLLERS
        .iter()
        .map(|&(scheme, controller)| {
            let (applies, reason) = condition(&c, scheme);
            let factors = strength_factors(&c, controller);
            ConditionalCheck { scheme, controller, applies, reason, strength: total(&factors), factors }
        })
        .collect();

    let recommended = checks
        .iter()
        .filter(|k| k.applies && k.strength >= STRONG_THRESHOLD)
        .max_by(|a, b| a.strength.total_cmp(&b.strength))
        .map_or(&VIMSHOTTARI, |k| k.scheme);

    let seeds: Vec<SeedCheck> = [SeedPoint::Moon, SeedPoint::Lagna, SeedPoint::Sun]
        .into_iter()
        .map(|seed| {
            let factors = seed_factors(&c, seed);
            SeedCheck { seed, score: total(&factors), factors }
        })
        .collect();
    // Rao: the Moon unless it is weak and the lagna stronger; the Sun only when
    // both are weak and it is stronger still.
    let (m, l, s) = (seeds[0].score, seeds[1].score, seeds[2].score);
    let recommended_seed = if m >= 0.0 {
        SeedPoint::Moon
    } else if l >= 0.0 {
        SeedPoint::Lagna
    } else if s >= 0.0 && s > m.max(l) {
        SeedPoint::Sun
    } else if l > m {
        SeedPoint::Lagna
    } else {
        SeedPoint::Moon
    };

    ConditionalAssessment { checks, recommended, seeds, recommended_seed }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "18 Ta 49" style position → longitude.
    fn at(s: &str) -> f64 {
        let p: Vec<&str> = s.split_whitespace().collect();
        let sign = ["Ar", "Ta", "Ge", "Cn", "Le", "Vi", "Li", "Sc", "Sg", "Cp", "Aq", "Pi"]
            .iter()
            .position(|&x| x == p[1])
            .unwrap();
        sign as f64 * 30.0 + p[0].parse::<f64>().unwrap() + p[2].parse::<f64>().unwrap() / 60.0
    }

    /// Lagna then Su Mo Ma Me Ju Ve Sa Ra Ke, as printed in Rao's paper.
    fn chart(lagna: &str, g: [&str; 9], retro: &[Graha]) -> ChartPoints {
        let mut retrograde = [false; 9];
        for r in retro {
            retrograde[r.index()] = true;
        }
        ChartPoints { lagna: at(lagna), grahas: g.map(at), retrograde, chalit: None, pushkara_patel: false }
    }

    fn applying(a: &ConditionalAssessment) -> Vec<&'static str> {
        a.checks.iter().filter(|k| k.applies).map(|k| k.scheme.name).collect()
    }

    #[test]
    fn rao_example_1_strong_jupiter_selects_shodasottari() {
        // D-7 of the 1995-96 Tithi Pravesha chart.
        let p = chart(
            "18 Ta 49",
            [
                "12 Ge 16", "11 Cn 44", "5 Vi 36", "29 Vi 54", "21 Sg 02", "29 Pi 46", "26 Cn 09", "1 Cp 50",
                "1 Cn 50",
            ],
            &[],
        );
        let a = assess(&p, HouseRule::Sign);
        assert_eq!(applying(&a), ["Shodasottari"]);
        assert_eq!(a.recommended.name, "Shodasottari");
    }

    #[test]
    fn rao_example_2_node_afflicted_jupiter_falls_back() {
        // D-7 of the 1998-99 Tithi Pravesha chart.
        let p = chart(
            "18 Li 34",
            [
                "29 Ge 02", "24 Ge 58", "11 Ar 06", "9 Pi 06", "14 Ge 46", "24 Cp 22", "11 Pi 10", "4 Sg 09",
                "4 Ge 09",
            ],
            &[],
        );
        let a = assess(&p, HouseRule::Either);
        assert_eq!(applying(&a), ["Shodasottari"]);
        assert_eq!(a.recommended.name, "Vimshottari");
    }

    #[test]
    fn rao_example_3_own_sign_sun_selects_shatabdika() {
        // D-24 of the 1987-88 Tithi Pravesha chart.
        let p = chart(
            "16 Ta 30",
            [
                "22 Le 59", "12 Cp 09", "24 Ge 28", "0 Vi 58", "6 Vi 31", "3 Cp 48", "3 Vi 20", "24 Ar 52",
                "24 Ar 52",
            ],
            &[],
        );
        let a = assess(&p, HouseRule::Either);
        assert_eq!(applying(&a), ["Shodasottari", "Dwadasottari", "Ashtottari", "Shatabdika"]);
        assert_eq!(a.recommended.name, "Shatabdika");
    }

    #[test]
    fn rao_example_21_exalted_saturn_beats_moolatrikona_mars() {
        // Natal D-7.
        let p = chart(
            "22 Cn 38",
            [
                "28 Ta 57", "18 Le 32", "11 Ar 24", "12 Ta 20", "21 Aq 41", "5 Ar 23", "14 Li 33", "1 Aq 17",
                "1 Le 17",
            ],
            &[Graha::Jupiter],
        );
        let a = assess(&p, HouseRule::Sign);
        assert!(applying(&a).contains(&"Chaturashiti Sama"));
        assert_eq!(a.recommended.name, "Chaturashiti Sama");
    }

    #[test]
    fn controller_within_a_degree_of_the_sign_edge_is_not_considered() {
        // Rao's Example 21 picks exalted Saturn (14 Li 33). Moved to 29 Li 40,
        // Saturn is too weak to count, and moolatrikona Mars takes over.
        let p = chart(
            "22 Cn 38",
            [
                "28 Ta 57", "18 Le 32", "11 Ar 24", "12 Ta 20", "21 Aq 41", "5 Ar 23", "29 Li 40", "1 Aq 17",
                "1 Le 17",
            ],
            &[Graha::Jupiter],
        );
        let a = assess(&p, HouseRule::Sign);
        let saturn = a.checks.iter().find(|k| k.controller == Graha::Saturn).unwrap();
        assert!(saturn.factors.iter().any(|f| f.label == "Within 1° of the sign's edge"));
        assert!(saturn.strength < STRONG_THRESHOLD);
        assert_eq!(a.recommended.name, "Ashtottari");
    }

    /// Example 1's chart with Jupiter (Shodasottari's controller) moved.
    fn example_1_with_jupiter_at(jupiter: &str) -> ConditionalAssessment {
        let p = chart(
            "18 Ta 49",
            ["12 Ge 16", "11 Cn 44", "5 Vi 36", "29 Vi 54", jupiter, "29 Pi 46", "26 Cn 09", "1 Cp 50", "1 Cn 50"],
            &[],
        );
        assess(&p, HouseRule::Sign)
    }

    fn jupiter_factors(a: &ConditionalAssessment) -> Vec<(String, f64)> {
        let k = a.checks.iter().find(|k| k.controller == Graha::Jupiter).unwrap();
        k.factors.iter().map(|f| (f.label.clone(), f.weight)).collect()
    }

    fn pushkara_of(f: &[(String, f64)]) -> Vec<(String, f64)> {
        f.iter().filter(|(l, _)| l.starts_with("Pushkara")).cloned().collect()
    }

    /// Jupiter's strength factors in a chart given as lagna then Su Mo Ma Me
    /// Ju Ve Sa Ra Ke.
    fn jupiter_in(lagna: &str, g: [&str; 9]) -> Vec<(String, f64)> {
        jupiter_factors(&assess(&chart(lagna, g, &[]), HouseRule::Sign))
    }

    #[test]
    fn debilitation_mirrors_exaltation() {
        // Jupiter debilitated in Capricorn; Saturn (its lord) and Mars (exalted
        // there) are in no kendra from the Taurus lagna or the Aries Moon.
        let f = jupiter_in(
            "18 Ta 00",
            [
                "12 Ge 00", "11 Ar 00", "10 Pi 00", "20 Ge 00", "12 Cp 00", "10 Ta 00", "10 Ge 00", "1 Sg 00",
                "1 Ge 00",
            ],
        );
        assert_eq!(f[0], ("Debilitated".to_string(), -6.0));
    }

    #[test]
    fn neecha_bhanga_raja_yoga_turns_debilitation_into_strength() {
        // As above, but Saturn, Capricorn's lord, is in Leo: a kendra from the
        // Taurus lagna.
        let f = jupiter_in(
            "18 Ta 00",
            [
                "12 Ge 00", "11 Ar 00", "10 Pi 00", "20 Ge 00", "12 Cp 00", "10 Ta 00", "10 Le 00", "1 Sg 00",
                "1 Ge 00",
            ],
        );
        assert_eq!(
            f[0],
            (
                "Debilitated, cancelled by Neecha Bhanga Raja Yoga (Saturn, lord of its sign, in a kendra)"
                    .to_string(),
                2.0
            )
        );
        assert!(!f.iter().any(|(l, w)| l.contains("debilitation") && *w < 0.0), "{f:?}");
        // At deep debilitation (5 Cp) the yoga still cancels the extra penalty.
        let f = jupiter_in(
            "18 Ta 00",
            [
                "12 Ge 00", "11 Ar 00", "10 Pi 00", "20 Ge 00", "5 Cp 00", "10 Ta 00", "10 Le 00", "1 Sg 00",
                "1 Ge 00",
            ],
        );
        assert!(!f.iter().any(|(l, _)| l == "At deep debilitation"), "{f:?}");
    }

    /// Venus's first strength factor (its dignity) in a chart given as lagna
    /// then Su Mo Ma Me Ju Ve Sa Ra Ke.
    fn venus_dignity(lagna: &str, g: [&str; 9]) -> (String, f64) {
        let a = assess(&chart(lagna, g, &[]), HouseRule::Sign);
        let k = a.checks.iter().find(|k| k.controller == Graha::Venus).unwrap();
        (k.factors[0].label.clone(), k.factors[0].weight)
    }

    #[test]
    fn the_lord_of_the_exaltation_sign_in_a_kendra_cancels_debilitation() {
        // Venus debilitated in Virgo. Mercury (Virgo's lord, exalted there) is
        // in Libra: 12th from the Scorpio lagna, 11th from the Sagittarius
        // Moon. Jupiter, lord of Pisces (Venus's exaltation sign), is in
        // Taurus, the 7th from the lagna.
        let g = [
            "25 Le 00", "19 Sg 00", "3 Le 00", "10 Li 00", "18 Ta 00", "20 Vi 00", "8 Ta 00", "1 Cn 00", "1 Cp 00",
        ];
        assert_eq!(
            venus_dignity("18 Sc 00", g),
            ("Debilitated, cancelled by Neecha Bhanga Raja Yoga (Jupiter, lord of its exaltation sign, in a kendra)".into(), 2.0)
        );
        // With Jupiter in Aries (6th from the lagna, 5th from the Moon) nothing cancels it.
        let mut g = g;
        g[4] = "18 Ar 00";
        assert_eq!(venus_dignity("18 Sc 00", g), ("Debilitated".into(), -6.0));
    }

    #[test]
    fn conjunction_with_the_graha_exalted_there_cancels_debilitation() {
        // Venus debilitated in Virgo, conjunct Mercury exalted there. Neither
        // Mercury nor Jupiter is in a kendra from the Scorpio lagna or the
        // Capricorn Moon.
        let g = [
            "25 Le 00", "19 Cp 00", "3 Le 00", "11 Vi 00", "18 Pi 00", "20 Vi 00", "8 Ta 00", "1 Cn 00", "1 Cp 00",
        ];
        assert_eq!(
            venus_dignity("18 Sc 00", g),
            (
                "Debilitated, cancelled by Neecha Bhanga Raja Yoga (conjunct Mercury, exalted in its sign)".into(),
                2.0
            )
        );
    }

    #[test]
    fn the_moon_as_canceller_counts_only_from_the_lagna() {
        // Jupiter debilitated in Capricorn: the Moon rules Cancer, its
        // exaltation sign. The Moon in Aries is 12th from the Taurus lagna,
        // so it cancels nothing, though it is "1st from the Moon".
        let f = jupiter_in(
            "18 Ta 00",
            [
                "12 Ge 00", "11 Ar 00", "10 Pi 00", "20 Ge 00", "12 Cp 00", "10 Ta 00", "10 Ge 00", "1 Sg 00",
                "1 Ge 00",
            ],
        );
        assert_eq!(f[0], ("Debilitated".to_string(), -6.0));
        // The Moon in Leo, 4th from the lagna, does cancel it.
        let f = jupiter_in(
            "18 Ta 00",
            [
                "12 Ge 00", "11 Le 00", "10 Pi 00", "20 Ge 00", "12 Cp 00", "10 Ta 00", "10 Ge 00", "1 Sg 00",
                "1 Ge 00",
            ],
        );
        assert_eq!(
            f[0],
            ("Debilitated, cancelled by Neecha Bhanga Raja Yoga (Moon, lord of its exaltation sign, in a kendra)".into(), 2.0)
        );
    }

    #[test]
    fn association_with_the_1st_and_5th_lords_adds_strength() {
        // Aries lagna: Mars rules the 1st, the Sun the 5th. Jupiter in
        // Sagittarius, conjunct each in turn.
        let with_mars = jupiter_in(
            "18 Ar 00",
            [
                "5 Le 00", "11 Cn 00", "20 Sg 00", "20 Le 00", "12 Sg 00", "10 Ge 00", "10 Ta 00", "1 Vi 00",
                "1 Pi 00",
            ],
        );
        assert!(with_mars.contains(&("Conjunct the 1st lord Mars".to_string(), 2.0)), "{with_mars:?}");
        let with_sun = jupiter_in(
            "18 Ar 00",
            [
                "26 Sg 00", "11 Cn 00", "20 Ge 00", "20 Le 00", "12 Sg 00", "10 Ge 00", "10 Ta 00", "1 Vi 00",
                "1 Pi 00",
            ],
        );
        assert!(with_sun.contains(&("Conjunct the 5th lord Sun".to_string(), 2.0)), "{with_sun:?}");
    }

    #[test]
    fn pushkara_navamsa_adds_some_strength() {
        // 21 Sg 02: the Libra navamsa of Sagittarius, a Pushkara navamsa.
        let f = jupiter_factors(&example_1_with_jupiter_at("21 Sg 02"));
        assert_eq!(pushkara_of(&f), [("Pushkara navamsa".to_string(), 1.0)]);
        // 12 Sg 00 is in no Pushkara spot.
        assert!(pushkara_of(&jupiter_factors(&example_1_with_jupiter_at("12 Sg 00"))).is_empty());
    }

    #[test]
    fn pushkara_bhaga_counts_most_and_does_not_stack_with_its_navamsa() {
        // Sagittarius' bhaga is its 23rd degree (22–23°), inside the Libra navamsa.
        let f = jupiter_factors(&example_1_with_jupiter_at("22 Sg 30"));
        assert_eq!(pushkara_of(&f), [("Pushkara bhaga".to_string(), 3.0)]);
    }

    #[test]
    fn pushkara_vargottama_cancels_the_sign_edge_weakness() {
        // 29 Sg 40 is within 1° of the edge, but in Sagittarius' own navamsa,
        // which is Pushkara: no edge penalty, and the vargottama bonus.
        let f = jupiter_factors(&example_1_with_jupiter_at("29 Sg 40"));
        assert!(!f.iter().any(|(l, _)| l.contains("sign's edge")), "{f:?}");
        assert_eq!(pushkara_of(&f), [("Pushkara vargottama (cancels the sign-edge weakness)".to_string(), 2.0)]);
        // Away from an edge it is plain "Pushkara vargottama": Taurus 15°.
        let f = jupiter_factors(&example_1_with_jupiter_at("15 Ta 00"));
        assert_eq!(pushkara_of(&f), [("Pushkara vargottama".to_string(), 2.0)]);
    }

    #[test]
    fn pushkara_vargottama_also_rescues_a_seed_at_the_edge() {
        // Moon at 29 Sg 40 versus 29 Sc 40: only the Sagittarius one escapes
        // the edge penalty.
        let moon_at = |moon: &str| {
            let p = chart(
                "18 Ta 49",
                [
                    "12 Ge 16", moon, "5 Vi 36", "29 Vi 54", "21 Sg 02", "29 Pi 46", "26 Cn 09", "1 Cp 50",
                    "1 Cn 50",
                ],
                &[],
            );
            assess(&p, HouseRule::Sign).seeds[0].factors.iter().map(|f| f.label.clone()).collect::<Vec<_>>()
        };
        let sg = moon_at("29 Sg 40");
        assert!(!sg.iter().any(|l| l.contains("sign's edge")), "{sg:?}");
        assert!(sg.iter().any(|l| l.starts_with("Pushkara vargottama")), "{sg:?}");
        assert!(moon_at("29 Sc 40").iter().any(|l| l.contains("sign's edge")));
    }

    #[test]
    fn nodes_in_kendras_do_not_strengthen_the_moon() {
        // Moon in Aries; Rahu in Cancer and Ketu in Capricorn are its only
        // kendra occupants. Everything else sits outside the kendras.
        let moon_labels = |saturn: &str| {
            let p = chart(
                "18 Vi 00",
                [
                    "10 Ta 00", "10 Ar 00", "10 Ge 00", "20 Ta 00", "10 Le 00", "10 Pi 00", saturn, "5 Cn 00",
                    "5 Cp 00",
                ],
                &[],
            );
            assess(&p, HouseRule::Sign).seeds[0].factors.iter().map(|f| f.label.clone()).collect::<Vec<_>>()
        };
        let f = moon_labels("10 Sg 00");
        assert!(f.iter().any(|l| l == "No grahas in kendras from the Moon"), "{f:?}");
        assert!(!f.iter().any(|l| l.starts_with("Kendras from the Moon occupied")), "{f:?}");
        // A real graha in a kendra (Saturn in Libra) still counts, and is the only one named.
        let f = moon_labels("10 Li 00");
        assert!(f.iter().any(|l| l == "Kendras from the Moon occupied (Saturn)"), "{f:?}");
    }

    #[test]
    fn nodes_in_kendras_and_trikonas_do_not_strengthen_the_lagna() {
        // Aries lagna; Rahu in Cancer and Ketu in Capricorn are its only
        // kendra or trikona occupants.
        let lagna_labels = |saturn: &str| {
            let p = chart(
                "15 Ar 00",
                [
                    "10 Ta 00", "10 Ge 00", "10 Vi 00", "20 Ta 00", "10 Sc 00", "10 Pi 00", saturn, "15 Cn 00",
                    "15 Cp 00",
                ],
                &[],
            );
            assess(&p, HouseRule::Sign).seeds[1].factors.iter().map(|f| f.label.clone()).collect::<Vec<_>>()
        };
        let f = lagna_labels("10 Aq 00");
        assert!(!f.iter().any(|l| l.starts_with("Grahas in kendras/trikonas")), "{f:?}");
        let f = lagna_labels("10 Li 00");
        assert!(f.iter().any(|l| l == "Grahas in kendras/trikonas (Saturn)"), "{f:?}");
    }

    #[test]
    fn nodes_in_trines_do_not_strengthen_the_sun() {
        // Sun in Aries; Rahu in Leo is its only trine occupant.
        let sun_labels = |saturn: &str| {
            let p = chart(
                "15 Vi 00",
                [
                    "15 Ar 00", "10 Ge 00", "10 Vi 00", "20 Ta 00", "10 Sc 00", "10 Pi 00", saturn, "15 Le 00",
                    "15 Aq 00",
                ],
                &[],
            );
            assess(&p, HouseRule::Sign).seeds[2].factors.iter().map(|f| f.label.clone()).collect::<Vec<_>>()
        };
        let f = sun_labels("10 Cp 00");
        assert!(!f.iter().any(|l| l.starts_with("Grahas in trines")), "{f:?}");
        let f = sun_labels("10 Sg 00");
        assert!(f.iter().any(|l| l == "Grahas in trines from the Sun (Saturn)"), "{f:?}");
    }

    #[test]
    fn neecha_bhanga_cancels_the_moon_seeds_debilitation() {
        // Moon in Scorpio, Gemini lagna. The other grahas sit outside the
        // kendras from both unless placed there.
        let dignity = |moon: &str, mars: &str| -> Vec<(String, f64)> {
            let p = chart(
                "15 Ge 00",
                ["10 Cp 00", moon, mars, "20 Cp 00", "10 Li 00", "10 Cp 00", "10 Ar 00", "15 Cn 00", "15 Cp 00"],
                &[],
            );
            assess(&p, HouseRule::Sign).seeds[0]
                .factors
                .iter()
                .filter(|f| {
                    f.label.to_lowercase().contains("debilitat") || f.label.to_lowercase().contains("bhanga")
                })
                .map(|f| (f.label.clone(), f.weight))
                .collect()
        };
        assert_eq!(dignity("15 Sc 00", "10 Cn 00"), [("Debilitated".to_string(), -1.0)]);
        assert_eq!(dignity("3 Sc 00", "10 Cn 00"), [("Deep debilitation".to_string(), -2.0)]);
        // Mars in Leo is 10th from the Moon: one factor, naming the reason,
        // and no deep-debilitation penalty left over.
        let label = "Debilitated, cancelled by Neecha Bhanga Raja Yoga (Mars, lord of its sign, in a kendra)";
        assert_eq!(dignity("15 Sc 00", "10 Le 00"), [(label.to_string(), 0.0)]);
        assert_eq!(dignity("3 Sc 00", "10 Le 00"), [(label.to_string(), 0.0)]);
    }

    #[test]
    fn kendras_from_the_moon_follow_the_house_rule() {
        // Moon at 28 Ar; Saturn at 2 Cn is 4th from it by sign but only 64°
        // ahead, so 3rd by equal houses centred on the Moon. No other graha
        // is in a kendra sign from Aries.
        let p = chart(
            "18 Vi 00",
            [
                "10 Ta 00", "28 Ar 00", "10 Ge 00", "20 Ta 00", "10 Le 00", "10 Pi 00", "2 Cn 00", "5 Cn 00",
                "5 Cp 00",
            ],
            &[],
        );
        let labels = |rule| assess(&p, rule).seeds[0].factors.iter().map(|f| f.label.clone()).collect::<Vec<_>>();
        let by_sign = labels(HouseRule::Sign);
        assert!(by_sign.iter().any(|l| l == "Kendras from the Moon occupied (Saturn)"), "{by_sign:?}");
        let rao = labels(HouseRule::Rao);
        assert!(rao.iter().any(|l| l == "No grahas in kendras from the Moon"), "{rao:?}");
        // By chalit alone, the Sun (12° ahead of the Moon) is in its 1st house
        // and Jupiter (102° ahead, in Leo) in its 4th, though neither is in a
        // kendra sign from Aries.
        let chalit = labels(HouseRule::Chalit);
        assert!(chalit.iter().any(|l| l == "Kendras from the Moon occupied (Sun, Jupiter)"), "{chalit:?}");
    }

    #[test]
    fn pushkara_bhaga_follows_the_table_preference() {
        // Gemini: 18th degree by Jataka Parijata, 24th by C.S. Patel.
        let mercury = |patel: bool| {
            let mut p = chart(
                "18 Ta 49",
                [
                    "12 Ge 16", "11 Cn 44", "5 Vi 36", "23 Ge 30", "21 Sg 02", "29 Pi 46", "26 Cn 09", "1 Cp 50",
                    "1 Cn 50",
                ],
                &[],
            );
            p.pushkara_patel = patel;
            let a = assess(&p, HouseRule::Sign);
            let k = a.checks.iter().find(|k| k.controller == Graha::Mercury).unwrap();
            k.factors.iter().any(|f| f.label == "Pushkara bhaga")
        };
        assert!(!mercury(false));
        assert!(mercury(true));
    }

    #[test]
    fn rasi_parivartana_with_the_9th_lord_counts_as_association() {
        // Aries lagna: Mars in Sagittarius and the 9th lord Jupiter in Aries
        // exchange signs.
        let p = chart(
            "10 Ar 00",
            [
                "10 Ta 00", "10 Cn 00", "15 Sg 00", "10 Ge 00", "15 Ar 00", "10 Pi 00", "10 Li 00", "10 Vi 00",
                "10 Pi 00",
            ],
            &[],
        );
        let a = assess(&p, HouseRule::Rao);
        let mars = a.checks.iter().find(|k| k.controller == Graha::Mars).unwrap();
        assert!(mars
            .factors
            .iter()
            .any(|f| f.label == "Rasi parivartana with the 9th lord Jupiter" && f.weight == 2.0));
    }

    #[test]
    fn a_node_is_not_associated_with_the_other_node() {
        // Example 3's D-24 puts Rahu and Ketu together in Aries; Rahu co-lords the
        // 10th (Aquarius) from a Taurus lagna, but that lends Ketu nothing.
        let p = chart(
            "16 Ta 30",
            [
                "22 Le 59", "12 Cp 09", "24 Ge 28", "0 Vi 58", "6 Vi 31", "3 Cp 48", "3 Vi 20", "24 Ar 52",
                "24 Ar 52",
            ],
            &[],
        );
        let a = assess(&p, HouseRule::Either);
        let ketu = a.checks.iter().find(|k| k.controller == Graha::Ketu).unwrap();
        assert!(!ketu.factors.iter().any(|f| f.label.contains("lord Rahu")));
    }

    #[test]
    fn house_rule_controls_chalit_conditions() {
        // Rao's Example 12: Mercury (7th lord) at 25 Sg 31 is in the 7th by sign
        // but the 8th by chalit from a 6 Ge 30 lagna.
        let p = chart(
            "6 Ge 30",
            [
                "29 Vi 54", "0 Vi 55", "4 Vi 05", "25 Sg 31", "18 Aq 53", "8 Ar 32", "14 Cp 12", "18 Vi 16",
                "18 Pi 16",
            ],
            &[Graha::Venus],
        );
        let dwisaptati =
            |rule| assess(&p, rule).checks.iter().find(|k| k.scheme.name == "Dwisaptati Sama").unwrap().applies;
        assert!(dwisaptati(HouseRule::Sign));
        assert!(!dwisaptati(HouseRule::Chalit));
        assert!(dwisaptati(HouseRule::Either));
    }

    #[test]
    fn rao_example_9_sun_wins_and_seeds_when_moon_and_lagna_are_weak() {
        // D-10 of the 2008-09 Tithi Pravesha chart: lagna in deep gandanta.
        let p = chart(
            "29 Pi 44",
            [
                "1 Le 38", "3 Vi 34", "17 Pi 09", "0 Vi 07", "13 Cn 54", "19 Pi 11", "23 Sg 40", "12 Vi 16",
                "12 Pi 16",
            ],
            &[Graha::Jupiter],
        );
        let a = assess(&p, HouseRule::Either);
        assert!(a.seeds[1].factors.iter().any(|f| f.label == "Lagna in deep gandanta"));
        // Mercury anywhere in Virgo counts as exalted, per Rao.
        let mercury = a.checks.iter().find(|k| k.controller == Graha::Mercury).unwrap();
        assert_eq!(mercury.factors[0].label, "Exalted");
        assert_eq!(a.recommended.name, "Shatabdika");
        assert_eq!(a.recommended_seed, SeedPoint::Sun);
    }
}
