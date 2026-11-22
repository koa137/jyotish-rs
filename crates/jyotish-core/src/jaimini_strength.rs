//! Jaimini sign strength, as Jagannatha Hora computes it — the engine behind
//! its rasi dashas: which of two signs is stronger, and which co-lord rules
//! Scorpio (Mars/Ketu) and Aquarius (Saturn/Rahu). JHora keeps several co-lord
//! rule sets; each dasha uses its own (see [`CoLordRules`]). Every rule and its
//! order is read from JHora's code.
//!
//! Bodies are indexed Sun..Ketu (0..9) as in [`crate::Graha::ALL`]; signs 0..12.

/// Exaltation sign of each body (JHora: Rahu Gemini, Ketu Sagittarius).
const EXALTATION: [usize; 9] = [0, 1, 9, 5, 3, 11, 6, 2, 8];
/// Debilitation sign of each body.
const DEBILITATION: [usize; 9] = [6, 7, 3, 11, 9, 5, 0, 8, 2];
/// Fixed sign lords (Scorpio Mars, Aquarius Saturn).
const LORD: [usize; 12] = [2, 5, 3, 1, 0, 3, 5, 2, 4, 6, 6, 4];
const MARS: usize = 2;
const MERCURY: usize = 3;
const JUPITER: usize = 4;
const SATURN: usize = 6;
const RAHU: usize = 7;
const KETU: usize = 8;
const SCORPIO: usize = 7;
const AQUARIUS: usize = 10;

/// Which of JHora's co-lord rule sets to apply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoLordRules {
    /// The general rules (used inside the sign-strength comparison).
    General,
    /// Chara dasa as taught by K. N. Rao.
    KnRao,
    /// Chara dasa as taught by Parasara.
    Parasara,
    /// The set behind Brahma (and Brahma dasa): the general rules, with the
    /// last tie broken by the co-lord further advanced in its sign.
    Brahma,
}

/// A sign's Saturn/Ketu exception: whether Saturn (count forward) or Ketu
/// (reverse the count) there changes the direction counted from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exception {
    None,
    Saturn,
    Ketu,
}

/// Strengths set by hand, as in JHora's rasi dasa options dialog: the ruler of
/// Aquarius and of Scorpio, the sign the dasas start from, the stronger sign of
/// each pair of opposite signs, and each sign's Saturn/Ketu exception. Unset
/// entries keep the computed values.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StrengthOverrides {
    /// Saturn or Rahu.
    pub aquarius_lord: Option<usize>,
    /// Mars or Ketu.
    pub scorpio_lord: Option<usize>,
    /// The sign the dasas start from (dashas that take a start sign).
    pub start: Option<usize>,
    /// The stronger of each pair, indexed by its sign among Aries..Virgo.
    pub stronger: [Option<usize>; 6],
    pub exception: [Option<Exception>; 12],
}

thread_local! {
    static OVERRIDES: std::cell::Cell<StrengthOverrides> = std::cell::Cell::new(StrengthOverrides::default());
}

/// Compute `f` (a rasi dasha) with these strengths set by hand: every
/// [`Placements::new`] inside it carries them.
pub fn with_overrides<R>(overrides: StrengthOverrides, f: impl FnOnce() -> R) -> R {
    let before = OVERRIDES.with(|o| o.replace(overrides));
    let out = f();
    OVERRIDES.with(|o| o.set(before));
    out
}

/// The dasha's start sign: the hand-set one if any, else `computed`.
pub fn start_or(computed: usize) -> usize {
    OVERRIDES.with(|o| o.get().start).unwrap_or(computed)
}

/// A chart as the Jaimini rules see it: each body's sign and degrees in sign,
/// with any strengths set by hand.
#[derive(Debug, Clone, Copy)]
pub struct Placements {
    pub signs: [usize; 9],
    pub degrees: [f64; 9],
    pub overrides: StrengthOverrides,
}

/// Jaimini rasi drishti, counting conjunction: a movable sign aspects the fixed
/// signs, a fixed sign the movable ones, except the adjacent sign; a dual sign
/// aspects the other duals.
pub fn joins_or_aspects(a: usize, b: usize) -> bool {
    if a == b {
        return true;
    }
    let adjacent = (a + 1) % 12 == b || (b + 1) % 12 == a;
    match a % 3 {
        0 => b % 3 == 1 && !adjacent,
        1 => b % 3 == 0 && !adjacent,
        _ => b % 3 == 2,
    }
}

