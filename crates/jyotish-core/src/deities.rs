//! Presiding deities of the Parasari divisional charts (BPHS ch. 6–7).
//!
//! Each deity is a pure function of a body's D1 longitude: its degree within
//! its rasi, plus the rasi's parity, mapped onto that varga's division scheme.
//! Ported from the app's former `deities.ts`, which it reproduces exactly
//! (including the floating-point normalisation of the longitude).

use std::collections::BTreeMap;

/// A presiding deity: its name and meaning, the 1-based division the body
/// falls in (where meaningful) and a short qualifier (direction, element …).
#[derive(Clone, Debug, PartialEq)]
pub struct Deity {
    pub name: &'static str,
    pub description: String,
    pub division: Option<u8>,
    pub meta: Option<String>,
}

/// A deity row from one of the tables below.
struct Row {
    name: &'static str,
    description: &'static str,
    meta: Option<&'static str>,
}

impl Row {
    /// This row as a deity in `division` (the row's own meta kept).
    fn deity(&self, division: Option<u8>) -> Deity {
        Deity {
            name: self.name,
            description: self.description.to_string(),
            division,
            meta: self.meta.map(str::to_string),
        }
    }
}

/// `list[i]`, or its mirror image when `reversed` (even signs count backwards).
fn pick(list: &[Row], i: usize, reversed: bool) -> &Row {
    if reversed {
        &list[list.len() - 1 - i]
    } else {
        &list[i]
    }
}

/// The presiding deity of varga `code` (e.g. `"D60"`) for a body at D1
/// longitude `d1_longitude`, or `None` if that varga has no deity scheme.
pub fn deity_for(code: &str, d1_longitude: f64) -> Option<Deity> {
    // As the TypeScript did: ((x % 360) + 360) % 360, which isn't always
    // bit-identical to rem_euclid.
    let lon = ((d1_longitude % 360.0) + 360.0) % 360.0;
    let sign_index = (lon / 30.0).floor() as usize;
    let deg_in_sign = lon - sign_index as f64 * 30.0;
    let total_min = deg_in_sign * 60.0;
    let odd = sign_index.is_multiple_of(2); // Aries, Gemini, … are the odd signs
    let part = |count: usize| (total_min / (1800.0 / count as f64)).floor() as usize;
    let div_of = |count: usize| (part(count) + 1).min(count);
    let d = |n: usize| Some(n as u8);

    let deity = match code {
        "D2" => {
            let first_half = total_min < 900.0;
            let sun_hora = if odd { first_half } else { !first_half };
            let row = if sun_hora { &D2_SUN } else { &D2_MOON };
            let mut deity = row.deity(None);
            deity.meta = Some(if sun_hora { "Sun Hora" } else { "Moon Hora" }.to_string());
            deity
        }
        "D3" => {
            let drek = if deg_in_sign < 10.0 {
                0
            } else if deg_in_sign < 20.0 {
                1
            } else {
                2
            };
            let (gender, sign, category, kind) = DREKKANA[sign_index][drek];
            let navamsa = ["Godly", "Human", "Demonic"][(total_min / 200.0).floor() as usize % 3];
            Deity {
                name: kind,
                description: format!("{sign} · {category} · {gender}"),
                division: d(drek + 1),
                meta: Some(format!("Navamsa: {navamsa}")),
            }
        }
        "D4" => {
            let div = div_of(4);
            D4[(div - 1) % 4].deity(d(div))
        }
        "D7" => {
            let div = div_of(7);
            D7[(div - 1) % 7].deity(d(div))
        }
        "D10" => {
            let div = div_of(10);
            pick(&D10_ODD, div - 1, !odd).deity(d(div))
        }
        "D12" => {
            let div = div_of(12);
            D12[(div - 1) % 4].deity(d(div))
        }
        "D16" => {
            let div = div_of(16);
            pick(&D16_ODD, (div - 1) % 4, !odd).deity(d(div))
        }
        "D20" => {
            let div = div_of(20);
            let list = if odd { &D20_ODD } else { &D20_EVEN };
            list[div - 1].deity(d(div))
        }
        "D24" => {
            let div = div_of(24);
            pick(&D24_ODD, (div - 1) % 12, !odd).deity(d(div))
        }
        "D27" => {
            let div = div_of(27);
            let (name, nak, description) = D27[div - 1];
            Deity {
                name,
                description: description.to_string(),
                division: d(div),
                meta: Some(format!("Nakshatra: {nak}")),
            }
        }
        "D30" => {
            let bands = if odd { &D30_ODD_BANDS } else { &D30_EVEN_BANDS };
            let band = bands.iter().find(|(end, _)| deg_in_sign < *end).unwrap_or(&bands[bands.len() - 1]);
            let &(planet, name, element, description) =
                D30_BY_PLANET.iter().find(|(p, ..)| *p == band.1).expect("every band planet has a deity");
            Deity {
                name,
                description: description.to_string(),
                division: None,
                meta: Some(format!("{element} · {planet}")),
            }
        }
        "D40" => {
            let div = div_of(40);
            D40[(div - 1) % 12].deity(d(div))
        }
        "D45" => {
            // Deity by the quality of the resulting D45 sign; the count starts
            // from Aries/Leo/Sagittarius for movable/fixed/dual rasis.
            let start = match sign_index % 3 {
                0 => 0,
                1 => 4,
                _ => 8,
            };
            let result_sign = (start + part(45).min(44)) % 12;
            D45[result_sign % 3].deity(d(div_of(45)))
        }
        "D60" => {
            let idx = part(60).min(D60_ODD.len() - 1);
            pick(&D60_ODD, idx, !odd).deity(d(idx + 1))
        }
        _ => return None,
    };
    Some(deity)
}

