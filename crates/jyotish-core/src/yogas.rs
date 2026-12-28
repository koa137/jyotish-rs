//! Yogas as Jagannatha Hora finds them: its ten groups (Pancha Mahapurusha,
//! solar, lunar, Nabhasa, other, raja, raja sambandha, dhana, daridra and
//! pravrajya), with JHora's names, definitions and results. Each check
//! follows JHora's own test, including where that test is looser or stricter
//! than the definition it prints: "aspect" is rasi drishti, which counts a
//! shared sign; benefics are always Moon, Mercury, Jupiter and Venus.
//!
//! Houses and conjunctions go by sign, or by bhava when the chart carries its
//! [`ChalitPlaces`]; [`compare_houses`] finds which of the two each yoga holds in.
//!
//! Bodies use JHora's numbering here: 0 lagna, 1 Sun … 9 Ketu.
//!
//! B.V. Raman's *Three Hundred Important Combinations* is appended by
//! [`crate::raman`], which reuses the helpers here.

use crate::bhava_chalit;

/// Sign lords Aries..Pisces (JHora's table; Mars for Scorpio, Saturn for
/// Aquarius).
pub(crate) const LORDS: [usize; 12] = [3, 6, 4, 2, 1, 4, 6, 3, 5, 7, 7, 5];
/// Exaltation, debilitation and moolatrikona signs by body (index 0 unused).
pub(crate) const EXALT: [usize; 10] = [12, 0, 1, 9, 5, 3, 11, 6, 2, 8];
pub(crate) const DEBIL: [usize; 10] = [12, 6, 7, 3, 11, 9, 5, 0, 8, 2];
const MT: [usize; 10] = [12, 4, 1, 0, 5, 8, 6, 10, 5, 11];
/// Natural relationship [body-1][other-1]: 0 self, 2 friend, 3 neutral, 4 enemy.
pub(crate) const NATURAL: [[u8; 9]; 9] = [
    [0, 2, 2, 3, 2, 4, 4, 4, 4],
    [2, 0, 3, 2, 3, 3, 3, 4, 4],
    [2, 2, 0, 4, 2, 3, 3, 4, 2],
    [2, 4, 3, 0, 3, 2, 3, 3, 3],
    [2, 2, 2, 4, 0, 4, 3, 3, 3],
    [4, 4, 3, 2, 3, 0, 2, 2, 2],
    [4, 4, 4, 2, 3, 2, 0, 2, 4],
    [4, 4, 4, 3, 3, 2, 2, 0, 2],
    [4, 4, 4, 3, 3, 2, 2, 0, 2],
];
const BENEFICS: [usize; 4] = [2, 4, 5, 6];
const MALEFICS: [usize; 5] = [1, 3, 7, 8, 9];
pub(crate) const NAMES: [&str; 10] =
    ["Lagna", "Sun", "Moon", "Mars", "Mercury", "Jupiter", "Venus", "Saturn", "Rahu", "Ketu"];

/// The chart a yoga search reads: signs (0 = Aries) of the lagna then
/// Sun..Ketu in the vargas JHora's checks use, and a few special points.
#[derive(Debug, Clone)]
pub struct YogaChart {
    pub d1: [usize; 10],
    pub d9: [usize; 10],
    pub d2: [usize; 10],
    pub d3: [usize; 10],
    pub d12: [usize; 10],
    pub d30: [usize; 10],
    /// The lagna's degree within its sign.
    pub lagna_degree: f64,
    /// Arudha lagna and the 9th house's arudha (bhagyapada).
    pub arudha_lagna: usize,
    pub a9: usize,
    pub hora_lagna: usize,
    pub ghati_lagna: usize,
    /// Atma, amatya, pitri and putra karakas as bodies (1 Sun … 9 Ketu);
    /// `None` where the karaka scheme has no such karaka.
    pub ak: usize,
    pub amk: usize,
    pub pik: Option<usize>,
    pub pk: Option<usize>,
    /// Longitudes of the lagna then Sun..Ketu in the chart read (the varga's
    /// own longitudes for a divisional chart).
    pub lons: [f64; 10],
    /// The native's sex, when recorded.
    pub sex: Option<Sex>,
    /// Born between sunrise and sunset.
    pub day_birth: bool,
    /// The Moon's longitude less the Sun's, 0..360: waxing below 180.
    pub moon_phase: f64,
    /// Gulika's and Maandi's signs.
    pub gulika: usize,
    pub mandi: usize,
    /// Dasavarga Vaiseshikamsa counts by body (index 0 unused): in how many
    /// of the ten vargas it holds own, exaltation or moolatrikona sign.
    pub dasavarga: [u8; 10],
    /// Shashtiamsa (D60) division, 1..=60 in Parasara's odd-sign order, of
    /// the lagna then Sun..Ketu by their rasi longitudes.
    pub d60: [u8; 10],
    /// Combust and retrograde, by body (index 0 unused).
    pub combust: [bool; 10],
    pub retro: [bool; 10],
    /// The arudha of the 12th house (Upapada) in the chart read.
    pub a12: usize,
    /// Read houses and conjunctions from the bhava chalit instead of the
    /// signs; `None` reads whole-sign houses.
    pub chalit: Option<ChalitPlaces>,
}

/// Chalit houses (0 = the 1st) counted from the lagna.
///
/// With these, a planet's house is its bhava, planets are together when they
/// share a bhava, and houses from another planet are equal houses with that
/// planet in the middle of the 1st. Dignity, lordship, exchange and aspects
/// stay with the signs, as do the arudhas, which have no degree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChalitPlaces {
    /// The lagna (always 0) then Sun..Ketu.
    pub bodies: [usize; 10],
    pub gulika: usize,
    pub mandi: usize,
    pub hora_lagna: usize,
    pub ghati_lagna: usize,
}

/// The native's sex.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sex {
    Male,
    Female,
}

/// A yoga present in the chart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Yoga {
    /// JHora's group, e.g. "Nabhasa".
    pub group: &'static str,
    pub name: String,
    pub definition: String,
    pub result: String,
    /// The planets named as forming it (may be empty).
    pub planets: Vec<&'static str>,
    /// Where the yoga comes from: "JHora", or "Raman 114" for combination 114
    /// of Raman's *Three Hundred Important Combinations*.
    pub source: String,
    /// The JHora yoga this one restates with a different definition, so the
    /// two can be told apart; `None` for JHora's own and for yogas only one
    /// catalogue has.
    pub differs_from: Option<&'static str>,
}