impl Placements {
    /// The placements, carrying the strengths set by [`with_overrides`].
    pub fn new(signs: [usize; 9], degrees: [f64; 9]) -> Self {
        Placements {
            signs,
            degrees,
            overrides: OVERRIDES.with(|o| o.get()),
        }
    }

    fn planets_in(&self, sign: usize) -> usize {
        self.signs.iter().filter(|&&s| s == sign).count()
    }

    /// Mercury, Jupiter and the sign's lord (for Scorpio also Ketu, for
    /// Aquarius also Rahu) — how many of them join or aspect the sign.
    fn aspect_score(&self, sign: usize) -> u8 {
        let mut n = 0;
        if joins_or_aspects(self.signs[MERCURY], sign) {
            n += 1;
        }
        if joins_or_aspects(self.signs[JUPITER], sign) {
            n += 1;
        }
        let lord = joins_or_aspects(self.signs[LORD[sign]], sign)
            || (sign == SCORPIO && joins_or_aspects(self.signs[KETU], sign))
            || (sign == AQUARIUS && joins_or_aspects(self.signs[RAHU], sign));
        if lord {
            n += 1;
        }
        n
    }

    fn exalted(&self, body: usize) -> bool {
        self.signs[body] == EXALTATION[body]
    }

    fn debilitated(&self, body: usize) -> bool {
        self.signs[body] == DEBILITATION[body]
    }

    /// Signs from the dual sign `own` to the co-lord's sign — forward when
    /// `own / 3` is even, backward otherwise (1..=12) — ±1 for exaltation and
    /// debilitation. The Narayana-style length of that co-lord's dasa.
    fn colord_count(&self, body: usize, own: usize) -> i32 {
        let s = self.signs[body];
        let raw = if (own / 3) % 2 == 0 {
            (s + 12 - own) % 12
        } else {
            (own + 12 - s) % 12
        };
        let mut n = if raw == 0 { 12 } else { raw as i32 };
        if self.exalted(body) && n < 12 {
            n += 1;
        }
        if self.debilitated(body) && n > 0 {
            n -= 1;
        }
        n
    }

    /// Which of the two co-lords (`a` Saturn or Mars, `b` Rahu or Ketu) rules
    /// their dual sign, by the chosen rule set.
    pub fn co_lord(&self, a: usize, b: usize, rules: CoLordRules) -> usize {
        let own = if a == SATURN || a == RAHU {
            AQUARIUS
        } else {
            SCORPIO
        };
        let (sa, sb) = (self.signs[a], self.signs[b]);
        // Every rule set starts: if exactly one sits in the sign, the other rules.
        if sa == own && sb != own {
            return b;
        }
        if sb == own && sa != own {
            return a;
        }
        let (ca, cb) = (self.planets_in(sa), self.planets_in(sb));
        if ca != cb {
            return if ca > cb { a } else { b };
        }
        match rules {
            CoLordRules::KnRao => {
                if self.degrees[a] < self.degrees[b] {
                    b
                } else {
                    a
                }
            }
            CoLordRules::Parasara => {
                if sa % 3 != sb % 3 {
                    return if sa % 3 < sb % 3 { a } else { b };
                }
                if self.colord_count(b, own) <= self.colord_count(a, own) {
                    a
                } else {
                    b
                }
            }
            CoLordRules::General | CoLordRules::Brahma => {
                let (pa, pb) = (self.aspect_score(sa), self.aspect_score(sb));
                if pa != pb {
                    return if pa > pb { a } else { b };
                }
                match (self.exalted(a), self.exalted(b)) {
                    (true, false) => return a,
                    (false, true) => return b,
                    _ => {}
                }
                match (self.debilitated(a), self.debilitated(b)) {
                    (true, false) => return b,
                    (false, true) => return a,
                    _ => {}
                }
                if sa % 3 != sb % 3 {
                    return if sa % 3 > sb % 3 { a } else { b };
                }
                if rules == CoLordRules::Brahma {
                    let advanced = |p: usize| {
                        if p == RAHU || p == KETU {
                            30.0 - self.degrees[p]
                        } else {
                            self.degrees[p]
                        }
                    };
                    return if advanced(a) < advanced(b) { b } else { a };
                }
                if self.colord_count(a, own) >= self.colord_count(b, own) {
                    a
                } else {
                    b
                }
            }
        }
    }