/// D60 deity name → its meaning. Names that recur in the 60 divisions with
/// different meanings have them joined with " · ".
pub fn d60_deity_descriptions() -> BTreeMap<&'static str, String> {
    let mut parts: BTreeMap<&'static str, Vec<&'static str>> = BTreeMap::new();
    for row in &D60_ODD {
        let list = parts.entry(row.name).or_default();
        if !list.contains(&row.description) {
            list.push(row.description);
        }
    }
    parts.into_iter().map(|(name, ds)| (name, ds.join(" · "))).collect()
}

// ─── Tables (generated from deities.ts) ───

const D2_SUN: Row =
    Row { name: "Vishnu", description: "Wealth earned through power, position and self-effort", meta: None };

const D2_MOON: Row = Row {
    name: "Lakshmi",
    description: "Wealth that flows through comfort, family and passive means",
    meta: None,
};

/// Per sign (Aries first), its three drekkanas: (gender, sign, category, type).
const DREKKANA: [[(&str, &str, &str, &str); 3]; 12] = [
    [
        ("Male", "Aries", "Ayudh, Chatuspad", "Movable (Narad)"),
        ("Female", "Leo", "Ayudh, Chatuspad, Pakshi", "Fixed (Agastya)"),
        ("Male", "Sagittarius", "Ayudh", "Dual (Durvasa)"),
    ],
    [
        ("Female", "Taurus", "Chatuspad", "Fixed (Agastya)"),
        ("Male", "Virgo", "Sarpa, Chatuspad", "Dual (Durvasa)"),
        ("Male", "Capricorn", "Chatuspad", "Movable (Narad)"),
    ],
    [
        ("Female", "Gemini", "Chatuspad", "Dual (Durvasa)"),
        ("Male", "Libra", "Ayudh, Pakshi", "Movable (Narad)"),
        ("Male", "Aquarius", "Ayudh", "Fixed (Agastya)"),
    ],
    [
        ("Male", "Cancer", "Ayudh, Varaha", "Movable (Narad)"),
        ("Female", "Scorpio", "Sarpa", "Fixed (Agastya)"),
        ("Male", "Pisces", "Sarpa", "Dual (Durvasa)"),
    ],
    [
        ("Male", "Leo", "Ayudh, Chatuspad, Pakshi", "Fixed (Agastya)"),
        ("Male", "Sagittarius", "Ayudh", "Dual (Durvasa)"),
        ("Male", "Aries", "Ayudh, Chatuspad", "Movable (Narad)"),
    ],
    [
        ("Female", "Virgo", "Pakshi", "Dual (Durvasa)"),
        ("Male", "Capricorn", "Pakshi", "Movable (Narad)"),
        ("Male", "Taurus", "Pakshi", "Fixed (Agastya)"),
    ],
    [
        ("Male", "Libra", "Pakshi", "Movable (Narad)"),
        ("Male", "Aquarius", "Pakshi", "Fixed (Agastya)"),
        ("Male", "Gemini", "Chatuspad", "Dual (Durvasa)"),
    ],
    [
        ("Female", "Scorpio", "Sarpa", "Fixed (Agastya)"),
        ("Female", "Pisces", "Sarpa, Pakshi", "Dual (Durvasa)"),
        ("Male", "Cancer", "Chatuspad", "Movable (Narad)"),
    ],
    [
        ("Male", "Sagittarius", "Pakshi", "Dual (Durvasa)"),
        ("Female", "Aries", "Ratna Bhandhar", "Movable (Narad)"),
        ("Male", "Leo", "Ayudh", "Fixed (Agastya)"),
    ],
    [
        ("Male", "Capricorn", "Chatuspad, Pakshi, Nigada", "Movable (Narad)"),
        ("Female", "Taurus", "Chatuspad", "Fixed (Agastya)"),
        ("Male", "Virgo", "Chatuspad", "Dual (Durvasa)"),
    ],
    [
        ("Male", "Aquarius", "Ayudh", "Fixed (Agastya)"),
        ("Female", "Gemini", "Ayudh", "Dual (Durvasa)"),
        ("Male", "Libra", "Ayudh", "Movable (Narad)"),
    ],
    [
        ("Male", "Pisces", "Ayudh", "Dual (Durvasa)"),
        ("Female", "Cancer", "Ayudh", "Movable (Narad)"),
        ("Male", "Scorpio", "Sarpa", "Fixed (Agastya)"),
    ],
];