pub const GROUPS: [&str; 11] = [
    "", "Pancha Mahapurusha", "Solar", "Lunar", "Nabhasa", "Other", "Raja", "Raja Sambandha", "Dhana", "Daridra",
    "Pravrajya",
];
/// JHora's yoga texts by (group, index): name, definition, result.
const TEXTS: &[(u8, u8, &str, &str, &str)] = &[
    (1, 0, "Hamsa", "Jupiter in a kendra in moolatrikona or own or exaltation sign", "Spiritual, pious and respected"),
    (1, 1, "Malavya", "Venus in a kendra in moolatrikona or own or exaltation sign", "Enjoys luxuries, happy"),
    (1, 2, "Bhadra", "Mercury in a kendra in moolatrikona or own or exaltation sign", "Learned, cheerful, helps relatives"),
    (1, 3, "Ruchaka", "Mars in a kendra in moolatrikona or own or exaltation sign", "Natural leader, enterprising and bold"),
    (1, 4, "Sasa", "Saturn in a kendra in moolatrikona or own or exaltation sign", "Wandering leader of free spirit"),
    (2, 0, "Ubhayachara", "Planets other than Moon in 2nd and 12th from Sun", "Enjoys comforts, king or an equal"),
    (2, 1, "Vesi", "Planets other than Moon in 2nd from Sun", "Balanced, truthful and happy"),
    (2, 2, "Vosi", "Planets other than Moon in 12th from Sun", "Skillful, charitable and learned"),
    (2, 3, "Nipuna (Budha-Aditya)", "Sun and Mercury together or in mutual 7ths", "Skillful, expert, well-known and respected"),
    (3, 0, "Duradhara", "Planets other than Sun in 2nd and 12th from Moon", "Enjoys comforts, king or an equal"),
    (3, 1, "Sunaphaa", "Planets other than Sun in 2nd from Moon", "Intelligent, wealthy and famous"),
    (3, 2, "Anaphaa", "Planets other than Sun in 12th from Moon", "Comforts, good looks and character"),
    (3, 3, "Kemadruma", "2nd/12th from Moon empty (Sun exempt) and kendras empty (Moon exempt)", "Unlucky, poor and unintelligent"),
    (3, 4, "Chandra-Mangala", "Moon and Mars together or in mutual 7ths", "Worldly wise and materially successful"),
    (3, 5, "Gaja-Kesari", "Moon and Jupiter in mutual kendras", "Famous and virtuous"),
    (3, 6, "Adhi yoga", "Benefics in 6th, 7th and 8th from Moon", "King, minister or an army chief"),
    (4, 0, "Rajju", "7 planets in chara rasis (movable signs)", "Traveller, cruel, flourishes abroad"),
    (4, 1, "Musala", "7 planets in sthira rasis (fixed signs)", "Honorable, wise, wealthy and famous"),
    (4, 2, "Nala", "7 planets in dwiswabhava rasis (dual signs)", "Skillful, weak, accumulator of wealth"),
    (4, 3, "Maalaa", "Benefics in 3 kendras", "Happy, comforts and luxuries"),
    (4, 4, "Sarpa", "Malefics in 3 kendras", "Miserable, unhappy, cruel and dependent on others"),
    (4, 5, "Gola", "Seven planets in 1 rasi", "Strong, poor, dirty, uneducated and sad"),
    (4, 6, "Yuga", "Seven planets in 2 rasis", "Heretic, irreligious, poor, unhappy and discarded"),
    (4, 7, "Soola", "Seven planets in 3 rasis", "Sharp, lazy, violent, valiant and poor"),
    (4, 8, "Kedaara", "Seven planets in 4 rasis", "Happy, wealthy, helpful and may be an agriculturalist"),
    (4, 9, "Paasa", "Seven planets in 5 rasis", "Talkative, characterless, may be imprisoned"),
    (4, 10, "Daama/Daamini", "Seven planets in 6 rasis", "Rich, famous, helpful, many children"),
    (4, 11, "Veena", "Seven planets in 7 rasis", "Wealthy, skillful, leader, likes music"),
    (4, 12, "Gadaa", "7 planets in two successive kendras", "Wealth, gold, rituals, knowledge of sciences"),
    (4, 13, "Sakata", "7 planets in 1st/7th houses", "Diseases, suffering and foolish"),
    (4, 14, "Vihanga", "7 planets in 4th/10th houses", "Messenger, likes sex, quarrels"),
    (4, 15, "Sringaataka", "7 planets in konas from lagna", "Happy, noble wife, wealthy, liked by kings, dislikes women"),
    (4, 16, "Hala", "7 planets in mutual konas, but not konas from lagna", "Farmer, heavy appetite, poor, worried, deserted by friends"),
    (4, 17, "Vajra", "Benefics in 1st and 7th and malefics in 4th and 10th", "Valiant fighter, fortunate, no desires, happy in early and late parts of life"),
    (4, 18, "Yava", "Malefics in 1st and 7th and benefics in 4th and 10th", "Religious, wealthy, good children, charitable, strong-minded, happy in middle part of life"),
    (4, 19, "Kamala", "7 planets in kendras", "King, strong character, famous, long-lived, pure, good deeds"),
    (4, 20, "Vaapi", "7 planets in panapharas or 7 planets in apoklimas", "king, comforts, mind capable of amassing wealth"),
    (4, 21, "Yoopa", "7 planets in 1st, 2nd, 3rd and 4th houses", "Religious, spiritual and knowledge of rituals"),
    (4, 22, "Sara", "7 planets in 4th, 5th, 6th and 7th houses", "Makes arrows, hunts, tortures, heads prisons"),
    (4, 23, "Sakti", "7 planets in 7th, 8th, 9th and 10th houses", "Long-lived, unhappy, poor, lazy and sharp mind in wars"),
    (4, 24, "Danda", "7 planets in 10th, 11th, 12th and 1st houses", "Unhappy, serves mean people, loses wife, deserted by children"),
    (4, 25, "Naukaa", "7 planets in the 7 houses from 1st", "Well-known, many desires, wicked, rough and miserly"),
    (4, 26, "Koota", "7 planets in the 7 houses from 4th", "Liar, jailer, poor, cruel, lives in hills and forests"),
    (4, 27, "Chatra", "7 planets in the 7 houses from 7th", "Kind, helpful, intelligent, liked by kings, happy in early and late parts of life"),
    (4, 28, "Chaapa", "7 planets in the 7 houses from 10th", "Unfortunate, liar, thief, protector of secrets, wanders in forests"),
    (4, 29, "Ardha-Chandra", "7 planets in 7 houses from a panaphara/apoklima", "Army chief, liked by kings, good physique, strong, possesses gold and ornaments"),
    (4, 30, "Chakra", "7 planets in odd houses", "Great emeperor respected by many kings"),
    (4, 31, "Samudra", "7 planets in even houses", "Stable fortune and greatness, has wealth, gems and luxuries, likes people, soft-natured"),
    (5, 0, "Subha", "Benefics in 2nd and 12th houses", "Good looks, eloquence and character"),
    (5, 1, "Asubha", "Malefics in 2nd and 12th houses", "Desirous, sinful and enjoying the wealth of others"),
    (5, 2, "Guru-Mangala", "Jupiter and Mars together or in samasaptaka", "Righteous and energetic"),
    (5, 3, "Amala", "Only benefics in 10th from lagna/Moon", "Virtuous and has luxuries"),
    (5, 4, "Parvata", "kendras have benefics, 7th and 8th have no malefics", "Fortunate, charitable, eloquent, easy-going, famous"),
    (5, 5, "Kaahala", "Jupiter and 4th lord in mutual kendras, strong lagna lord", "Strong, bold, cunning, leads a large army"),
    (5, 6, "Kaahala", "The 4th lord is in own/exaltation sign and the 10th lord joins him", "Strong, bold, cunning, leads a large army"),
    (5, 7, "Chaamara", "Lagna lord exalted in a kendra and aspected by Jupiter", "Long-lived, scholarly, eloquent, learned in many arts"),
    (5, 8, "Chaamara", "Two benefics in 7th, 9th and 10th", "Long-lived, scholarly, eloquent, learned in many arts"),
    (5, 9, "Sankha", "The 5th and 6th lords in mutual kendras, strong lagna lord", "Wealth, good spouse and children, kind, pious, intelligent, long-lived"),
    (5, 10, "Sankha", "Lagna lord and 10th lord together in a movable sign, strong 9th lord", "Wealth, good spouse and children, kind, pious, intelligent, long-lived"),
    (5, 11, "Bheri", "Strong 9th lord and planets in 1st, 2nd, 7th and 12th houses", "Wealth, good spouse and children, fame, character, virtuous, religious"),
    (5, 12, "Bheri", "Jupiter, Venus and lagna lord in mutual kendras, strong 9th lord", "Wealth, good spouse and children, fame, character, virtuous, religious"),
    (5, 13, "Mridanga", "Planets in own/exaltation sign in kendras/konas and strong lagna lord", "King or an equal and happy"),
    (5, 14, "Sreenatha", "The 7th lord exalted in 10th, 10th lord with 9th lord", "A great king equal to Indra (king of Gods)"),
    (5, 15, "Matsya", "Benefics in 1st and 9th, non-empty 5th, malefics in 4th and 8th", "Kind, intelligent, seer, astrologer"),
    (5, 16, "Koorma", "Benefics in 5th/6th/7th in own/exaltation/friendly signs, malefics in 1st/3rd/11th in own/exaltation signs", "King, pious, happy, helpful and famous"),
    (5, 17, "Khadga", "Lagna lord in a kendra/kona, 2nd lord in 9th, 9th lord in 2nd", "Skillfull, learned, wealthy, happy, fortunate, intelligent, mighty"),
    (5, 18, "Kusuma", "Fixed lagna, Venus in a kendra, Moon in a kona with a benefic, Saturn in 10th", "King or an equal, charitable, endowed with pleasures and happiness"),
    (5, 19, "Kalanidhi", "Jupiter in 2nd conjoined or aspected by Mercury and Venus", "Character, happiness, health, wealth, learning, respect"),
    (5, 20, "Kalpadruma/Parijata", "Lagna lord, his disposior, latter's rasi & navamsa dispositors are all in own/exaltation sign or kendra/kona", "King, principled, warrior, prosperous, strong, kind"),
    (5, 21, "Lagnaadhi", "Benefics and no malefics in 7th and 8th", "A great person, learned and happy"),
    (5, 22, "Kulavardhana", "All planets in the 5th house from lagna or Moon or Sun", "Happy, wealthy and brings name to lineage and community"),
    (5, 23, "Go", "Lagna lord exalted, Jupiter in moolatrikona with 2nd lord", "Wealthy, respected, from a good family"),
    (5, 24, "Vidyut", "The 11th lord in exaltation with Venus in a kendra from lagna lord", "Wealthy, pleasure-loving, charitable"),
    (5, 25, "Chaapa", "The 4th lord in 10th, the 10th lord in 4th, exalted lagna lord", "Works for a king, commands a lot of wealth"),
    (5, 26, "Pushkala", "Lagna lord and Moon together, their dispositor in a kendra or own/adhimitra sign, lagna occupied", "Eloquent, wealthy, famous, respected by kings"),
    (5, 27, "Makuta", "Jupiter in 9th from 9th lord, benefic in 9th from Jupiter, Saturn in 10th", "Powerful leader of men, manages unruly activities"),
    (5, 28, "Jaya", "Exalted 10th lord and debilitated 6th lord", "Happy, successful, victorious over enemies, long-lived"),
    (5, 29, "Harsha", "The 6th lord in the 6th house", "Happy, strong, good-natured, invincible"),
    (5, 30, "Sarala", "The 8th lord in the 8th house", "Long-lived, fearless, learned, celebrated, prosperous"),
    (5, 31, "Vimala", "The 12th lord in the 12th house", "Noble, frugal, happy and independent"),
    (5, 32, "Tapaswi", "Venus, Saturn and Ketu together or aspecting each other", "Tapas (austere pursuit), a dedicated and selfless pursuit"),
    (5, 33, "Tapaswi", "Venus, Saturn and Ketu in mutual konas", "Tapas (austere pursuit), a dedicated and selfless pursuit"),
    (5, 34, "Sadhu", "Only benefics in the 3rd and 6th from AL", "A saintly person"),
    (5, 35, "Hari", "Benefics in 2nd, 12th and 8th from the 2nd lord", "Happy, learned, blessed with wealth and children"),
    (5, 36, "Hara", "Benefics in 4th, 9th and 8th from the 7th lord", "Happy, learned, blessed with wealth and children"),
    (5, 37, "Brahma", "Benefics in 4th, 10th and 11th from the 1st lord", "Happy, learned, blessed with wealth and children"),
    (5, 38, "Brahma (2)", "Jupiter, Venus, Mercury in kendras from 9th lord, 11th lord, 1st/10th lord (respectively)", "Happy, learned, blessed with wealth and children"),
    (5, 39, "Vishnu", "The 9th lord, 10th lord and navamsa lord of 9th lord conjoin in 2nd", "Fortunate, learned, long-lived, liked by kings, worshipper of Vishnu"),
    (5, 40, "Siva", "The 5th lord in 9th, 9th lord in 10th, 10th lord in 5th", "Wise, virtuous, conqueror, army chief or businessman"),
    (5, 41, "Trilochana", "Sun, Moon and Mars in mutual konas", "Victorious over enemies, wealthy, intelligent, long-lived"),
    (5, 42, "Gouri", "Navamsa lord of 10th lord is exalted in 10th with lagna lord", "Virtuous, religious, happy, from a respectable family"),
    (5, 43, "Chandika", "Fixed lagna aspected by 6th lord, Sun joining navamsa lords of 6th and 9th lords", "Aggressive, charitable, wealthy, famous, long-lived"),
    (5, 44, "Lakshmi", "The 9th lord in a kendra in own/exaltation sign, strong lagna lord", "Wealth, good looks, character, fame, many children"),
    (5, 45, "Saarada", "Merc/Jup in a kona from Moon, Mars in 11th, Sun in Leo, Merc in a quad, 10th lord in 5th", "Happy, learned, principled, wealth, good spouse and children, liked by kings, tapaswi"),
    (5, 46, "Bhaarathi", "Navamsa dispositor of 2nd lord is exalted and joins 9th lord", "Intelligent, religious, good-looking, famous"),
    (5, 47, "Bhaarathi", "Navamsa dispositor of 5th lord is exalted and joins 9th lord", "Intelligent, religious, good-looking, famous"),
    (5, 48, "Bhaarathi", "Navamsa dispositor of 11th lord is exalted and joins 9th lord", "Intelligent, religious, good-looking, famous"),
    (5, 49, "Saraswati", "Mercury, Jupiter and Venus in kendras/konas/2nd, Jupiter in own/exaltation/friendly sign", "Very learned, skillful, intelligent, famous, praised"),
    (5, 50, "Amsavatara", "Jupiter, Venus and exalted Saturn in kendras", "Unsullied reputation, king or an equal, learned, pleasure-loving"),
    (5, 51, "Devendra", "Fixed lagna, exchange between 2nd, 10th lords and also 1st, 11th lords", "Handsome, romantic, famous, leader of men, long-lived"),
    (5, 52, "Indra", "The 5th lord in 11th, the 11th lord in 5th with Moon", "Bold, famous and long-lived"),
    (5, 53, "Ravi", "Sun in 10th, 10th lord in 3rd with Saturn", "Learned, passionate and respected by kings"),
    (5, 54, "Bhaaskara", "Sun in 2nd, Mercury in 3rd and Jupiter in 5th/9th, all from Moon", "Wealthy, valorous, aristocratic, learned in sastras, astrology and music"),
    (5, 55, "Vasumati", "Many benefics in upachayas", "Abundant wealth"),
    (5, 56, "Gandharva", "Exalted Sun, Moon in 9th, 10th lord in a kona from 7th, lagna lord conjoined/aspected by Jupiter", "Skillful and famous in fine arts"),
    (6, 0, "Yogakaraka", "Same planet owns a kendra and a kona", "Success and achievements"),
    (6, 1, "Raja/Lakshmi", "Conjunction, aspect or exchange of 1st/9th lords", "Fortunate and high achiever"),
    (6, 2, "Raja/Dharma-Karmadhipati", "Conjunction, aspect or exchange of 9th/10th lords", "Dutiful and high achiever"),
    (6, 3, "Rajayoga", "Conjunction, aspect or exchange of kendra/kona lords", "Successful and high achievements"),
    (6, 4, "Raja (AK-PK)", "Atma karaka and putra karaka together or in 1st/5th", "Loyal following and power"),
    (6, 5, "Raja (AK-PiK)", "Atma karaka and pitru karaka together or in 1st/5th", "Power and favors from authorities"),
    (6, 6, "Maha Yogada", "Associated with lagna, GL and HL (by aspect, conjunction or ownership)", "Power, authority and wealth"),
    (6, 7, "Yogada (GL)", "Associated with lagna and GL (by aspect, conjunction or ownership)", "Power and authority"),
    (6, 8, "Yogada (HL)", "Associated with lagna and HL (by aspect, conjunction or ownership)", "Wealth and prosperity"),
    (6, 9, "Rajayoga", "Atma karaka and 9th lord in lagna, 5th or 7th", "Successful and high achivements"),
    (6, 10, "Rajayoga", "Benefics in 2nd, 4th and 5th from atma karaka and lagna lord", "Successful and high achievements"),
    (6, 11, "Rajayoga", "All benefics in kendras and all malefics in 3rd, 6th and 11th", "Becomes a king even if from a lowly family"),
    (6, 12, "Rajayoga", "Lagna lord aspects lagna from own/exaltation sign and 6th/8th/12th lord is debilitated", "Successful and high achivements"),
    (6, 13, "Rajayoga", "The 5th lord joins lagna lord or 9th lord in 1st/4th/10th", "Becomes a king"),
    (6, 14, "Rajayoga", "The 5th and 9th lords in conjunction or samasaptaka, lagna lord aspecting lagna", "Prosperous and successful"),
    (6, 15, "Rajayoga", "The 5th and 9th lords in conjunction or samasaptaka", "Prosperous"),
    (6, 16, "Rajayoga", "Four or more planets in moolatrikona or exaltation signs", "Becomes a king even if from a lowly family"),
    (6, 17, "Viparita Raja Yoga", "6th lord in 8th or 12th", "Success after pressures or someone else's losses"),
    (6, 18, "Viparita Raja Yoga", "8th lord in 6th or 12th", "Success after pressures or someone else's losses"),
    (6, 19, "Viparita Raja Yoga", "12th lord in 6th or 8th", "Success after pressures or someone else's losses"),
    (6, 20, "Viparita Raja Yoga", "The 6th, 8th and 12th lords in conjunction or samasaptaka", "Success after pressures or someone else's losses"),
    (6, 21, "Viparita Raja Yoga", "The 6th and 8th lords in conjunction or samasaptaka", "Success after pressures or someone else's losses"),
    (6, 22, "Viparita Raja Yoga", "The 6th and 12th lords in conjunction or samasaptaka", "Success after pressures or someone else's losses"),
    (6, 23, "Viparita Raja Yoga", "The 8th and 12th lords in conjunction or samasaptaka", "Success after pressures or someone else's losses"),
    (6, 24, "Rajayoga", "Same planet aspecting lagna in D-1, D-9, D-2, D-3, D-12, D-30", "Success and high achievements"),
    (7, 0, "Raja Sambandha", "Amatya karaka conjoining/aspecting 10th lord", "Important person in a king's court"),
    (7, 1, "Raja Sambandha", "Dispositor of amatya karaka conjoining/aspecting 10th lord", "Important person in a king's court"),
    (7, 2, "Raja Sambandha", "Atma karaka and amatya karaka conjoining", "Very intelligent minister"),
    (7, 3, "Raja Sambandha", "Amatya karaka in own sign or exaltation sign", "An intelligent minister"),
    (7, 4, "Raja Sambandha", "Amatya karaka in a kona", "A famous minister"),
    (7, 5, "Raja Sambandha", "Amatya karaka in a kendra/kona from atma karaka", "An associate liked by a king"),
    (7, 6, "Raja Sambandha", "Malefics in 3rd/6th from lagna, arudha lagna and atma karaka", "Powerful chief of army"),
    (7, 7, "Raja Sambandha", "Atma karaka in own/exaltation sign in a kendra/kona, aspected by 9th lord", "A fortunate minister"),
    (7, 8, "Raja Sambandha", "Atma karaka in lagna with a benefic and Moon in atmakaraka's sign", "Becomes a minister at an old age"),
    (7, 9, "Raja Sambandha", "Atma karaka in 5th, 7th, 9th or 10th with a benefic", "Association with and money from kings"),
    (7, 10, "Raja Sambandha", "Atma karaka in the 9th and bhagyapada in lagna", "Fortunate and associates with kings"),
    (7, 11, "Raja Sambandha", "Lagna lord in 10th and 10th lord in lagna", "Powerful and associated with kings"),
    (7, 12, "Raja Sambandha", "Moon and Venus in the 4th from atma karaka", "Royal insignia"),
    (7, 13, "Raja Sambandha", "Atma karaka with 5th lord in a kendra or a kona", "A king's friend"),
    (7, 14, "Raja Sambandha", "Lagna lord with 5th lord in a kendra or a kona", "A king's friend"),
    (9, 0, "Daridra", "Lagna lord in 12th and 12th lord in lagna, with maraka aspect on atleast one", "Poverty"),
    (9, 1, "Daridra", "Lagna lord in 6th and 6th lord in lagna, with maraka aspect on atleast one", "Poverty"),
    (9, 2, "Daridra", "Lagna lord in 8th with maraka aspect, lagna/Moon with Ketu", "Poverty"),
    (9, 3, "Daridra", "Lagna lord in a dusthana with a malefic, 2nd lord in neecha or enemy's sign", "Even a royal scion becomes poor"),
    (9, 4, "Daridra", "The 5th lord in 6th, 9th lord in 12th, with maraka aspects", "Poverty"),
    (9, 5, "Daridra", "Malefics in lagna with maraka aspect, without 9th/10th lord in lagna", "Poverty"),
    (10, 0, "Parivraja/Pravrajya", "Moon and Saturn together in arudha lagna", "Renunciation and an austere life"),
    (10, 1, "Parivraja/Pravrajya", "Moon and Saturn together aspecting arudha lagna", "Inclination to renounce material comforts"),
    (10, 2, "Parivraja/Pravrajya", "The 10th lord in a kendra/kona with atleast 4 other planets", "Ascetic who attains emancipation"),
    (10, 3, "Parivraja/Pravrajya", "Lagna at the end of a sign with a benefic in it, Jupiter in a kendra/kona", "An ascetic who attains emancipation"),
    (10, 4, "Parivraja/Pravrajya", "Moon in Saturn's drekkana, aspected in rasi by Saturn and Mars", "An ascetic"),
    (10, 5, "Parivraja/Pravrajya", "Moon in a navamsa of Mars, aspected in rasi by Saturn", "An ascetic"),
    (10, 6, "Parivraja/Pravrajya", "Moon's dispositor aspected only by Saturn", "An ascetic"),
];