    /// The lord of a sign under a rule set (Scorpio and Aquarius by co-lord, or
    /// as set by hand — except under Brahma's rules, which JHora's dialog
    /// doesn't reach).
    pub fn lord(&self, sign: usize, rules: CoLordRules) -> usize {
        let set = match sign {
            AQUARIUS => self.overrides.aquarius_lord,
            SCORPIO => self.overrides.scorpio_lord,
            _ => None,
        };
        match set {
            Some(l) if rules != CoLordRules::Brahma => l,
            _ => self.computed_lord(sign, rules),
        }
    }

    /// The lord by the rules alone (the sign comparison always uses these).
    fn computed_lord(&self, sign: usize, rules: CoLordRules) -> usize {
        match sign {
            AQUARIUS => self.co_lord(SATURN, RAHU, rules),
            SCORPIO => self.co_lord(MARS, KETU, rules),
            s => LORD[s],
        }
    }

    /// The stronger of two signs (JHora's comparison; ties go to `a`):
    /// 1. more planets; 2. more of Mercury, Jupiter and the lord joining or
    ///    aspecting it; 3. more exalted planets; 4. fewer debilitated ones;
    /// 5. its lord in a sign of the opposite oddity; 6. dual over fixed over
    /// movable; 7. its lord further advanced in its sign (nodes counted back).
    pub fn stronger(&self, a: usize, b: usize) -> usize {
        if (a + 6) % 12 == b {
            if let Some(w) = self.overrides.stronger[a % 6] {
                return w;
            }
        }
        self.stronger_ordered(a, b, true)
    }

    /// The same comparison with the Mercury/Jupiter/lord score moved after the
    /// exaltation and debilitation counts (JHora's ordering for the Atma Karaka
    /// Kendradi dasa).
    pub fn stronger_exaltation_first(&self, a: usize, b: usize) -> usize {
        self.stronger_ordered(a, b, false)
    }

    fn stronger_ordered(&self, a: usize, b: usize, score_first: bool) -> usize {
        let by = |x: usize, y: usize, prefer_more: bool| -> Option<usize> {
            match x.cmp(&y) {
                std::cmp::Ordering::Greater => Some(if prefer_more { a } else { b }),
                std::cmp::Ordering::Less => Some(if prefer_more { b } else { a }),
                std::cmp::Ordering::Equal => None,
            }
        };
        if let Some(w) = by(self.planets_in(a), self.planets_in(b), true) {
            return w;
        }
        let score = |x: usize, y: usize| {
            by(
                self.aspect_score(x) as usize,
                self.aspect_score(y) as usize,
                true,
            )
        };
        if score_first {
            if let Some(w) = score(a, b) {
                return w;
            }
        }
        let exalted_in = |s: usize| {
            (0..9)
                .filter(|&p| self.signs[p] == s && EXALTATION[p] == s)
                .count()
        };
        if let Some(w) = by(exalted_in(a), exalted_in(b), true) {
            return w;
        }
        let debilitated_in = |s: usize| {
            (0..9)
                .filter(|&p| self.signs[p] == s && DEBILITATION[p] == s)
                .count()
        };
        if let Some(w) = by(debilitated_in(a), debilitated_in(b), false) {
            return w;
        }
        if !score_first {
            if let Some(w) = score(a, b) {
                return w;
            }
        }
        let (la, lb) = (
            self.computed_lord(a, CoLordRules::General),
            self.computed_lord(b, CoLordRules::General),
        );
        let odd_placed = |lord: usize, sign: usize| (self.signs[lord] % 2 != sign % 2) as usize;
        if let Some(w) = by(odd_placed(la, a), odd_placed(lb, b), true) {
            return w;
        }
        if let Some(w) = by(a % 3, b % 3, true) {
            return w;
        }
        let advanced = |lord: usize| {
            let d = self.degrees[lord];
            if lord == RAHU || lord == KETU {
                30.0 - d
            } else {
                d
            }
        };
        if advanced(la) < advanced(lb) {
            b
        } else {
            a
        }
    }