const D4: [Row; 4] = [
    Row { name: "Sanaka", description: "Eternal sage-child, purity and primal wisdom", meta: None },
    Row { name: "Sanada", description: "Bliss of renunciation, detachment from worldly ties", meta: None },
    Row {
        name: "Sanata Kumar",
        description: "Eternal youth, celibate discipline and inner knowledge",
        meta: None,
    },
    Row { name: "Sanatana", description: "Everlasting dharma, timeless spiritual order", meta: None },
];

const D7: [Row; 7] = [
    Row { name: "Kshar", description: "Salt ocean, harsh trials and worldly struggle", meta: None },
    Row { name: "Kshira", description: "Milk ocean, nourishment and maternal care", meta: None },
    Row { name: "Dadhi", description: "Curd ocean, transformation and cultured growth", meta: None },
    Row { name: "Aiyam", description: "Ghee ocean, sanctity and ritual abundance", meta: None },
    Row { name: "Ikshu", description: "Sugarcane-juice ocean, sweetness and pleasure", meta: None },
    Row { name: "Madhya", description: "Wine ocean, intoxication and heightened passion", meta: None },
    Row { name: "Suddha Jal", description: "Pure water ocean, clarity and spiritual purity", meta: None },
];

const D10_ODD: [Row; 10] = [
    Row {
        name: "Indra",
        description: "King of gods — power, peace and government service",
        meta: Some("East · Sun"),
    },
    Row {
        name: "Agni",
        description: "Prosperity and burnt-away sorrow — fire, police, army",
        meta: Some("South East · Venus"),
    },
    Row {
        name: "Yama",
        description: "Lord of death and law — judges, lawyers, bureaucrats",
        meta: Some("South · Mars"),
    },
    Row {
        name: "Rakshasha",
        description: "Instinct over intellect — law-breakers or those who handle them",
        meta: Some("South West · Rahu"),
    },
    Row {
        name: "Varuna",
        description: "God of water — foreign travel, depth of thought, shipping",
        meta: Some("West · Saturn"),
    },
    Row {
        name: "Vayu",
        description: "Ever-wandering — writers, teachers and restless thinkers",
        meta: Some("North West · Moon"),
    },
    Row {
        name: "Kubera",
        description: "Lord of money — unshakable, tax and accounting professions",
        meta: Some("North · Mercury"),
    },
    Row {
        name: "Ishana",
        description: "Divine blessing and peace — priests, consultants, bankers",
        meta: Some("North East · Jupiter"),
    },
    Row {
        name: "Brahma",
        description: "The creator — roots, wisdom and inner contentment",
        meta: Some("Downward · 4th House"),
    },
    Row {
        name: "Ananta",
        description: "The immeasurable zenith — fame that spreads worldwide",
        meta: Some("Upward · 10th House"),
    },
];

const D12: [Row; 4] = [
    Row { name: "Ganesha", description: "Remover of obstacles, lord of new beginnings", meta: None },
    Row { name: "Ashwini Kumara", description: "Divine physicians, healing and vitality", meta: None },
    Row { name: "Yama", description: "God of dharma and death, justice and time", meta: None },
    Row { name: "Ahi", description: "Serpent deity, hidden depths, binding forces", meta: None },
];

const D16_ODD: [Row; 4] = [
    Row {
        name: "Brahma",
        description: "The creator — happiness through creating, learning and new beginnings",
        meta: None,
    },
    Row {
        name: "Vishnu",
        description: "The preserver — happiness through order, discipline and material comfort",
        meta: None,
    },
    Row {
        name: "Mahesh",
        description: "Destroyer of evil — troubles, accidents and enforced discipline",
        meta: None,
    },
    Row {
        name: "Sun",
        description: "The life-giver — power, authority, fame and pride in achievement",
        meta: None,
    },
];