fn text(group: u8, idx: u8) -> (&'static str, &'static str, &'static str) {
    TEXTS.iter().find(|t| t.0 == group && t.1 == idx).map(|t| (t.2, t.3, t.4)).unwrap_or(("", "", ""))
}

/// Whether `p` owns `sign` (Rahu co-owns Aquarius, Ketu Scorpio).
pub(crate) fn owns(p: usize, sign: usize) -> bool {
    LORDS[sign] == p || (sign == 10 && p == 8) || (sign == 7 && p == 9)
}

/// Rasi drishti from sign `a` onto sign `b`; JHora counts the same sign.
fn rasi_drishti(a: usize, b: usize) -> bool {
    if a == b {
        return true;
    }
    let adjacent = (a + 1) % 12 == b || (b + 1) % 12 == a;
    match a % 3 {
        0 => b % 3 == 1 && !adjacent,
        1 => b.is_multiple_of(3) && !adjacent,
        _ => b % 3 == 2,
    }
}

/// Graha drishti of body `p` from sign `from` onto sign `to` (7th for all;
/// Mars 4/8, Jupiter 5/9, Saturn 3/10, Rahu 5/9/2; Ketu none).
pub(crate) fn graha_drishti(p: usize, from: usize, to: usize) -> bool {
    if p == 9 {
        return false;
    }
    let d = (to + 12 - from) % 12;
    d == 6
        || match p {
            3 => d == 3 || d == 7,
            5 => d == 4 || d == 8,
            7 => d == 2 || d == 9,
            8 => d == 4 || d == 8 || d == 1,
            _ => false,
        }
}

/// Signs counted forward from `a` to `b` (0 = same sign).
pub(crate) fn rel(a: usize, b: usize) -> usize {
    (b + 12 - a) % 12
}

pub(crate) struct Ctx<'a> {
    pub(crate) c: &'a YogaChart,
    /// The sign each body is in: dignity, dispositors and aspects.
    pub(crate) s: [usize; 10],
    /// The sign whose house each body occupies: its own sign, or in the
    /// chalit the sign of its bhava. Houses and conjunctions read this.
    pub(crate) at: [usize; 10],
    pub(crate) gulika: usize,
    pub(crate) mandi: usize,
    hora_lagna: usize,
    ghati_lagna: usize,
    // Bodies in each house, by the house's sign (`at`).
    cnt7: [i32; 12],
    ben: [i32; 12],
    all9: [i32; 12],
    mal5: [i32; 12],
    out: Vec<Yoga>,
}