    /// The stronger of two planets (JHora): exalted, then not debilitated, then
    /// in moolatrikona, then in own sign (Rahu owns Aquarius, Ketu Scorpio),
    /// then further advanced in its sign (nodes counted back); ties to `a`.
    pub fn stronger_planet(&self, a: usize, b: usize) -> usize {
        const MOOLATRIKONA: [usize; 9] = [4, 1, 0, 5, 8, 6, 10, 5, 11];
        let own = |p: usize| {
            let s = self.signs[p];
            LORD[s] == p || (s == AQUARIUS && p == RAHU) || (s == SCORPIO && p == KETU)
        };
        let tests: [&dyn Fn(usize) -> bool; 4] = [
            &|p| self.exalted(p),
            &|p| !self.debilitated(p),
            &|p| self.signs[p] == MOOLATRIKONA[p],
            &own,
        ];
        for t in tests {
            match (t(a), t(b)) {
                (true, false) => return a,
                (false, true) => return b,
                _ => {}
            }
        }
        let advanced = |p: usize| {
            if p == RAHU || p == KETU {
                30.0 - self.degrees[p]
            } else {
                self.degrees[p]
            }
        };
        if advanced(a) < advanced(b) {
            b
        } else {
            a
        }
    }

    /// JHora's direction override for counting from a sign: `Some(true)` —
    /// forced forward (Saturn there), `Some(false)` — reversed (Ketu there,
    /// or both with Ketu the stronger), `None` — no override.
    pub fn direction_override(&self, sign: usize) -> Option<bool> {
        if let Some(e) = self.overrides.exception[sign] {
            return match e {
                Exception::None => None,
                Exception::Saturn => Some(true),
                Exception::Ketu => Some(false),
            };
        }
        self.computed_direction_override(sign)
    }

    /// The Saturn/Ketu exception from the chart alone.
    pub fn computed_direction_override(&self, sign: usize) -> Option<bool> {
        match (self.signs[SATURN] == sign, self.signs[KETU] == sign) {
            (false, false) => None,
            (false, true) => Some(false),
            (true, false) => Some(true),
            (true, true) => Some(self.stronger_planet(SATURN, KETU) != KETU),
        }
    }

    /// The stronger of a sign and its 7th — JHora tabulates it for the lower
    /// sign of each pair, so a tie goes to the sign among Aries..Virgo.
    pub fn stronger_of_axis(&self, sign: usize) -> usize {
        let low = sign % 6;
        self.stronger(low, low + 6)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SUN: usize = 0;

    fn chart(signs: [usize; 9]) -> Placements {
        Placements::new(signs, [15.0; 9])
    }

    #[test]
    fn rasi_drishti() {
        assert!(joins_or_aspects(0, 4)); // Aries → Leo
        assert!(!joins_or_aspects(0, 1)); // not the adjacent Taurus
        assert!(joins_or_aspects(2, 5)); // Gemini ↔ Virgo
        assert!(!joins_or_aspects(0, 3)); // movable ↛ movable
        assert!(joins_or_aspects(7, 7));
    }

    #[test]
    fn stronger_by_planets_then_rules() {
        // Two planets in Aries, none in Libra.
        let c = chart([0, 0, 5, 5, 5, 3, 3, 4, 10]);
        assert_eq!(c.stronger(0, 6), 0);
        assert_eq!(c.stronger_of_axis(6), 0);
        // Equal (none in either) — later rules decide but always pick one of them.
        let w = c.stronger(1, 7);
        assert!(w == 1 || w == 7);
    }

    #[test]
    fn co_lord_in_own_sign_defers() {
        // Saturn in Aquarius, Rahu elsewhere: Rahu rules Aquarius (all rule sets).
        let mut s = [1; 9];
        s[SATURN] = AQUARIUS;
        s[RAHU] = 3;
        let c = chart(s);
        for r in [
            CoLordRules::General,
            CoLordRules::KnRao,
            CoLordRules::Parasara,
        ] {
            assert_eq!(c.lord(AQUARIUS, r), RAHU);
        }
    }

    #[test]
    fn kn_rao_co_lord_by_company_then_degree() {
        let mut s = [1; 9];
        s[MARS] = 4;
        s[KETU] = 9;
        s[SUN] = 9; // Ketu has company
        let mut c = chart(s);
        assert_eq!(c.lord(SCORPIO, CoLordRules::KnRao), KETU);
        c.signs[SUN] = 1;
        c.degrees[MARS] = 10.0;
        c.degrees[KETU] = 20.0;
        assert_eq!(c.lord(SCORPIO, CoLordRules::KnRao), KETU);
    }
}