const D20_ODD: [Row; 20] = [
    Row { name: "Kali", description: "Force of time and change — knowledge of ultimate reality", meta: None },
    Row {
        name: "Gauri",
        description: "Beauty through penance — purity, austerity and granted wishes",
        meta: None,
    },
    Row {
        name: "Jaya",
        description: "Victory and protection — solitude, light food, silent meditation",
        meta: None,
    },
    Row {
        name: "Laxmi",
        description: "Wealth and fortune — prosperity, harmony, relief from money worries",
        meta: None,
    },
    Row { name: "Vijaya", description: "Celebration of victory — conquest of evil, self-control", meta: None },
    Row { name: "Vimla", description: "Purity — shakti of Jagannath, blessings through devotion", meta: None },
    Row { name: "Sati", description: "Courage and honour — sincerity that meets humiliation", meta: None },
    Row { name: "Tara", description: "Star of birth and death — protector of family, mysticism", meta: None },
    Row { name: "Jwalamukhi", description: "Goddess of flame — fiery, passionate speech", meta: None },
    Row { name: "Shweta", description: "White purity — pure knowledge, linked to Saraswati", meta: None },
    Row {
        name: "Lalita",
        description: "Mahavidya of art and culture — refined worship as Sri Chakra",
        meta: None,
    },
    Row {
        name: "Baglamukhi", description: "Mahavidya — commands speech, hypnotic and binding power", meta: None
    },
    Row {
        name: "Pratyangira",
        description: "Lion-headed tantrik goddess — magical power, worshipped for personal gain",
        meta: None,
    },
    Row { name: "Sachi", description: "Wife of Indra — wrath, jealousy and evil intent", meta: None },
    Row {
        name: "Raudri", description: "Terrifying Rudra energy — destroyer of sin and evil thought", meta: None
    },
    Row {
        name: "Bhavani",
        description: "Ferocious life-giver — creative energy, mercy, slayer of evil",
        meta: None,
    },
    Row { name: "Varada", description: "Giver of boons — charity, compassion, husband and child", meta: None },
    Row {
        name: "Jaya",
        description: "Victory and protection — solitude, light food, silent meditation",
        meta: None,
    },
    Row { name: "Tripura", description: "Radiant divine knowledge — grants all sixteen desires", meta: None },
    Row { name: "Samukhi", description: "Good face and beauty — worship for beauty of life", meta: None },
];

const D20_EVEN: [Row; 20] = [
    Row { name: "Daya", description: "Compassion — sins washed away, blessings of Lord Ram", meta: None },
    Row { name: "Medha", description: "Sacrifice and intelligence — Laxmi and Saraswati combined", meta: None },
    Row { name: "Chinna-shirsha", description: "Self-sacrifice — courage and discernment", meta: None },
    Row { name: "Pishachini", description: "Leader of demons — tantrik worship and shakti sadhna", meta: None },
    Row {
        name: "Dhoomavati",
        description: "Eternal widow — fearsome, blesses adversity, dark forces",
        meta: None,
    },
    Row {
        name: "Matangi",
        description: "Dark Saraswati — command over speech, creativity, knowledge",
        meta: None,
    },
    Row { name: "Bala", description: "Young Parvati — energetic, playful, heroic and kind", meta: None },
    Row { name: "Bhadra", description: "Goddess of hunting — wards off calamity, gentle Kali", meta: None },
    Row { name: "Aruna", description: "Female charioteer of the Sun — radiance of dawn", meta: None },
    Row { name: "Anala", description: "Fertility and growth — sharp intelligence", meta: None },
    Row {
        name: "Pingla", description: "Life-breath and discipline — long life, solar-lunar balance", meta: None
    },
    Row { name: "Chhuchhuka", description: "Consort of Vishnu — divine love, eternal happiness", meta: None },
    Row {
        name: "Ghora",
        description: "Shiva's supreme energy — bliss for the aware, ruin for the ignorant",
        meta: None,
    },
    Row { name: "Varahi", description: "Boar-headed shakti — rescuer of earth, rod of punishment", meta: None },
    Row { name: "Vaishnavi", description: "Energy of Vishnu — fearless, seated on Garuda", meta: None },
    Row { name: "Sita", description: "Wife of Ram — feminine power, arduous devotion", meta: None },
    Row {
        name: "Bhuvaneshi",
        description: "Three-eyed creator — dispels fear, destroys unnecessary evils",
        meta: None,
    },
    Row { name: "Bhairvi", description: "Ferocious form of Durga — beauty balanced with power", meta: None },
    Row { name: "Mangla", description: "Auspicious Gauri — happy, prosperous married life", meta: None },
    Row {
        name: "Aparijita", description: "The invincible — a form of Durga that cannot be defeated", meta: None
    },
];