impl Ctx<'_> {
    pub(crate) fn lagna(&self) -> usize {
        self.s[0]
    }
    /// The sign `n` signs on from the lagna (0 = the lagna).
    pub(crate) fn h(&self, n: usize) -> usize {
        (self.s[0] + n) % 12
    }
    /// Lord of the `n`th house (1-based).
    pub(crate) fn lord_of(&self, n: usize) -> usize {
        LORDS[self.h(n - 1)]
    }
    pub(crate) fn house0(&self, b: usize) -> usize {
        rel(self.at[0], self.at[b])
    }
    /// Houses from body `a` to body `b` (0 = the 1st).
    pub(crate) fn from(&self, a: usize, b: usize) -> usize {
        if self.c.chalit.is_some() {
            bhava_chalit(self.c.lons[b], self.c.lons[a])
        } else {
            rel(self.s[a], self.s[b])
        }
    }
    /// In the same sign, or in the chalit the same bhava.
    pub(crate) fn together(&self, a: usize, b: usize) -> bool {
        self.at[a] == self.at[b]
    }
    /// Together, or aspecting by rasi drishti.
    pub(crate) fn aspects(&self, a: usize, b: usize) -> bool {
        self.touches(a, self.at[b], self.s[b])
    }
    /// Body `a` in the house of sign `place`, or aspecting `sign`.
    fn touches(&self, a: usize, place: usize, sign: usize) -> bool {
        self.at[a] == place || (self.s[a] != sign && rasi_drishti(self.s[a], sign))
    }
    /// How many of `list` are in the `off`th house (0 = the 1st) from `a`.
    fn count_from(&self, list: &[usize], a: usize, off: usize) -> i32 {
        list.iter().filter(|&&b| self.from(a, b) == off).count() as i32
    }
    /// How many of `list` are in `sign` itself, whatever their bhava.
    fn count_in_sign(&self, list: &[usize], sign: usize) -> i32 {
        list.iter().filter(|&&b| self.s[b] == sign).count() as i32
    }
    pub(crate) fn exalted(&self, b: usize) -> bool {
        EXALT[b] == self.s[b]
    }
    pub(crate) fn own_or_exalt(&self, b: usize) -> bool {
        owns(b, self.s[b]) || self.exalted(b)
    }
    pub(crate) fn kendra_kona(&self, b: usize) -> bool {
        let h = self.house0(b);
        h.is_multiple_of(3) || h.is_multiple_of(4)
    }
    /// JHora's compound relationship: 0 self, 1 adhimitra, 2 mitra, 3 sama,
    /// 4 satru, 5 adhisatru.
    pub(crate) fn compound(&self, p: usize, q: usize) -> u8 {
        if p == q {
            return 0;
        }
        let temp_friend = matches!(rel(self.s[p], self.s[q]), 1 | 2 | 3 | 9 | 10 | 11);
        match (NATURAL[p - 1][q - 1], temp_friend) {
            (2, true) => 1,
            (3, true) => 2,
            (4, true) | (2, false) => 3,
            (3, false) => 4,
            (4, false) => 5,
            _ => 0,
        }
    }
    /// In a friendly sign: natural friend of its dispositor, or adhimitra/mitra.
    pub(crate) fn friendly_sign(&self, b: usize) -> bool {
        let l = LORDS[self.s[b]];
        NATURAL[b - 1][l - 1] == 2 || matches!(self.compound(b, l), 1 | 2)
    }
    /// JHora's "strong": in a kendra/kona, own or exaltation sign, or a
    /// friend's sign.
    pub(crate) fn strong(&self, b: usize) -> bool {
        self.kendra_kona(b) || self.own_or_exalt(b) || self.friendly_sign(b)
    }
    /// A maraka (occupant or owner of the 2nd/7th from `sign`) aspecting it.
    fn maraka_on(&self, sign: usize) -> bool {
        let (second, seventh) = ((sign + 1) % 12, (sign + 6) % 12);
        (1..=9).any(|b| {
            let x = self.at[b];
            (x == second || x == seventh || owns(b, second) || owns(b, seventh)) && self.touches(b, sign, sign)
        })
    }
    fn bodies_where(&self, list: &[usize], f: impl Fn(usize) -> bool) -> Vec<usize> {
        list.iter().copied().filter(|&b| f(self.at[b])).collect()
    }
    fn add(&mut self, group: u8, idx: u8, planets: &[usize]) {
        let (name, def, result) = text(group, idx);
        self.push(group, name.into(), def.into(), result.into(), planets);
    }
    fn push(&mut self, group: u8, name: String, definition: String, result: String, planets: &[usize]) {
        let mut ps: Vec<&'static str> = Vec::new();
        for &p in planets {
            if (1..=9).contains(&p) && !ps.contains(&NAMES[p]) {
                ps.push(NAMES[p]);
            }
        }
        self.out.push(Yoga {
            group: GROUPS[group as usize],
            name,
            definition,
            result,
            planets: ps,
            source: "JHora".into(),
            differs_from: None,
        });
    }
    /// Append a yoga from another catalogue, under `group`, citing `source`.
    /// Mark the yoga just added as a restatement of JHora's `name`.
    pub(crate) fn mark_differs(&mut self, name: &'static str) {
        if let Some(y) = self.out.last_mut() {
            y.differs_from = Some(name);
        }
    }
    pub(crate) fn push_from(
        &mut self,
        source: String,
        group: &'static str,
        name: &str,
        definition: &str,
        result: &str,
        planets: &[usize],
    ) {
        let mut ps: Vec<&'static str> = Vec::new();
        for &p in planets {
            if (1..=9).contains(&p) && !ps.contains(&NAMES[p]) {
                ps.push(NAMES[p]);
            }
        }
        self.out.push(Yoga {
            group,
            name: name.into(),
            definition: definition.into(),
            result: result.into(),
            planets: ps,
            source,
            differs_from: None,
        });
    }
}

/// Every yoga JHora reports for the chart, in its order, then Raman's.
pub fn yogas(chart: &YogaChart) -> Vec<Yoga> {
    let s = chart.d1;
    let house_sign = |h: usize| (s[0] + h) % 12;
    let c = &chart.chalit;
    let place = |sign: usize, house: fn(&ChalitPlaces) -> usize| c.as_ref().map_or(sign, |c| house_sign(house(c)));
    let mut cx = Ctx {
        c: chart,
        s,
        at: c.map_or(s, |c| c.bodies.map(house_sign)),
        gulika: place(chart.gulika, |c| c.gulika),
        mandi: place(chart.mandi, |c| c.mandi),
        hora_lagna: place(chart.hora_lagna, |c| c.hora_lagna),
        ghati_lagna: place(chart.ghati_lagna, |c| c.ghati_lagna),
        cnt7: [0; 12],
        ben: [0; 12],
        all9: [0; 12],
        mal5: [0; 12],
        out: Vec::new(),
    };
    for b in 1..=9 {
        let x = cx.at[b];
        cx.all9[x] += 1;
        if b <= 7 {
            cx.cnt7[x] += 1;
        }
        if BENEFICS.contains(&b) {
            cx.ben[x] += 1;
        }
        if MALEFICS.contains(&b) {
            cx.mal5[x] += 1;
        }
    }
    mahapurusha(&mut cx);
    solar(&mut cx);
    lunar(&mut cx);
    nabhasa(&mut cx);
    other(&mut cx);
    raja(&mut cx);
    raja_sambandha(&mut cx);
    dhana(&mut cx);
    daridra(&mut cx);
    pravrajya(&mut cx);
    crate::raman::raman(&mut cx);
    cx.out
}

/// A yoga and the house reckonings it holds in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundYoga {
    pub yoga: Yoga,
    pub rasi: bool,
    pub chalit: bool,
}

/// The yogas found in either list, in catalogue order, each saying which it
/// came from. The same yoga formed by different planets is listed for each.
pub fn compare_houses(rasi: Vec<Yoga>, chalit: Vec<Yoga>) -> Vec<FoundYoga> {
    let mut out: Vec<FoundYoga> =
        rasi.into_iter().map(|yoga| FoundYoga { yoga, rasi: true, chalit: false }).collect();
    let mut next = 0;
    for yoga in chalit {
        if let Some(i) = out.iter().position(|f| !f.chalit && f.yoga == yoga) {
            out[i].chalit = true;
            next = i + 1;
        } else {
            // Beside the same group and catalogue, after what came before it.
            let same = |f: &FoundYoga| {
                f.yoga.group == yoga.group && (f.yoga.source == "JHora") == (yoga.source == "JHora")
            };
            let i = out.iter().rposition(same).map_or(next, |last| if next > last { last + 1 } else { next });
            out.insert(i, FoundYoga { yoga, rasi: false, chalit: true });
            next = i + 1;
        }
    }
    out
}

fn mahapurusha(cx: &mut Ctx) {
    // JHora takes own and exaltation signs only.
    let rules: [(usize, &[usize], u8); 5] =
        [(5, &[8, 11, 3], 0), (6, &[1, 6, 11], 1), (4, &[2, 5], 2), (3, &[0, 7, 9], 3), (7, &[9, 10, 6], 4)];
    for (b, signs, idx) in rules {
        if cx.house0(b).is_multiple_of(3) && signs.contains(&cx.s[b]) {
            cx.add(1, idx, &[b]);
        }
    }
}

/// Mars..Saturn in the 2nd and 12th from `from`.
fn flanking(cx: &Ctx, from: usize) -> (Vec<usize>, Vec<usize>) {
    let (mut second, mut twelfth) = (Vec::new(), Vec::new());
    for b in 3..=7 {
        match cx.from(from, b) {
            1 => second.push(b),
            11 => twelfth.push(b),
            _ => {}
        }
    }
    (second, twelfth)
}

fn solar(cx: &mut Ctx) {
    let (second, twelfth) = flanking(cx, 1);
    match (second.is_empty(), twelfth.is_empty()) {
        (false, false) => cx.add(2, 0, &[second, twelfth].concat()),
        (false, true) => cx.add(2, 1, &second),
        (true, false) => cx.add(2, 2, &twelfth),
        _ => {}
    }
    if cx.together(1, 4) || cx.from(1, 4) == 6 {
        cx.add(2, 3, &[1, 4]);
    }
}

fn lunar(cx: &mut Ctx) {
    let (second, twelfth) = flanking(cx, 2);
    match (second.is_empty(), twelfth.is_empty()) {
        (false, false) => cx.add(3, 0, &[second, twelfth].concat()),
        (false, true) => cx.add(3, 1, &second),
        (true, false) => cx.add(3, 2, &twelfth),
        // JHora tests the kendras from the lagna here.
        (true, true) => {
            if (1..=7).all(|b| b == 2 || !cx.house0(b).is_multiple_of(3)) {
                cx.add(3, 3, &[2]);
            }
        }
    }
    if cx.together(2, 3) || cx.from(2, 3) == 6 {
        cx.add(3, 4, &[2, 3]);
    }
    if cx.from(2, 5).is_multiple_of(3) {
        cx.add(3, 5, &[2, 5]);
    }
    let (mut good, mut bad) = (Vec::new(), 0);
    for b in 1..=7 {
        if matches!(cx.from(2, b), 5..=7) {
            if matches!(b, 4..=6) {
                good.push(b);
            } else {
                bad += 1;
            }
        }
    }
    if good.len() > 1 && bad <= good.len() {
        cx.add(3, 6, &good);
    }
}

fn nabhasa(cx: &mut Ctx) {
    let occupied = |cx: &Ctx, h: usize| cx.cnt7[cx.h(h)] > 0;
    // Every occupied sign of the seven satisfies `f`.
    let only = |cx: &Ctx, f: &dyn Fn(usize) -> bool| (0..12).all(|h| !occupied(cx, h) || f(h));
    // The occupied houses are exactly those satisfying `f`.
    let exactly = |cx: &Ctx, f: &dyn Fn(usize) -> bool| (0..12).all(|h| occupied(cx, h) == f(h));
    for (m, idx) in [(0, 0), (1, 1), (2, 2)] {
        if (1..=7).all(|b| cx.s[b] % 3 == m) {
            cx.add(4, idx, &[]);
        }
    }
    let kendra_count = |cx: &Ctx, good: bool| {
        (0..4)
            .filter(|k| {
                let sg = cx.h(k * 3);
                let (b, m) = (cx.ben[sg], cx.mal5[sg]);
                if good {
                    b > 0 && m <= b
                } else {
                    m > 0 && b <= m
                }
            })
            .count()
    };
    if kendra_count(cx, true) > 2 {
        cx.add(4, 3, &[]);
    }
    if kendra_count(cx, false) > 2 {
        cx.add(4, 4, &[]);
    }
    if [(0, 3), (3, 6), (6, 9), (9, 0)].iter().any(|&(a, b)| only(cx, &|h| h == a || h == b)) {
        cx.add(4, 12, &[]);
    }
    if only(cx, &|h| h == 0 || h == 6) {
        cx.add(4, 13, &[]);
    }
    if only(cx, &|h| h == 3 || h == 9) {
        cx.add(4, 14, &[]);
    }
    if only(cx, &|h| h % 4 == 0) {
        cx.add(4, 15, &[]);
    }
    if (1..4).any(|m| only(cx, &|h| h % 4 == m)) {
        cx.add(4, 16, &[]);
    }
    let (l, s7, s4, s10) = (cx.h(0), cx.h(6), cx.h(3), cx.h(9));
    let ben_over = |sg: usize| cx.mal5[sg] < cx.ben[sg];
    let mal_over = |sg: usize| cx.ben[sg] < cx.mal5[sg];
    let vajra = ben_over(l) && ben_over(s7) && mal_over(s4) && mal_over(s10);
    let yava = ben_over(s4) && ben_over(s10) && mal_over(l) && mal_over(s7);
    if vajra {
        cx.add(4, 17, &[]);
    }
    if yava {
        cx.add(4, 18, &[]);
    }
    if exactly(cx, &|h| h % 3 == 0) {
        cx.add(4, 19, &[]);
    }
    if exactly(cx, &|h| h % 3 == 1) || exactly(cx, &|h| h % 3 == 2) {
        cx.add(4, 20, &[]);
    }
    for (start, idx) in [(0, 21), (3, 22), (6, 23), (9, 24)] {
        if exactly(cx, &|h| (h + 12 - start) % 12 < 4) {
            cx.add(4, idx, &[]);
        }
    }
    // Seven successive occupied signs.
    let mut run = 0;
    let mut start = 0;
    for i in 0..24 {
        if cx.cnt7[i % 12] == 0 {
            run = 0;
        } else {
            if run == 0 {
                start = rel(cx.lagna(), i % 12);
            }
            run += 1;
            if run == 7 {
                let idx = match start {
                    0 => 25,
                    3 => 26,
                    6 => 27,
                    9 => 28,
                    _ => 29,
                };
                cx.add(4, idx, &[]);
                break;
            }
        }
    }
    if exactly(cx, &|h| h % 2 == 0) {
        cx.add(4, 30, &[]);
    }
    if exactly(cx, &|h| h % 2 == 1) {
        cx.add(4, 31, &[]);
    }
    let signs = (0..12).filter(|sg| cx.s[1..=7].contains(sg)).count();
    if (1..=7).contains(&signs) {
        cx.add(4, signs as u8 + 4, &[]);
    }
}