const D24_ODD: [Row; 12] = [
    Row {
        name: "Skanda",
        description: "Commander of the gods' army — protection and purification through strength",
        meta: None,
    },
    Row {
        name: "Parshudhar",
        description: "Parshuram — slayer of tyrant kings, master archer and teacher",
        meta: None,
    },
    Row {
        name: "Anal",
        description: "God of fire — energy governing cooking, firearms and explosives",
        meta: None,
    },
    Row {
        name: "Vishwakarma",
        description: "Divine architect — builder of palaces, weapons and the universe",
        meta: None,
    },
    Row {
        name: "Bhaga",
        description: "Lord of destiny and marriage — distributes wealth and fortune by merit",
        meta: None,
    },
    Row {
        name: "Mitra", description: "God of oath and friendship — agents, counselors, ambassadors", meta: None
    },
    Row { name: "Maya", description: "Illusion and duality — dreams turned into reality", meta: None },
    Row {
        name: "Antaka",
        description: "Lord of death and justice — a great teacher, doing two things at once",
        meta: None,
    },
    Row { name: "Vrishdwaja", description: "Shiva's bull-rider — religious devotion and victory", meta: None },
    Row { name: "Govinda", description: "The cowherd protector — rescuer of mankind, a lover", meta: None },
    Row {
        name: "Madana", description: "Kamdev — intoxicating desire that burns the material world", meta: None
    },
    Row {
        name: "Bhima",
        description: "Mace-wielding warrior — fearless, wrathful, a blunt critic of faults",
        meta: None,
    },
];

const D40: [Row; 12] = [
    Row {
        name: "Vishnu",
        description: "The preserver — protector of good and destroyer of evil, represented by Mercury",
        meta: None,
    },
    Row {
        name: "Chandra",
        description: "Moon god — governs mind, emotions and imagination; queen and mother",
        meta: None,
    },
    Row {
        name: "Marichi",
        description: "One of the Sapt Rishis, son of Brahma — created to create the universe",
        meta: None,
    },
    Row {
        name: "Twashta",
        description: "One of the eleven Rudras — born of anger, and springs anger in his lordship",
        meta: None,
    },
    Row {
        name: "Dhata",
        description: "The giver — provides what is desired, large-hearted; opposite when afflicted",
        meta: None,
    },
    Row {
        name: "Shiva",
        description: "The Mahadev — religious guru and preceptor, bestows spiritual blessings when well placed",
        meta: None,
    },
    Row {
        name: "Ravi",
        description: "Giver of light, strength and energy — king of the planetary cabinet",
        meta: None,
    },
    Row { name: "Yama", description: "Lord of death — protector of right conduct", meta: None },
    Row {
        name: "Yakshish",
        description: "Warriors of nature — move across the universe, granting movement",
        meta: None,
    },
    Row {
        name: "Gandharva",
        description: "Male spirits of nature — creators of beautiful music and dance for the gods",
        meta: None,
    },
    Row { name: "Kala", description: "Time personified — the indicator of changes in life", meta: None },
    Row {
        name: "Varun",
        description: "God of waters and the celestial ocean — keeper of moral affairs of society",
        meta: None,
    },
];

const D45: [Row; 3] = [
    Row {
        name: "Brahma",
        description: "The creator — movable-sign energy: initiative, new beginnings and restless drive",
        meta: None,
    },
    Row {
        name: "Shiva",
        description: "The destroyer — fixed-sign energy: steadfastness, discipline and transformation",
        meta: None,
    },
    Row {
        name: "Vishnu",
        description: "The preserver — dual-sign energy: balance, adaptability and quiet endurance",
        meta: None,
    },
];