fn other(cx: &mut Ctx) {
    let (s, at) = (cx.s, cx.at);
    let lagna = cx.lagna();
    let ll = cx.lord_of(1);
    let l = |n: usize| cx.lord_of(n);
    let (l2, l4, l5, l6, l7, l8, l9, l10, l11, l12) =
        (l(2), l(4), l(5), l(6), l(7), l(8), l(9), l(10), l(11), l(12));
    let h = |n: usize| (lagna + n - 1) % 12; // sign of the nth house
    let in_signs = |list: &[usize], signs: &[usize]| -> Vec<usize> {
        list.iter().copied().filter(|&b| signs.contains(&at[b])).collect()
    };

    if cx.ben[h(2)] > 0 && cx.ben[h(12)] > 0 {
        let p = in_signs(&BENEFICS, &[h(2), h(12)]);
        cx.add(5, 0, &p);
    }
    if cx.mal5[h(2)] > 0 && cx.mal5[h(12)] > 0 {
        let p = in_signs(&MALEFICS, &[h(2), h(12)]);
        cx.add(5, 1, &p);
    }
    if cx.together(5, 3) || cx.from(5, 3) == 6 {
        cx.add(5, 2, &[5, 3]);
    }
    // The 10th from the lagna or from the Moon.
    let tenth = |list: &[usize]| -> Vec<usize> {
        list.iter().copied().filter(|&b| at[b] == h(10) || cx.from(2, b) == 9).collect()
    };
    let tenth_benefics = tenth(&BENEFICS);
    if tenth(&MALEFICS).is_empty() && !tenth_benefics.is_empty() {
        cx.add(5, 3, &tenth_benefics);
    }
    let kendras_with_benefics = [1, 4, 7, 10].iter().filter(|&&n| cx.ben[h(n)] > 0).count();
    if kendras_with_benefics > 1 && cx.mal5[h(7)] == 0 && cx.mal5[h(8)] == 0 {
        let p = in_signs(&BENEFICS, &[h(1), h(4), h(7), h(10)]);
        cx.add(5, 4, &p);
    }
    if l4 != 5 && cx.from(l4, 5).is_multiple_of(3) && cx.strong(ll) {
        cx.add(5, 5, &[l4, 5]);
    } else if cx.together(l4, l10) && cx.own_or_exalt(l4) {
        cx.add(5, 6, &[l4, l10]);
    }
    if cx.exalted(ll) && cx.house0(ll).is_multiple_of(3) && cx.aspects(ll, 5) {
        cx.add(5, 7, &[ll, 5]);
    } else if cx.ben[h(10)] + cx.ben[h(9)] + cx.ben[h(7)] > 1 {
        let p = in_signs(&BENEFICS, &[h(7), h(9), h(10)]);
        cx.add(5, 8, &p);
    }
    if l5 != l6 && cx.from(l6, l5).is_multiple_of(3) && cx.strong(ll) {
        cx.add(5, 9, &[l5, l6]);
    } else if cx.together(ll, l10) && s[ll].is_multiple_of(3) && ll != l10 && cx.strong(l9) {
        cx.add(5, 10, &[ll, l10, l9]);
    }
    if [1, 2, 7, 12].iter().all(|&n| cx.all9[h(n)] > 0) && cx.strong(l9) {
        let p: Vec<usize> = (1..=9).filter(|&b| matches!(cx.house0(b), 0 | 1 | 6 | 11)).collect();
        cx.add(5, 11, &p);
    } else if cx.from(5, ll).is_multiple_of(3) && cx.from(5, 6).is_multiple_of(3) && cx.strong(l9) {
        cx.add(5, 12, &[ll, 5, 6, l9]);
    }
    let dignified: Vec<usize> = (1..=9).filter(|&b| cx.kendra_kona(b) && cx.own_or_exalt(b)).collect();
    if dignified.len() > 1 && cx.strong(ll) {
        cx.add(5, 13, &dignified);
    }
    if at[l7] == h(10) && cx.exalted(l7) && cx.together(l9, l10) {
        cx.add(5, 14, &[l7, l9, l10]);
    }
    if cx.ben[h(1)] > 0 && cx.ben[h(9)] > 0 && cx.all9[h(5)] > 0 && cx.mal5[h(4)] > 0 && cx.mal5[h(8)] > 0 {
        cx.add(5, 15, &[]);
    }
    let good = |b: usize| cx.own_or_exalt(b) || cx.friendly_sign(b);
    let kb: Vec<usize> = BENEFICS.iter().copied().filter(|&b| good(b) && matches!(cx.house0(b), 4..=6)).collect();
    let km: Vec<usize> =
        MALEFICS.iter().copied().filter(|&b| good(b) && matches!(cx.house0(b), 0 | 2 | 10)).collect();
    if kb.len() > 1 && km.len() > 1 {
        cx.add(5, 16, &[kb, km].concat());
    }
    if at[l2] == h(9) && at[l9] == h(2) && cx.kendra_kona(ll) {
        cx.add(5, 17, &[l2, l9, ll]);
    }
    if cx.house0(7) == 9
        && cx.house0(2).is_multiple_of(4)
        && lagna % 3 == 1
        && cx.house0(6).is_multiple_of(3)
        && cx.ben[at[2]] > 1
    {
        cx.add(5, 18, &[6, 7, 2]);
    }
    if cx.house0(5) == 1 && cx.aspects(5, 4) && cx.aspects(5, 6) {
        cx.add(5, 19, &[5, 4, 6]);
    }
    {
        let b = LORDS[s[ll]];
        let c = LORDS[s[b]];
        let d = LORDS[cx.c.d9[b]];
        if [ll, b, c, d].iter().all(|&x| cx.own_or_exalt(x) || cx.kendra_kona(x)) {
            cx.add(5, 20, &[ll, b, c, d]);
        }
    }
    if cx.ben[h(7)] > 0 && cx.ben[h(8)] > 0 && cx.mal5[h(7)] == 0 && cx.mal5[h(8)] == 0 {
        let p = in_signs(&BENEFICS, &[h(7), h(8)]);
        cx.add(5, 21, &p);
    }
    if s[5] == 8 && s[l2] == 8 && cx.exalted(ll) {
        cx.add(5, 23, &[5, l2, ll]);
    }
    if cx.exalted(l11) && cx.together(l11, 6) && cx.from(ll, l11).is_multiple_of(3) {
        cx.add(5, 24, &[l11, 6]);
    }
    if at[l4] == h(10) && at[l10] == h(4) && cx.exalted(ll) {
        cx.add(5, 25, &[l4, l10, ll]);
    }
    {
        let d = LORDS[s[ll]];
        let e = LORDS[s[d]];
        if cx.together(ll, 2)
            && (cx.house0(d).is_multiple_of(3) || matches!(cx.compound(d, e), 0 | 1))
            && cx.aspects(0, d)
            && cx.all9[lagna] > 0
        {
            cx.add(5, 26, &[ll, d, 2]);
        }
    }
    if cx.from(l9, 5) == 8 && cx.count_from(&BENEFICS, 5, 8) > 0 && at[7] == h(10) {
        cx.add(5, 27, &[5, 7]);
    }
    if cx.exalted(l10) && DEBIL[l6] == s[l6] {
        cx.add(5, 28, &[l10, l6]);
    }
    for (lord, n, idx) in [(l6, 6, 29), (l8, 8, 30), (l12, 12, 31)] {
        if at[lord] == h(n) {
            cx.add(5, idx, &[lord]);
        }
    }
    if cx.aspects(6, 7) && cx.aspects(7, 9) && cx.aspects(9, 6) {
        cx.add(5, 32, &[6, 7, 9]);
    } else if cx.from(6, 7).is_multiple_of(4) && cx.from(6, 9).is_multiple_of(4) {
        cx.add(5, 33, &[6, 7, 9]);
    }
    {
        let al = cx.c.arudha_lagna;
        let (a3, a6) = ((al + 2) % 12, (al + 5) % 12);
        // An arudha is a sign, so what is in the houses from it goes by sign.
        let held = |list: &[usize]| cx.count_in_sign(list, a3) + cx.count_in_sign(list, a6);
        if held(&BENEFICS) > 0 && held(&MALEFICS) == 0 {
            let p: Vec<usize> = BENEFICS.iter().copied().filter(|&b| s[b] == a3 || s[b] == a6).collect();
            cx.add(5, 34, &p);
        }
    }
    // Hari, Hara and Brahma: benefics in three houses from a lord.
    for (lord, offs, idx) in [(l2, [1, 11, 7], 35), (l7, [3, 8, 7], 36), (ll, [3, 9, 10], 37)] {
        let within = |list: &[usize]| -> Vec<usize> {
            list.iter().copied().filter(|&b| offs.contains(&cx.from(lord, b))).collect()
        };
        let p = within(&BENEFICS);
        let (b, m) = (p.len(), within(&MALEFICS).len());
        if b == BENEFICS.len() || (b > 2 && m < b) {
            cx.add(5, idx, &p);
        }
    }
    if cx.from(l9, 5).is_multiple_of(3)
        && cx.from(l11, 6).is_multiple_of(3)
        && (cx.from(ll, 4).is_multiple_of(3) || cx.from(l10, 4).is_multiple_of(3))
    {
        cx.add(5, 38, &[5, 6, 4]);
    }
    {
        let n = LORDS[cx.c.d9[l9]];
        if at[l9] == h(2) && at[l10] == h(2) && at[n] == h(2) {
            cx.add(5, 39, &[l9, l10, n]);
        }
    }
    if at[l5] == h(9) && at[l9] == h(10) && at[l10] == h(5) {
        cx.add(5, 40, &[l5, l9, l10]);
    }
    if cx.from(2, 1).is_multiple_of(4) && cx.from(2, 3).is_multiple_of(4) {
        cx.add(5, 41, &[1, 2, 3]);
    }
    {
        let n = LORDS[cx.c.d9[l10]];
        if cx.exalted(n) && at[n] == h(10) && at[ll] == h(10) {
            cx.add(5, 42, &[n, ll]);
        }
    }
    {
        let (n6, n9) = (LORDS[cx.c.d9[l6]], LORDS[cx.c.d9[l9]]);
        if lagna % 3 == 1 && cx.aspects(0, l6) && cx.together(n6, 1) && cx.together(n9, 1) {
            cx.add(5, 43, &[l6, n6, n9, 1]);
        }
    }
    if cx.house0(l9).is_multiple_of(3) && cx.own_or_exalt(l9) && cx.strong(ll) {
        cx.add(5, 44, &[l9]);
    }
    if at[l10] == h(5)
        && cx.house0(4).is_multiple_of(3)
        && s[1] == 4
        && (cx.from(2, 4).is_multiple_of(4) || cx.from(2, 5).is_multiple_of(4))
        && at[3] == h(11)
    {
        cx.add(5, 45, &[l10, 5, 4, 1]);
    }
    for (lord, idx) in [(l2, 46), (l5, 47), (l11, 48)] {
        let n = LORDS[cx.c.d9[lord]];
        if cx.together(n, l9) && cx.exalted(n) {
            cx.add(5, idx, &[n, l9]);
            break;
        }
    }
    if [4, 5, 6].iter().all(|&b| {
        let hh = cx.house0(b);
        hh == 1 || hh.is_multiple_of(3) || hh.is_multiple_of(4)
    }) && (cx.own_or_exalt(5) || cx.friendly_sign(5))
    {
        cx.add(5, 49, &[4, 5, 6]);
    }
    if cx.exalted(7) && [7, 5, 6].iter().all(|&b| cx.house0(b).is_multiple_of(3)) {
        cx.add(5, 50, &[5, 6, 7]);
    }
    if at[l2] == h(10) && at[l10] == h(2) && at[ll] == h(11) && at[l11] == lagna && lagna % 3 == 1 {
        cx.add(5, 51, &[l2, l10, ll, l11]);
    }
    if at[l5] == h(11) && at[l11] == h(5) && at[2] == h(5) {
        cx.add(5, 52, &[l5, l11, 2]);
    }
    if at[1] == h(10) && at[l10] == h(3) && cx.together(l10, 7) {
        cx.add(5, 53, &[1, l10, 7]);
    }
    if cx.from(2, 1) == 1 && cx.from(2, 4) == 2 && matches!(cx.from(2, 5), 4 | 8) {
        cx.add(5, 54, &[1, 4, 5]);
    }
    if (1..=7).all(|b| cx.house0(b) == 4 || cx.from(b, 2) == 8 || cx.from(b, 1) == 8) {
        cx.add(5, 22, &[]);
    }
    {
        let up = |b: &usize| matches!(cx.house0(*b), 2 | 5 | 9 | 10);
        let b: Vec<usize> = BENEFICS.iter().copied().filter(up).collect();
        let m = MALEFICS.iter().filter(|x| up(x)).count();
        if b.len() == BENEFICS.len() || (b.len() > 2 && m < b.len()) {
            cx.add(5, 55, &b);
        }
    }
    if rel(h(7), at[l10]).is_multiple_of(4) && s[1] == EXALT[1] && cx.house0(2) == 8 && cx.aspects(ll, 5) {
        cx.add(5, 56, &[2, 1, ll]);
    }
}

fn raja(cx: &mut Ctx) {
    let (s, at) = (cx.s, cx.at);
    let lagna = cx.lagna();
    // Kendra and kona lords: conjunction, mutual (graha) aspect or exchange.
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    for kona in [8, 4, 0] {
        let k = LORDS[(lagna + kona) % 12];
        for kendra in [9, 0, 3, 6] {
            let c = LORDS[(lagna + kendra) % 12];
            let (sc, sk) = (s[c], s[k]);
            if c == k {
                if kendra != 0 && kona != 0 {
                    cx.add(6, 0, &[c]);
                }
                continue;
            }
            let linked = cx.together(c, k)
                || (graha_drishti(c, sc, sk) && graha_drishti(k, sk, sc))
                || (LORDS[sc] == k && LORDS[sk] == c);
            if !linked {
                continue;
            }
            let idx = match (kendra, kona) {
                (0, 8) => 1,
                (9, 8) => 2,
                _ => {
                    if pairs.iter().any(|&(a, b)| (a, b) == (c, k) || (a, b) == (k, c)) {
                        continue;
                    }
                    3
                }
            };
            cx.add(6, idx, &[c, k]);
            pairs.push((c, k));
        }
    }
    let ak = cx.c.ak;
    let hak = cx.house0(ak);
    for (karaka, idx) in [(cx.c.pk, 4), (cx.c.pik, 5)] {
        if let Some(kk) = karaka {
            let hk = cx.house0(kk);
            if (matches!(hak, 0 | 4) && matches!(hk, 0 | 4)) || hak == hk {
                cx.add(6, idx, &[ak, kk]);
            }
        }
    }
    // Yogada: planets associated with the lagna, hora lagna and ghati lagna.
    const LORDS2: [usize; 12] = [3, 6, 4, 2, 1, 4, 6, 9, 5, 7, 8, 5];
    for b in 1..=9 {
        let assoc = |place: usize, sg: usize| LORDS[sg] == b || LORDS2[sg] == b || cx.touches(b, place, sg);
        let with_l = assoc(lagna, lagna);
        let with_hl = assoc(cx.hora_lagna, cx.c.hora_lagna);
        let with_gl = assoc(cx.ghati_lagna, cx.c.ghati_lagna);
        if with_l {
            match (with_hl, with_gl) {
                (true, true) => cx.add(6, 6, &[b]),
                (false, true) => cx.add(6, 7, &[b]),
                (true, false) => cx.add(6, 8, &[b]),
                _ => {}
            }
        }
    }
    let ll = cx.lord_of(1);
    let (l5, l6, l8, l9, l12) = (cx.lord_of(5), cx.lord_of(6), cx.lord_of(8), cx.lord_of(9), cx.lord_of(12));
    if matches!(hak, 0 | 4 | 6) && matches!(cx.house0(l9), 0 | 4 | 6) {
        cx.add(6, 9, &[ak, l9]);
    }
    let around = |b: usize| cx.count_from(&BENEFICS, b, 4) + 2 * cx.count_from(&BENEFICS, b, 1) > 2;
    if around(ak) && around(ll) {
        cx.add(6, 10, &[ak, ll]);
    }
    let kendra_ben: i32 = [0, 3, 6, 9].iter().map(|&n| cx.ben[(lagna + n) % 12]).sum();
    let upachaya_mal: i32 = [2, 5, 10].iter().map(|&n| cx.mal5[(lagna + n) % 12]).sum();
    if kendra_ben == BENEFICS.len() as i32 && upachaya_mal == MALEFICS.len() as i32 {
        cx.add(6, 11, &[]);
    }
    let debilitated: Vec<usize> = [l6, l8, l12].into_iter().filter(|&b| DEBIL[b] == s[b]).collect();
    if cx.own_or_exalt(ll) && cx.aspects(0, ll) && !debilitated.is_empty() {
        cx.add(6, 12, &[vec![ll], debilitated].concat());
    }
    if (cx.together(l5, l9) || cx.together(l5, ll)) && matches!(cx.house0(l5), 0 | 3 | 9) {
        cx.add(6, 13, &[l5]);
    }
    if cx.together(l5, l9) || cx.from(l9, l5) == 6 {
        let idx = if cx.aspects(0, ll) { 14 } else { 15 };
        cx.add(6, idx, &[l5, l9]);
    }
    let strong: Vec<usize> = (1..=9).filter(|&b| MT[b] == s[b] || EXALT[b] == s[b]).collect();
    if strong.len() > 3 {
        cx.add(6, 16, &strong);
    }
    let (h6, h8, h12) = ((lagna + 5) % 12, (lagna + 7) % 12, (lagna + 11) % 12);
    let (s6, s8, s12) = (at[l6], at[l8], at[l12]);
    if s6 == h8 || s6 == h12 {
        cx.add(6, 17, &[l6]);
    }
    if s8 == h6 || s8 == h12 {
        cx.add(6, 18, &[l8]);
    }
    if s12 == h6 || s12 == h8 {
        cx.add(6, 19, &[l12]);
    }
    let joined = |a: usize, b: usize| cx.together(a, b) || cx.from(a, b) == 6;
    if joined(l6, l8) && joined(l6, l12) {
        cx.add(6, 20, &[l6, l8, l12]);
    } else if joined(l6, l8) {
        cx.add(6, 21, &[l6, l8]);
    } else if joined(l6, l12) {
        cx.add(6, 22, &[l6, l12]);
    } else if joined(l8, l12) {
        cx.add(6, 23, &[l8, l12]);
    }
    let c = cx.c;
    let vargas = [&c.d9, &c.d2, &c.d3, &c.d12, &c.d30];
    let all: Vec<usize> =
        (1..=9).filter(|&b| cx.aspects(b, 0) && vargas.iter().all(|v| rasi_drishti(v[b], v[0]))).collect();
    if !all.is_empty() {
        cx.add(6, 24, &all);
    }
}

fn raja_sambandha(cx: &mut Ctx) {
    let (s, at) = (cx.s, cx.at);
    let lagna = cx.lagna();
    let (ak, amk) = (cx.c.ak, cx.c.amk);
    let (ll, l5, l9, l10) = (cx.lord_of(1), cx.lord_of(5), cx.lord_of(9), cx.lord_of(10));
    let (hak, hamk) = (cx.house0(ak), cx.house0(amk));
    if cx.aspects(amk, l10) {
        cx.add(7, 0, &[amk, l10]);
    } else if cx.aspects(ll, l10) {
        // JHora tests the lagna lord here, whatever the definition says.
        cx.add(7, 1, &[ll, l10]);
    }
    if cx.together(ak, amk) {
        cx.add(7, 2, &[ak, amk]);
    }
    if cx.own_or_exalt(amk) {
        cx.add(7, 3, &[amk]);
    }
    if hamk % 4 == 0 {
        cx.add(7, 4, &[amk]);
    }
    let d = cx.from(ak, amk);
    if d.is_multiple_of(4) || d.is_multiple_of(3) {
        cx.add(7, 5, &[ak, amk]);
    }
    let al = cx.c.arudha_lagna;
    if [2, 5].iter().all(|&n| {
        cx.mal5[(lagna + n) % 12] > 0
            && cx.count_in_sign(&MALEFICS, (al + n) % 12) > 0
            && cx.count_from(&MALEFICS, ak, n) > 0
    }) {
        cx.add(7, 6, &[]);
    }
    if cx.own_or_exalt(ak) && (hak % 4 == 0 || hak % 3 == 0) && cx.aspects(l9, ak) {
        cx.add(7, 7, &[ak, l9]);
    }
    // With a benefic other than itself.
    let need = if BENEFICS.contains(&ak) { 2 } else { 1 };
    let with_benefic = cx.ben[at[ak]] >= need;
    if owns(ak, s[2]) && hak == 0 {
        if with_benefic {
            cx.add(7, 8, &[ak]);
        }
    } else {
        if matches!(hak, 4 | 6 | 8 | 9) && with_benefic {
            cx.add(7, 9, &[ak]);
        }
        if hak == 8 && cx.c.a9 == lagna {
            cx.add(7, 10, &[ak]);
        }
    }
    if at[ll] == (lagna + 9) % 12 && at[l10] == lagna {
        cx.add(7, 11, &[ll, l10]);
    }
    // JHora counts the 5th from the atma karaka here.
    if cx.from(ak, 2) == 4 && cx.from(ak, 6) == 4 {
        cx.add(7, 12, &[2, 6]);
    }
    if cx.together(ak, l5) && (hak % 4 == 0 || hak % 3 == 0) {
        cx.add(7, 13, &[ak, l5]);
    }
    let hll = cx.house0(ll);
    if cx.together(ll, l5) && (hll.is_multiple_of(4) || hll.is_multiple_of(3)) {
        cx.add(7, 14, &[ll, l5]);
    }
}

fn dhana(cx: &mut Ctx) {
    const SIGNS: [&str; 12] = [
        "Aries", "Taurus", "Gemini", "Cancer", "Leo", "Virgo", "Libra", "Scorpio", "Sagittarius", "Capricorn",
        "Aquarius", "Pisces",
    ];
    // By lagna: a planet in the 5th and up to three in the 11th.
    const FIFTH_ELEVENTH: [[usize; 4]; 12] = [
        [1, 7, 2, 5],
        [4, 5, 2, 3],
        [6, 3, 0, 0],
        [3, 6, 0, 0],
        [5, 4, 0, 0],
        [7, 2, 1, 0],
        [7, 1, 2, 0],
        [5, 4, 0, 0],
        [3, 6, 0, 0],
        [6, 3, 0, 0],
        [4, 5, 2, 3],
        [2, 7, 2, 5],
    ];
    // By lagna: a planet in the lagna with two or three others on it.
    const IN_LAGNA: [[usize; 4]; 12] = [
        [3, 4, 6, 7],
        [6, 4, 7, 0],
        [4, 5, 7, 0],
        [2, 4, 5, 0],
        [1, 3, 5, 0],
        [4, 5, 7, 0],
        [6, 4, 7, 0],
        [3, 4, 6, 7],
        [5, 3, 4, 0],
        [7, 3, 5, 0],
        [7, 3, 5, 0],
        [5, 3, 4, 0],
    ];
    let lagna = cx.lagna();
    let list = |bs: &[usize]| bs.iter().filter(|&&b| b != 0).map(|&b| NAMES[b]).collect::<Vec<_>>().join(", ");
    let [a, b, c, d] = FIFTH_ELEVENTH[lagna];
    let in11 = |x: usize| x == 0 || cx.house0(x) == 10;
    if cx.house0(a) == 4 && cx.house0(b) == 10 && in11(c) && in11(d) {
        let def = format!("{} in 5th, {} in 11th for {} lagna", NAMES[a], list(&[b, c, d]), SIGNS[lagna]);
        cx.push(8, "Dhana".into(), def, "Very rich".into(), &[a, b, c, d]);
    }
    let [x, a, b, c] = IN_LAGNA[lagna];
    if cx.house0(x) == 0 && cx.aspects(x, a) && cx.aspects(x, b) && (c == 0 || cx.aspects(x, c)) {
        let def = format!("{} in {} lagna, conjoined or aspected by {}", NAMES[x], SIGNS[lagna], list(&[a, b, c]));
        cx.push(8, "Dhana".into(), def, "Very rich".into(), &[x, a, b, c]);
    }
}

fn daridra(cx: &mut Ctx) {
    let (s, at) = (cx.s, cx.at);
    let lagna = cx.lagna();
    let ll = cx.lord_of(1);
    let (l2, l5, l6, l9, l10, l12) =
        (cx.lord_of(2), cx.lord_of(5), cx.lord_of(6), cx.lord_of(9), cx.lord_of(10), cx.lord_of(12));
    let h = |n: usize| (lagna + n - 1) % 12;
    let sll = at[ll];
    if sll == h(12) && at[l12] == lagna && (cx.maraka_on(sll) || cx.maraka_on(at[l12])) {
        cx.add(9, 0, &[ll, l12]);
    }
    if sll == h(6) && at[l6] == lagna && (cx.maraka_on(sll) || cx.maraka_on(at[l6])) {
        cx.add(9, 1, &[ll, l6]);
    }
    if sll == h(8) && cx.maraka_on(sll) && (at[9] == lagna || cx.together(2, 9)) {
        cx.add(9, 2, &[ll, 9]);
    }
    // A malefic other than itself with the lagna lord in a dusthana.
    let need = if MALEFICS.contains(&ll) { 2 } else { 1 };
    if [h(6), h(8), h(12)].contains(&sll)
        && cx.mal5[sll] >= need
        && (s[l2] == DEBIL[l2] || NATURAL[l2 - 1][LORDS[s[l2]] - 1] == 4)
    {
        cx.add(9, 3, &[ll, l2]);
    }
    if at[l5] == h(6) && at[l9] == h(12) && (cx.maraka_on(at[l5]) || cx.maraka_on(at[l9])) {
        cx.add(9, 4, &[l5, l9]);
    }
    if cx.mal5[lagna] > 1 && at[l9] != lagna && at[l10] != lagna && cx.maraka_on(lagna) {
        let p = cx.bodies_where(&MALEFICS, |x| x == lagna);
        cx.add(9, 5, &p);
    }
}