const D60_ODD: [Row; 60] = [
    Row { name: "Ghora", description: "Awful, fear, horror, weapon", meta: None },
    Row { name: "Rakshasa", description: "Demon, evil, night", meta: None },
    Row { name: "Deva", description: "One who gives, divine, light", meta: None },
    Row { name: "Kubera", description: "Wealth, prosperity, abundance", meta: None },
    Row { name: "Yaksha", description: "Protector of wealth, manipulator, nature, earth, water", meta: None },
    Row { name: "Kinner", description: "Celestial musicians, dancers, writers, poets, journalists", meta: None },
    Row { name: "Bhrasta", description: "Fallen from moral standards, manufacturer of cots, sofas", meta: None },
    Row { name: "Kulaghna", description: "Brings bad name to family, actors, cinema", meta: None },
    Row { name: "Garala", description: "Poison, gymnast, modern dancers", meta: None },
    Row { name: "Agni", description: "Fire, doing ceremonies, yagna, karmkandi", meta: None },
    Row { name: "Maya", description: "Illusion, fraud, laxmi, heads of religion", meta: None },
    Row { name: "Pretpurish", description: "Kingdom of dead, excrement, charitable persons", meta: None },
    Row { name: "Apampathy", description: "God of ocean, engaged in institutions of handicapped", meta: None },
    Row {
        name: "Devganesh",
        description: "God of wind, evil destroyer, head of village, revenue collectors",
        meta: None,
    },
    Row {
        name: "Kaal",
        description: "Time, destroyer of universe, lustful, seeker of sudden fortune",
        meta: None,
    },
    Row {
        name: "Ahibhag",
        description: "Snake, winding motion, works in clubs, cinema, pleasure trips",
        meta: None,
    },
    Row { name: "Amrita", description: "Nectar, immortality, engaged in research", meta: None },
    Row { name: "Indu", description: "Moon, government servants, civil service", meta: None },
    Row { name: "Mridu", description: "Tender, soft, army, police, protection work", meta: None },
    Row { name: "Komal", description: "Tender, soft, delicate, deals in fruits/veg, naturopath", meta: None },
    Row { name: "Herambh", description: "Boastful hero, directors of dance/drama/music, teachers", meta: None },
    Row { name: "Brahma", description: "Creator, new venture, deals in spices", meta: None },
    Row { name: "Vishnu", description: "Preserver, deals in prohibited items", meta: None },
    Row { name: "Maheswara", description: "Destroyer, landlords, heads of village", meta: None },
    Row { name: "Dev", description: "One who gives. Experts in music", meta: None },
    Row { name: "Ardra", description: "Wet, life, saints, head of religious institutions", meta: None },
    Row { name: "Kalinash", description: "Destroyer of sin and bad thoughts, wise men, astrologers", meta: None },
    Row { name: "Kshitees", description: "Ruler of earth. Deals in items of decoration, beauty, art", meta: None },
    Row {
        name: "Kamlakar",
        description: "Lake full of lotus, prosperous. Deals in medicine/pharmacy",
        meta: None,
    },
    Row {
        name: "Gulika",
        description: "Son of Saturn. Dealer of household goods/electronics/cosmetics",
        meta: None,
    },
    Row { name: "Mrityu", description: "Death. Transport jobs, drivers, loaders, labourers", meta: None },
    Row { name: "Kaal", description: "Time. Jobs of pottery/crockery/cutlery", meta: None },
    Row { name: "Devagni", description: "Fire. Agriculturist, farm owner, traders of produce", meta: None },
    Row { name: "Ghora", description: "Fearful. Entrepreneurs/industrialists/wholesale traders", meta: None },
    Row { name: "Yama", description: "God of death. Moral duties, plastic/leather/rubber goods", meta: None },
    Row { name: "Kantaka", description: "Thorn. Enemy. Tillers of soil. Drivers of heavy machines", meta: None },
    Row { name: "Sudha", description: "Nectar. Learned person, professor, teacher", meta: None },
    Row { name: "Amrita", description: "Immortal. Research scholars/scientists", meta: None },
    Row { name: "Poorna Chandra", description: "Full moon. Book publishers, printers, librarians", meta: None },
    Row {
        name: "Visha dhagdha",
        description: "Burnt with poison. Deals with cloth, washerman/printer/dyers",
        meta: None,
    },
    Row { name: "Kulnash", description: "Destroyer of lineage. Export/import, long journeys", meta: None },
    Row {
        name: "Vanskshya",
        description: "Destroyer of race. Head of religious institutes, high-level scholars",
        meta: None,
    },
    Row { name: "Utpata", description: "Unusual events, scholars of higher knowledge in vedas", meta: None },
    Row { name: "Kala", description: "Time. End, bard, receptionist", meta: None },
    Row {
        name: "Somya",
        description: "Gentle. Sober. Great warriors, heads of military, defence/police",
        meta: None,
    },
    Row { name: "Komal", description: "Delicate. Top officials of government. Bureaucrats", meta: None },
    Row { name: "Sheetal", description: "Cool. Scholars of mathematics/computer/astronomers/finance", meta: None },
    Row { name: "Drastakaral", description: "Having frightful teeth, who awards punishment", meta: None },
    Row {
        name: "Chandramukhi",
        description: "Beautiful. Commit heinous crime, torturers, hangman, robbers",
        meta: None,
    },
    Row { name: "Praveen", description: "Skilled. Deals in all types of fuel items", meta: None },
    Row { name: "Kaalpavaka", description: "Fire eternal. Traders of fruits/vegetables, hoteliers", meta: None },
    Row { name: "Dandayudha", description: "Stick. Law enforcement authorities", meta: None },
    Row { name: "Nirmal", description: "Pure. Engaged in trade of gold and jewels", meta: None },
    Row { name: "Somya", description: "Gentle. Mining of gold/rich metal, land cultivators", meta: None },
    Row { name: "Kroor", description: "Cruel. Business of milk/meat/soft drinks", meta: None },
    Row { name: "Atisheetal", description: "Very cold. Performer of yagnas, priests", meta: None },
    Row { name: "Amrita", description: "Nectar. Preacher of vedas", meta: None },
    Row { name: "Payodhi", description: "Ocean of milk. Heads of institutions", meta: None },
    Row { name: "Bhraman", description: "Wandering. Beggars, take gifts as charity", meta: None },
    Row {
        name: "Indurekha",
        description: "Digit of moon. Fisherman, trader of pearl, owner of gardens",
        meta: None,
    },
];