fn pravrajya(cx: &mut Ctx) {
    let s = cx.s;
    let al = cx.c.arudha_lagna;
    if cx.together(2, 7) {
        if s[2] == al {
            cx.add(10, 0, &[2, 7]);
        } else if rasi_drishti(s[2], al) {
            cx.add(10, 1, &[2, 7]);
        }
    }
    let l10 = cx.lord_of(10);
    if cx.all9[cx.at[l10]] > 4 && cx.kendra_kona(l10) {
        cx.add(10, 2, &[l10]);
    }
    if cx.c.lagna_degree.floor() > 27.0 && cx.ben[cx.lagna()] > 0 && cx.kendra_kona(5) {
        let mut p = vec![5];
        p.extend(cx.bodies_where(&BENEFICS, |x| x == s[0]));
        cx.add(10, 3, &p);
    }
    if matches!(cx.c.d3[2], 9 | 10) && cx.aspects(2, 3) && cx.aspects(2, 7) {
        cx.add(10, 4, &[2, 7, 3]);
    }
    if matches!(cx.c.d9[2], 0 | 7) && cx.aspects(2, 7) {
        cx.add(10, 5, &[2, 7]);
    }
    let d = LORDS[s[2]];
    if (1..=6).any(|p| p != d && cx.aspects(d, p)) || (d != 7 && !cx.aspects(d, 7)) {
        return;
    }
    const BY_DISPOSITOR: [&str; 8] = [
        "",
        " (Sun shows a ritualistic ascetic)",
        " (Moon shows a pilgrim or a Saiva)",
        " (Mars shows a Buddhist or a tantrik)",
        " (Mercury shows a knower of many tricks)",
        " (Jupiter shows a Vedantin)",
        " (Venus shows ascetics who perform yajnas)",
        " (Saturn shows a rigorous sadhaka or yogi or a beggar)",
    ];
    let (name, def, result) = text(10, 6);
    cx.push(10, name.into(), def.into(), format!("{result}{}", BY_DISPOSITOR[d]), &[d, 7]);
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn names(c: &YogaChart) -> Vec<String> {
        yogas(c).into_iter().filter(|y| y.source == "JHora").map(|y| y.name).collect()
    }

    #[test]
    fn mahapurusha_needs_own_or_exaltation_in_a_kendra() {
        // Cancer lagna, Jupiter exalted in the lagna, Moon there too.
        let c = chart([3, 0, 3, 5, 1, 3, 11, 9, 2, 8]);
        let n = names(&c);
        assert!(n.contains(&"Hamsa".to_string()));
        assert!(n.contains(&"Gaja-Kesari".to_string()));
        // Jupiter exalted but in the 2nd: no Hamsa.
        let c = chart([2, 0, 3, 5, 1, 3, 11, 9, 2, 8]);
        assert!(!names(&c).contains(&"Hamsa".to_string()));
    }

    #[test]
    fn nabhasa_by_sign_count_and_modality() {
        // All seven in movable signs (Aries, Cancer, Libra).
        let c = chart([0, 0, 0, 3, 3, 6, 6, 0, 5, 11]);
        let n = names(&c);
        assert!(n.contains(&"Rajju".to_string()));
        // Seven planets in three signs: Soola.
        assert!(n.contains(&"Soola".to_string()));
    }

    #[test]
    fn lunar_and_solar_flanks() {
        // Moon in Aries, Mars in Taurus (2nd), nothing in Pisces: Sunaphaa.
        let c = chart([6, 9, 0, 1, 9, 9, 9, 9, 4, 10]);
        let n = names(&c);
        assert!(n.contains(&"Sunaphaa".to_string()));
        assert!(!n.contains(&"Duradhara".to_string()));
    }

    #[test]
    fn kemadruma_reads_kendras_from_lagna() {
        // Aries lagna, Moon in Taurus; Sun..Saturn in houses 3, 6, 9 and 11
        // from the lagna, none flanking the Moon.
        let c = chart([0, 2, 1, 5, 5, 8, 10, 10, 4, 10]);
        assert!(names(&c).contains(&"Kemadruma".to_string()));
    }

    #[test]
    fn lagna_and_ninth_lords_make_lakshmi_raja_yoga() {
        // Aries lagna: Mars (1st lord) with Jupiter (9th lord) in Leo.
        let c = chart([0, 9, 9, 4, 9, 4, 9, 9, 2, 8]);
        let ys = yogas(&c);
        let y = ys.iter().find(|y| y.name == "Raja/Lakshmi").expect("Lakshmi raja yoga");
        assert_eq!(y.planets, vec!["Mars", "Jupiter"]);
        assert_eq!(y.definition, "Conjunction, aspect or exchange of 1st/9th lords");
    }

    #[test]
    fn viparita_raja_yoga() {
        // Aries lagna: Mercury (6th lord) in Scorpio, the 8th.
        let c = chart([0, 9, 9, 9, 7, 9, 9, 9, 2, 8]);
        let ys = yogas(&c);
        assert!(ys.iter().any(|y| y.name == "Viparita Raja Yoga" && y.planets == vec!["Mercury"]));
    }

    #[test]
    fn dhana_for_aries_lagna() {
        // Sun in the 5th; Saturn, Moon and Jupiter in the 11th.
        let c = chart([0, 4, 10, 2, 2, 10, 2, 10, 2, 8]);
        let ys = yogas(&c);
        let d = ys.iter().find(|y| y.name == "Dhana").expect("Dhana yoga");
        assert_eq!(d.definition, "Sun in 5th, Saturn, Moon, Jupiter in 11th for Aries lagna");
        assert_eq!(d.group, "Dhana");
    }

    #[test]
    fn rasi_drishti_counts_the_same_sign() {
        assert!(rasi_drishti(0, 0));
        assert!(rasi_drishti(0, 4)); // Aries → Leo
        assert!(!rasi_drishti(0, 1)); // not the adjacent fixed sign
        assert!(rasi_drishti(2, 5)); // dual signs aspect each other
    }

    /// The chart by longitudes (lagna, Sun..Ketu), read from the chalit by
    /// equal houses with the lagna in the middle of the 1st.
    fn chalit_chart(lons: [f64; 10]) -> YogaChart {
        let c = chart(lons.map(|l| (l / 30.0) as usize));
        let house = |sign: usize| rel(c.d1[0], sign);
        let places = ChalitPlaces {
            bodies: lons.map(|l| bhava_chalit(l, lons[0])),
            gulika: house(c.gulika),
            mandi: house(c.mandi),
            hora_lagna: house(c.hora_lagna),
            ghati_lagna: house(c.ghati_lagna),
        };
        YogaChart { lons, lagna_degree: lons[0] % 30.0, chalit: Some(places), ..c }
    }
    fn both(lons: [f64; 10]) -> (Vec<String>, Vec<String>) {
        let c = chalit_chart(lons);
        (names(&YogaChart { chalit: None, ..c.clone() }), names(&c))
    }
    fn has(names: &[String], name: &str) -> bool {
        names.iter().any(|n| n.starts_with(name))
    }

    #[test]
    fn chalit_agrees_with_the_signs_when_all_share_the_lagnas_degree() {
        // Every body at the lagna's degree sits mid-bhava, so bhavas are signs.
        let mut x = 0x9E37_79B9_7F4A_7C15_u64;
        for _ in 0..3000 {
            let lons = std::array::from_fn(|_| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                ((x >> 11) % 12) as f64 * 30.0 + 13.0
            });
            let c = chalit_chart(lons);
            assert_eq!(yogas(&c), yogas(&YogaChart { chalit: None, ..c.clone() }), "{lons:?}");
        }
    }

    #[test]
    fn chalit_moves_a_planet_out_of_a_kendra() {
        // Lagna 25 Aries; Mars 2 Capricorn is exalted in the 10th sign, but
        // 247 degrees on, in the 9th bhava.
        let mut lons = [25.0, 40.0, 100.0, 272.0, 45.0, 130.0, 50.0, 160.0, 70.0, 250.0];
        let (rasi, chalit) = both(lons);
        assert!(has(&rasi, "Ruchaka") && !has(&chalit, "Ruchaka"), "{rasi:?} {chalit:?}");
        // At 20 Capricorn it is in the 10th by both.
        lons[3] = 290.0;
        let (rasi, chalit) = both(lons);
        assert!(has(&rasi, "Ruchaka") && has(&chalit, "Ruchaka"));
    }

    #[test]
    fn conjunction_is_the_same_sign_or_in_the_chalit_the_same_bhava() {
        // Lagna 28 Aries, so each bhava starts at 13 degrees of a sign.
        let lons = |moon: f64, mars: f64| [28.0, 160.0, moon, mars, 170.0, 225.0, 190.0, 330.0, 20.0, 200.0];
        // Moon 25 Gemini and Mars 5 Cancer: two signs, one bhava.
        let (rasi, chalit) = both(lons(85.0, 95.0));
        assert!(!has(&rasi, "Chandra-Mangala") && has(&chalit, "Chandra-Mangala"), "{rasi:?} {chalit:?}");
        // Moon 5 Gemini and Mars 25 Gemini: one sign, two bhavas.
        let (rasi, chalit) = both(lons(65.0, 85.0));
        assert!(has(&rasi, "Chandra-Mangala") && !has(&chalit, "Chandra-Mangala"), "{rasi:?} {chalit:?}");
    }

    #[test]
    fn houses_from_the_moon_go_by_degree_in_the_chalit() {
        // Jupiter in the 4th sign from the Moon, but only 64 degrees on.
        let (rasi, chalit) = both([10.0, 40.0, 28.0, 200.0, 50.0, 92.0, 60.0, 230.0, 100.0, 280.0]);
        assert!(has(&rasi, "Gaja-Kesari") && !has(&chalit, "Gaja-Kesari"), "{rasi:?} {chalit:?}");
    }

    #[test]
    fn sign_yogas_do_not_depend_on_the_houses() {
        let sankhya = |ns: Vec<String>| -> Vec<String> {
            let all = ["Gola", "Yuga", "Soola", "Kedaara", "Paasa", "Daama", "Veena"];
            ns.into_iter().filter(|n| all.iter().any(|a| n.starts_with(a))).collect()
        };
        let (rasi, chalit) = both([25.0, 40.0, 100.0, 272.0, 45.0, 130.0, 50.0, 160.0, 70.0, 250.0]);
        assert_eq!(sankhya(rasi), sankhya(chalit));
    }

    #[test]
    fn comparing_houses_says_where_each_yoga_holds() {
        let c = chalit_chart([25.0, 40.0, 100.0, 272.0, 45.0, 130.0, 50.0, 160.0, 70.0, 250.0]);
        let (rasi, chalit) = (yogas(&YogaChart { chalit: None, ..c.clone() }), yogas(&c));
        let found = compare_houses(rasi.clone(), chalit.clone());
        let pick =
            |f: fn(&FoundYoga) -> bool| found.iter().filter(|x| f(x)).map(|x| x.yoga.clone()).collect::<Vec<_>>();
        assert_eq!(pick(|f| f.rasi), rasi);
        let mut got = pick(|f| f.chalit);
        assert_eq!(got.len(), chalit.len());
        got.retain(|y| !chalit.contains(y));
        assert!(got.is_empty(), "{got:?}");
        assert!(found.iter().all(|f| f.rasi || f.chalit));
        assert!(found.iter().any(|f| f.rasi && f.chalit));
        assert!(found.iter().any(|f| f.rasi && !f.chalit) && found.iter().any(|f| !f.rasi && f.chalit));
        // JHora's yogas still come before Raman's.
        let first_raman = found.iter().position(|f| f.yoga.source != "JHora").unwrap();
        assert!(found[first_raman..].iter().all(|f| f.yoga.source != "JHora"));
    }
}