/// D27: (deity, nakshatra, description) per part.
const D27: [(&str, &str, &str); 27] = [
    ("Ashwini Kumar", "Ashwini", "Twin physicians of the gods — swift healing, but can prescribe two ailments"),
    ("Yama", "Bharani", "God of death and dharma — right conduct and judgment of karma"),
    ("Agni", "Krittika", "Fire god — energy and activity; when afflicted, the life force is lost"),
    (
        "Brahma",
        "Rohini",
        "Celestial father — protection and care when well-placed, genetic disease when afflicted",
    ),
    ("Soma", "Mrigashira", "Moon, lord of medicine — restless search for worldly things, multiple ailments"),
    ("Rudra", "Ardra", "Fierce healer form of Shiva — suffering turned to healing, leader of the nervous system"),
    ("Aditi", "Punarvasu", "Mother of the Sun — great activity and vitality, repetition of health issues"),
    ("Jiva", "Pushya", "Guru of the gods — wise counsel and protection from disease"),
    (
        "Sarpa",
        "Ashlesha",
        "Serpent deities — waterborne and deep-seated disease, freedom from poison when well-placed",
    ),
    ("Pitra", "Magha", "Departed ancestors — inherited strength or ailments handed down from forefathers"),
    (
        "Bhaga",
        "Purva Phalguni",
        "Enjoyment and beauty — self-centred care of the body, intolerant of ugliness or disease",
    ),
    ("Aryama", "Uttara Phalguni", "Helper — maintains strength and shape, shows the way to cure a disease"),
    ("Ravi", "Hasta", "First ray of the Sun — curative power, end of night and start of a new day"),
    ("Tvashta", "Chitra", "Divine architect — creates with the five elements, careless of the final result"),
    ("Vayu", "Swati", "Life-breath — restless wandering mind, unsteady health"),
    ("Shakragni", "Vishakha", "Indra and Agni combined — ruin through overindulgence and forbidden acts"),
    (
        "Mitra",
        "Anuradha",
        "Friend — root of both cure and illness; uncontrolled friendship can harm body and mind",
    ),
    ("Indra", "Jyeshtha", "King of the gods — sound health when unafflicted, self-inflicted harm when afflicted"),
    ("Nirriti", "Moola", "Goddess of death — destroys worldly attachment, careless indifference to the body"),
    ("Jal", "Purva Ashadha", "Water — deep, hidden water-related ailments; cure by water"),
    (
        "Vishvedeva",
        "Uttara Ashadha",
        "Universal gods — protector and provider of the whole body; weak body when afflicted",
    ),
    ("Vishnu", "Shravana", "The preserver — nourishes the body, normally enjoys good health"),
    ("Asht Vasu", "Dhanishtha", "The eight Vasus — protection, good health and long life"),
    ("Varuna", "Shatabhisha", "Lord of water — nectar of life; water-related problems when afflicted"),
    (
        "Ajapaat",
        "Purva Bhadrapada",
        "One-footed goat form of Shiva — destruction of disease or of the body itself",
    ),
    ("Ahirbudhnya", "Uttara Bhadrapada", "Serpent of the depths — both protective and destructive"),
    ("Pushan", "Revati", "Prosperer, lord of light — dispeller of darkness; cure through change of treatment"),
];

const D30_ODD_BANDS: [(f64, &str); 5] =
    [(5.0, "Mars"), (10.0, "Saturn"), (18.0, "Jupiter"), (25.0, "Mercury"), (30.0, "Venus")];

const D30_EVEN_BANDS: [(f64, &str); 5] =
    [(5.0, "Venus"), (12.0, "Mercury"), (20.0, "Jupiter"), (25.0, "Saturn"), (30.0, "Mars")];

/// D30 deity by band planet: (planet, deity, element, description).
const D30_BY_PLANET: [(&str, &str, &str, &str); 5] = [
    ("Mars", "Agni", "Fire", "Impulsive action, physical vitality and the body's own judgment of health"),
    ("Saturn", "Vayu", "Air", "Nervous system strain, chronic conditions and how one adapts to adversity"),
    (
        "Jupiter",
        "Indra",
        "Ether",
        "Spiritual protection, big-picture understanding and recovery from illness or sorrow",
    ),
    (
        "Mercury",
        "Kubera",
        "Earth",
        "Worldly wisdom, stress management and organizing life through material hardship",
    ),
    ("Venus", "Varuna", "Water", "Emotional regulation, reproductive health and overall comfort"),
];

/// The vargas that carry a deity scheme, as (code, name), in ascending order.
pub const DEITY_VARGAS: [(&str, &str); 14] = [
    ("D2", "Hora"),
    ("D3", "Drekkana"),
    ("D4", "Chaturthamsa"),
    ("D7", "Saptamsa"),
    ("D10", "Dasamsa"),
    ("D12", "Dwadasamsa"),
    ("D16", "Shodasamsa"),
    ("D20", "Vimsamsa"),
    ("D24", "Chaturvimsamsa"),
    ("D27", "Nakshatramsa"),
    ("D30", "Trimsamsa"),
    ("D40", "Khavedamsa"),
    ("D45", "Akshavedamsa"),
    ("D60", "Shashtiamsa"),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// A D1 longitude: sign 0 = Aries … 11 = Pisces, plus degrees and minutes.
    fn lon(sign: u32, deg: f64, min: f64) -> f64 {
        sign as f64 * 30.0 + deg + min / 60.0
    }
    fn name(code: &str, l: f64) -> Option<&'static str> {
        deity_for(code, l).map(|d| d.name)
    }

    #[test]
    fn a_varga_without_a_deity_scheme_has_none() {
        assert!(deity_for("D9", lon(0, 5.0, 0.0)).is_none());
        assert!(deity_for("D1", lon(0, 5.0, 0.0)).is_none());
    }

    #[test]
    fn d60_counts_forward_in_odd_signs_and_back_in_even() {
        assert_eq!(name("D60", lon(0, 0.0, 15.0)), Some("Ghora"));
        assert_eq!(name("D60", lon(1, 0.0, 15.0)), Some("Indurekha"));
    }

    #[test]
    fn d2_odd_sign_first_half_is_the_suns_hora() {
        assert_eq!(name("D2", lon(0, 5.0, 0.0)), Some("Vishnu"));
        assert_eq!(name("D2", lon(0, 20.0, 0.0)), Some("Lakshmi"));
        assert_eq!(name("D2", lon(1, 5.0, 0.0)), Some("Lakshmi"));
    }

    #[test]
    fn d10_odd_sign_starts_at_indra_even_at_ananta() {
        assert_eq!(name("D10", lon(0, 1.0, 0.0)), Some("Indra"));
        assert_eq!(name("D10", lon(1, 1.0, 0.0)), Some("Ananta"));
    }

    #[test]
    fn d27_maps_each_part_to_a_nakshatra_in_order() {
        let d = deity_for("D27", lon(0, 0.0, 30.0)).unwrap();
        assert_eq!(d.name, "Ashwini Kumar");
        assert!(d.meta.unwrap().contains("Ashwini"));
    }

    #[test]
    fn d30_uses_the_unequal_planetary_bands() {
        assert_eq!(name("D30", lon(0, 3.0, 0.0)), Some("Agni"));
        assert_eq!(name("D30", lon(1, 3.0, 0.0)), Some("Varuna"));
    }

    #[test]
    fn every_listed_deity_varga_resolves_to_a_deity() {
        for (code, _) in DEITY_VARGAS {
            assert!(deity_for(code, lon(2, 12.0, 40.0)).is_some(), "{code}");
        }
    }
}
