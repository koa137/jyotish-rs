// Presiding deities of the Parasari divisional charts (vargas). Each deity is a
// pure function of a planet's D1 longitude — its degree within its rasi, plus
// the rasi's parity/element — mapped onto the standard division scheme for that
// varga. Ported from the d60_deities reference dataset (BPHS ch. 6–7).

const ZODIAC = [
  "Aries",
  "Taurus",
  "Gemini",
  "Cancer",
  "Leo",
  "Virgo",
  "Libra",
  "Scorpio",
  "Sagittarius",
  "Capricorn",
  "Aquarius",
  "Pisces",
];

/** A presiding deity, with optional division number and a short meta line. */
export type Deity = {
  name: string;
  description: string;
  /** 1-based division the planet falls in (where meaningful). */
  division?: number;
  /** Extra qualifiers for this varga (direction, ruling planet, element…). */
  meta?: string;
};

/** The vargas that carry a deity scheme, in ascending order. */
export const DEITY_VARGAS: { code: string; name: string }[] = [
  { code: "D2", name: "Hora" },
  { code: "D3", name: "Drekkana" },
  { code: "D4", name: "Chaturthamsa" },
  { code: "D7", name: "Saptamsa" },
  { code: "D10", name: "Dasamsa" },
  { code: "D12", name: "Dwadasamsa" },
  { code: "D16", name: "Shodasamsa" },
  { code: "D20", name: "Vimsamsa" },
  { code: "D24", name: "Chaturvimsamsa" },
  { code: "D27", name: "Nakshatramsa" },
  { code: "D30", name: "Trimsamsa" },
  { code: "D40", name: "Khavedamsa" },
  { code: "D45", name: "Akshavedamsa" },
  { code: "D60", name: "Shashtiamsa" },
];

type D = { name: string; description: string };

// ─── D2 Hora ────────────────────────────────────────────────────────────────
const D2 = {
  sun: { name: "Vishnu", description: "Wealth earned through power, position and self-effort" },
  moon: { name: "Lakshmi", description: "Wealth that flows through comfort, family and passive means" },
};

// ─── D3 Drekkana (sage/type per part, sign from the classical table) ──────────
type Drek = { gender: string; sign: string; category: string; type: string };
const DREKKANA: Record<string, [Drek, Drek, Drek]> = {
  Aries: [
    { gender: "Male", sign: "Aries", category: "Ayudh, Chatuspad", type: "Movable (Narad)" },
    { gender: "Female", sign: "Leo", category: "Ayudh, Chatuspad, Pakshi", type: "Fixed (Agastya)" },
    { gender: "Male", sign: "Sagittarius", category: "Ayudh", type: "Dual (Durvasa)" },
  ],
  Taurus: [
    { gender: "Female", sign: "Taurus", category: "Chatuspad", type: "Fixed (Agastya)" },
    { gender: "Male", sign: "Virgo", category: "Sarpa, Chatuspad", type: "Dual (Durvasa)" },
    { gender: "Male", sign: "Capricorn", category: "Chatuspad", type: "Movable (Narad)" },
  ],
  Gemini: [
    { gender: "Female", sign: "Gemini", category: "Chatuspad", type: "Dual (Durvasa)" },
    { gender: "Male", sign: "Libra", category: "Ayudh, Pakshi", type: "Movable (Narad)" },
    { gender: "Male", sign: "Aquarius", category: "Ayudh", type: "Fixed (Agastya)" },
  ],
  Cancer: [
    { gender: "Male", sign: "Cancer", category: "Ayudh, Varaha", type: "Movable (Narad)" },
    { gender: "Female", sign: "Scorpio", category: "Sarpa", type: "Fixed (Agastya)" },
    { gender: "Male", sign: "Pisces", category: "Sarpa", type: "Dual (Durvasa)" },
  ],
  Leo: [
    { gender: "Male", sign: "Leo", category: "Ayudh, Chatuspad, Pakshi", type: "Fixed (Agastya)" },
    { gender: "Male", sign: "Sagittarius", category: "Ayudh", type: "Dual (Durvasa)" },
    { gender: "Male", sign: "Aries", category: "Ayudh, Chatuspad", type: "Movable (Narad)" },
  ],
  Virgo: [
    { gender: "Female", sign: "Virgo", category: "Pakshi", type: "Dual (Durvasa)" },
    { gender: "Male", sign: "Capricorn", category: "Pakshi", type: "Movable (Narad)" },
    { gender: "Male", sign: "Taurus", category: "Pakshi", type: "Fixed (Agastya)" },
  ],
  Libra: [
    { gender: "Male", sign: "Libra", category: "Pakshi", type: "Movable (Narad)" },
    { gender: "Male", sign: "Aquarius", category: "Pakshi", type: "Fixed (Agastya)" },
    { gender: "Male", sign: "Gemini", category: "Chatuspad", type: "Dual (Durvasa)" },
  ],
  Scorpio: [
    { gender: "Female", sign: "Scorpio", category: "Sarpa", type: "Fixed (Agastya)" },
    { gender: "Female", sign: "Pisces", category: "Sarpa, Pakshi", type: "Dual (Durvasa)" },
    { gender: "Male", sign: "Cancer", category: "Chatuspad", type: "Movable (Narad)" },
  ],
  Sagittarius: [
    { gender: "Male", sign: "Sagittarius", category: "Pakshi", type: "Dual (Durvasa)" },
    { gender: "Female", sign: "Aries", category: "Ratna Bhandhar", type: "Movable (Narad)" },
    { gender: "Male", sign: "Leo", category: "Ayudh", type: "Fixed (Agastya)" },
  ],
  Capricorn: [
    { gender: "Male", sign: "Capricorn", category: "Chatuspad, Pakshi, Nigada", type: "Movable (Narad)" },
    { gender: "Female", sign: "Taurus", category: "Chatuspad", type: "Fixed (Agastya)" },
    { gender: "Male", sign: "Virgo", category: "Chatuspad", type: "Dual (Durvasa)" },
  ],
  Aquarius: [
    { gender: "Male", sign: "Aquarius", category: "Ayudh", type: "Fixed (Agastya)" },
    { gender: "Female", sign: "Gemini", category: "Ayudh", type: "Dual (Durvasa)" },
    { gender: "Male", sign: "Libra", category: "Ayudh", type: "Movable (Narad)" },
  ],
  Pisces: [
    { gender: "Male", sign: "Pisces", category: "Ayudh", type: "Dual (Durvasa)" },
    { gender: "Female", sign: "Cancer", category: "Ayudh", type: "Movable (Narad)" },
    { gender: "Male", sign: "Scorpio", category: "Sarpa", type: "Fixed (Agastya)" },
  ],
};

// ─── D4 Chaturthamsa ──────────────────────────────────────────────────────────
const D4: D[] = [
  { name: "Sanaka", description: "Eternal sage-child, purity and primal wisdom" },
  { name: "Sanada", description: "Bliss of renunciation, detachment from worldly ties" },
  { name: "Sanata Kumar", description: "Eternal youth, celibate discipline and inner knowledge" },
  { name: "Sanatana", description: "Everlasting dharma, timeless spiritual order" },
];

// ─── D7 Saptamsa ──────────────────────────────────────────────────────────────
const D7: D[] = [
  { name: "Kshar", description: "Salt ocean, harsh trials and worldly struggle" },
  { name: "Kshira", description: "Milk ocean, nourishment and maternal care" },
  { name: "Dadhi", description: "Curd ocean, transformation and cultured growth" },
  { name: "Aiyam", description: "Ghee ocean, sanctity and ritual abundance" },
  { name: "Ikshu", description: "Sugarcane-juice ocean, sweetness and pleasure" },
  { name: "Madhya", description: "Wine ocean, intoxication and heightened passion" },
  { name: "Suddha Jal", description: "Pure water ocean, clarity and spiritual purity" },
];

// ─── D10 Dasamsa (odd; even = reversed) ──────────────────────────────────────
const D10_ODD = [
  { name: "Indra", meta: "East · Sun", description: "King of gods — power, peace and government service" },
  { name: "Agni", meta: "South East · Venus", description: "Prosperity and burnt-away sorrow — fire, police, army" },
  { name: "Yama", meta: "South · Mars", description: "Lord of death and law — judges, lawyers, bureaucrats" },
  {
    name: "Rakshasha",
    meta: "South West · Rahu",
    description: "Instinct over intellect — law-breakers or those who handle them",
  },
  { name: "Varuna", meta: "West · Saturn", description: "God of water — foreign travel, depth of thought, shipping" },
  { name: "Vayu", meta: "North West · Moon", description: "Ever-wandering — writers, teachers and restless thinkers" },
  {
    name: "Kubera",
    meta: "North · Mercury",
    description: "Lord of money — unshakable, tax and accounting professions",
  },
  {
    name: "Ishana",
    meta: "North East · Jupiter",
    description: "Divine blessing and peace — priests, consultants, bankers",
  },
  { name: "Brahma", meta: "Downward · 4th House", description: "The creator — roots, wisdom and inner contentment" },
  { name: "Ananta", meta: "Upward · 10th House", description: "The immeasurable zenith — fame that spreads worldwide" },
];

// ─── D12 Dwadasamsa ──────────────────────────────────────────────────────────
const D12: D[] = [
  { name: "Ganesha", description: "Remover of obstacles, lord of new beginnings" },
  { name: "Ashwini Kumara", description: "Divine physicians, healing and vitality" },
  { name: "Yama", description: "God of dharma and death, justice and time" },
  { name: "Ahi", description: "Serpent deity, hidden depths, binding forces" },
];

// ─── D16 Shodasamsa (odd; even = reversed) ───────────────────────────────────
const D16_ODD: D[] = [
  { name: "Brahma", description: "The creator — happiness through creating, learning and new beginnings" },
  { name: "Vishnu", description: "The preserver — happiness through order, discipline and material comfort" },
  { name: "Mahesh", description: "Destroyer of evil — troubles, accidents and enforced discipline" },
  { name: "Sun", description: "The life-giver — power, authority, fame and pride in achievement" },
];

// ─── D20 Vimsamsa (odd and even are distinct lists) ──────────────────────────
const D20_ODD: D[] = [
  { name: "Kali", description: "Force of time and change — knowledge of ultimate reality" },
  { name: "Gauri", description: "Beauty through penance — purity, austerity and granted wishes" },
  { name: "Jaya", description: "Victory and protection — solitude, light food, silent meditation" },
  { name: "Laxmi", description: "Wealth and fortune — prosperity, harmony, relief from money worries" },
  { name: "Vijaya", description: "Celebration of victory — conquest of evil, self-control" },
  { name: "Vimla", description: "Purity — shakti of Jagannath, blessings through devotion" },
  { name: "Sati", description: "Courage and honour — sincerity that meets humiliation" },
  { name: "Tara", description: "Star of birth and death — protector of family, mysticism" },
  { name: "Jwalamukhi", description: "Goddess of flame — fiery, passionate speech" },
  { name: "Shweta", description: "White purity — pure knowledge, linked to Saraswati" },
  { name: "Lalita", description: "Mahavidya of art and culture — refined worship as Sri Chakra" },
  { name: "Baglamukhi", description: "Mahavidya — commands speech, hypnotic and binding power" },
  { name: "Pratyangira", description: "Lion-headed tantrik goddess — magical power, worshipped for personal gain" },
  { name: "Sachi", description: "Wife of Indra — wrath, jealousy and evil intent" },
  { name: "Raudri", description: "Terrifying Rudra energy — destroyer of sin and evil thought" },
  { name: "Bhavani", description: "Ferocious life-giver — creative energy, mercy, slayer of evil" },
  { name: "Varada", description: "Giver of boons — charity, compassion, husband and child" },
  { name: "Jaya", description: "Victory and protection — solitude, light food, silent meditation" },
  { name: "Tripura", description: "Radiant divine knowledge — grants all sixteen desires" },
  { name: "Samukhi", description: "Good face and beauty — worship for beauty of life" },
];
const D20_EVEN: D[] = [
  { name: "Daya", description: "Compassion — sins washed away, blessings of Lord Ram" },
  { name: "Medha", description: "Sacrifice and intelligence — Laxmi and Saraswati combined" },
  { name: "Chinna-shirsha", description: "Self-sacrifice — courage and discernment" },
  { name: "Pishachini", description: "Leader of demons — tantrik worship and shakti sadhna" },
  { name: "Dhoomavati", description: "Eternal widow — fearsome, blesses adversity, dark forces" },
  { name: "Matangi", description: "Dark Saraswati — command over speech, creativity, knowledge" },
  { name: "Bala", description: "Young Parvati — energetic, playful, heroic and kind" },
  { name: "Bhadra", description: "Goddess of hunting — wards off calamity, gentle Kali" },
  { name: "Aruna", description: "Female charioteer of the Sun — radiance of dawn" },
  { name: "Anala", description: "Fertility and growth — sharp intelligence" },
  { name: "Pingla", description: "Life-breath and discipline — long life, solar-lunar balance" },
  { name: "Chhuchhuka", description: "Consort of Vishnu — divine love, eternal happiness" },
  { name: "Ghora", description: "Shiva's supreme energy — bliss for the aware, ruin for the ignorant" },
  { name: "Varahi", description: "Boar-headed shakti — rescuer of earth, rod of punishment" },
  { name: "Vaishnavi", description: "Energy of Vishnu — fearless, seated on Garuda" },
  { name: "Sita", description: "Wife of Ram — feminine power, arduous devotion" },
  { name: "Bhuvaneshi", description: "Three-eyed creator — dispels fear, destroys unnecessary evils" },
  { name: "Bhairvi", description: "Ferocious form of Durga — beauty balanced with power" },
  { name: "Mangla", description: "Auspicious Gauri — happy, prosperous married life" },
  { name: "Aparijita", description: "The invincible — a form of Durga that cannot be defeated" },
];

// ─── D24 Chaturvimsamsa (odd; even = reversed) ───────────────────────────────
const D24_ODD: D[] = [
  { name: "Skanda", description: "Commander of the gods' army — protection and purification through strength" },
  { name: "Parshudhar", description: "Parshuram — slayer of tyrant kings, master archer and teacher" },
  { name: "Anal", description: "God of fire — energy governing cooking, firearms and explosives" },
  { name: "Vishwakarma", description: "Divine architect — builder of palaces, weapons and the universe" },
  { name: "Bhaga", description: "Lord of destiny and marriage — distributes wealth and fortune by merit" },
  { name: "Mitra", description: "God of oath and friendship — agents, counselors, ambassadors" },
  { name: "Maya", description: "Illusion and duality — dreams turned into reality" },
  { name: "Antaka", description: "Lord of death and justice — a great teacher, doing two things at once" },
  { name: "Vrishdwaja", description: "Shiva's bull-rider — religious devotion and victory" },
  { name: "Govinda", description: "The cowherd protector — rescuer of mankind, a lover" },
  { name: "Madana", description: "Kamdev — intoxicating desire that burns the material world" },
  { name: "Bhima", description: "Mace-wielding warrior — fearless, wrathful, a blunt critic of faults" },
];

// ─── D27 Nakshatramsa (single list; each part = one nakshatra) ────────────────
const D27: (D & { nak: string })[] = [
  {
    name: "Ashwini Kumar",
    nak: "Ashwini",
    description: "Twin physicians of the gods — swift healing, but can prescribe two ailments",
  },
  { name: "Yama", nak: "Bharani", description: "God of death and dharma — right conduct and judgment of karma" },
  {
    name: "Agni",
    nak: "Krittika",
    description: "Fire god — energy and activity; when afflicted, the life force is lost",
  },
  {
    name: "Brahma",
    nak: "Rohini",
    description: "Celestial father — protection and care when well-placed, genetic disease when afflicted",
  },
  {
    name: "Soma",
    nak: "Mrigashira",
    description: "Moon, lord of medicine — restless search for worldly things, multiple ailments",
  },
  {
    name: "Rudra",
    nak: "Ardra",
    description: "Fierce healer form of Shiva — suffering turned to healing, leader of the nervous system",
  },
  {
    name: "Aditi",
    nak: "Punarvasu",
    description: "Mother of the Sun — great activity and vitality, repetition of health issues",
  },
  { name: "Jiva", nak: "Pushya", description: "Guru of the gods — wise counsel and protection from disease" },
  {
    name: "Sarpa",
    nak: "Ashlesha",
    description: "Serpent deities — waterborne and deep-seated disease, freedom from poison when well-placed",
  },
  {
    name: "Pitra",
    nak: "Magha",
    description: "Departed ancestors — inherited strength or ailments handed down from forefathers",
  },
  {
    name: "Bhaga",
    nak: "Purva Phalguni",
    description: "Enjoyment and beauty — self-centred care of the body, intolerant of ugliness or disease",
  },
  {
    name: "Aryama",
    nak: "Uttara Phalguni",
    description: "Helper — maintains strength and shape, shows the way to cure a disease",
  },
  {
    name: "Ravi",
    nak: "Hasta",
    description: "First ray of the Sun — curative power, end of night and start of a new day",
  },
  {
    name: "Tvashta",
    nak: "Chitra",
    description: "Divine architect — creates with the five elements, careless of the final result",
  },
  { name: "Vayu", nak: "Swati", description: "Life-breath — restless wandering mind, unsteady health" },
  {
    name: "Shakragni",
    nak: "Vishakha",
    description: "Indra and Agni combined — ruin through overindulgence and forbidden acts",
  },
  {
    name: "Mitra",
    nak: "Anuradha",
    description: "Friend — root of both cure and illness; uncontrolled friendship can harm body and mind",
  },
  {
    name: "Indra",
    nak: "Jyeshtha",
    description: "King of the gods — sound health when unafflicted, self-inflicted harm when afflicted",
  },
  {
    name: "Nirriti",
    nak: "Moola",
    description: "Goddess of death — destroys worldly attachment, careless indifference to the body",
  },
  { name: "Jal", nak: "Purva Ashadha", description: "Water — deep, hidden water-related ailments; cure by water" },
  {
    name: "Vishvedeva",
    nak: "Uttara Ashadha",
    description: "Universal gods — protector and provider of the whole body; weak body when afflicted",
  },
  { name: "Vishnu", nak: "Shravana", description: "The preserver — nourishes the body, normally enjoys good health" },
  { name: "Asht Vasu", nak: "Dhanishtha", description: "The eight Vasus — protection, good health and long life" },
  {
    name: "Varuna",
    nak: "Shatabhisha",
    description: "Lord of water — nectar of life; water-related problems when afflicted",
  },
  {
    name: "Ajapaat",
    nak: "Purva Bhadrapada",
    description: "One-footed goat form of Shiva — destruction of disease or of the body itself",
  },
  {
    name: "Ahirbudhnya",
    nak: "Uttara Bhadrapada",
    description: "Serpent of the depths — both protective and destructive",
  },
  {
    name: "Pushan",
    nak: "Revati",
    description: "Prosperer, lord of light — dispeller of darkness; cure through change of treatment",
  },
];

// ─── D30 Trimsamsa (unequal planetary bands) ─────────────────────────────────
type Band = { end: number; planet: string };
const D30_ODD_BANDS: Band[] = [
  { end: 5, planet: "Mars" },
  { end: 10, planet: "Saturn" },
  { end: 18, planet: "Jupiter" },
  { end: 25, planet: "Mercury" },
  { end: 30, planet: "Venus" },
];
const D30_EVEN_BANDS: Band[] = [
  { end: 5, planet: "Venus" },
  { end: 12, planet: "Mercury" },
  { end: 20, planet: "Jupiter" },
  { end: 25, planet: "Saturn" },
  { end: 30, planet: "Mars" },
];
const D30_BY_PLANET: Record<string, D & { element: string }> = {
  Mars: {
    name: "Agni",
    element: "Fire",
    description: "Impulsive action, physical vitality and the body's own judgment of health",
  },
  Saturn: {
    name: "Vayu",
    element: "Air",
    description: "Nervous system strain, chronic conditions and how one adapts to adversity",
  },
  Jupiter: {
    name: "Indra",
    element: "Ether",
    description: "Spiritual protection, big-picture understanding and recovery from illness or sorrow",
  },
  Mercury: {
    name: "Kubera",
    element: "Earth",
    description: "Worldly wisdom, stress management and organizing life through material hardship",
  },
  Venus: {
    name: "Varuna",
    element: "Water",
    description: "Emotional regulation, reproductive health and overall comfort",
  },
};

// ─── D40 Khavedamsa (single list, cycles) ────────────────────────────────────
const D40: D[] = [
  { name: "Vishnu", description: "The preserver — protector of good and destroyer of evil, represented by Mercury" },
  { name: "Chandra", description: "Moon god — governs mind, emotions and imagination; queen and mother" },
  { name: "Marichi", description: "One of the Sapt Rishis, son of Brahma — created to create the universe" },
  { name: "Twashta", description: "One of the eleven Rudras — born of anger, and springs anger in his lordship" },
  { name: "Dhata", description: "The giver — provides what is desired, large-hearted; opposite when afflicted" },
  {
    name: "Shiva",
    description: "The Mahadev — religious guru and preceptor, bestows spiritual blessings when well placed",
  },
  { name: "Ravi", description: "Giver of light, strength and energy — king of the planetary cabinet" },
  { name: "Yama", description: "Lord of death — protector of right conduct" },
  { name: "Yakshish", description: "Warriors of nature — move across the universe, granting movement" },
  { name: "Gandharva", description: "Male spirits of nature — creators of beautiful music and dance for the gods" },
  { name: "Kala", description: "Time personified — the indicator of changes in life" },
  { name: "Varun", description: "God of waters and the celestial ocean — keeper of moral affairs of society" },
];

// ─── D45 Akshavedamsa (Brahma/Shiva/Vishnu by resulting-sign quality) ────────
const D45: D[] = [
  { name: "Brahma", description: "The creator — movable-sign energy: initiative, new beginnings and restless drive" },
  { name: "Shiva", description: "The destroyer — fixed-sign energy: steadfastness, discipline and transformation" },
  { name: "Vishnu", description: "The preserver — dual-sign energy: balance, adaptability and quiet endurance" },
];

// ─── D60 Shashtiamsa (odd; even = reversed) ──────────────────────────────────
const D60_ODD: D[] = [
  { name: "Ghora", description: "Awful, fear, horror, weapon" },
  { name: "Rakshasa", description: "Demon, evil, night" },
  { name: "Deva", description: "One who gives, divine, light" },
  { name: "Kubera", description: "Wealth, prosperity, abundance" },
  { name: "Yaksha", description: "Protector of wealth, manipulator, nature, earth, water" },
  { name: "Kinner", description: "Celestial musicians, dancers, writers, poets, journalists" },
  { name: "Bhrasta", description: "Fallen from moral standards, manufacturer of cots, sofas" },
  { name: "Kulaghna", description: "Brings bad name to family, actors, cinema" },
  { name: "Garala", description: "Poison, gymnast, modern dancers" },
  { name: "Agni", description: "Fire, doing ceremonies, yagna, karmkandi" },
  { name: "Maya", description: "Illusion, fraud, laxmi, heads of religion" },
  { name: "Pretpurish", description: "Kingdom of dead, excrement, charitable persons" },
  { name: "Apampathy", description: "God of ocean, engaged in institutions of handicapped" },
  { name: "Devganesh", description: "God of wind, evil destroyer, head of village, revenue collectors" },
  { name: "Kaal", description: "Time, destroyer of universe, lustful, seeker of sudden fortune" },
  { name: "Ahibhag", description: "Snake, winding motion, works in clubs, cinema, pleasure trips" },
  { name: "Amrita", description: "Nectar, immortality, engaged in research" },
  { name: "Indu", description: "Moon, government servants, civil service" },
  { name: "Mridu", description: "Tender, soft, army, police, protection work" },
  { name: "Komal", description: "Tender, soft, delicate, deals in fruits/veg, naturopath" },
  { name: "Herambh", description: "Boastful hero, directors of dance/drama/music, teachers" },
  { name: "Brahma", description: "Creator, new venture, deals in spices" },
  { name: "Vishnu", description: "Preserver, deals in prohibited items" },
  { name: "Maheswara", description: "Destroyer, landlords, heads of village" },
  { name: "Dev", description: "One who gives. Experts in music" },
  { name: "Ardra", description: "Wet, life, saints, head of religious institutions" },
  { name: "Kalinash", description: "Destroyer of sin and bad thoughts, wise men, astrologers" },
  { name: "Kshitees", description: "Ruler of earth. Deals in items of decoration, beauty, art" },
  { name: "Kamlakar", description: "Lake full of lotus, prosperous. Deals in medicine/pharmacy" },
  { name: "Gulika", description: "Son of Saturn. Dealer of household goods/electronics/cosmetics" },
  { name: "Mrityu", description: "Death. Transport jobs, drivers, loaders, labourers" },
  { name: "Kaal", description: "Time. Jobs of pottery/crockery/cutlery" },
  { name: "Devagni", description: "Fire. Agriculturist, farm owner, traders of produce" },
  { name: "Ghora", description: "Fearful. Entrepreneurs/industrialists/wholesale traders" },
  { name: "Yama", description: "God of death. Moral duties, plastic/leather/rubber goods" },
  { name: "Kantaka", description: "Thorn. Enemy. Tillers of soil. Drivers of heavy machines" },
  { name: "Sudha", description: "Nectar. Learned person, professor, teacher" },
  { name: "Amrita", description: "Immortal. Research scholars/scientists" },
  { name: "Poorna Chandra", description: "Full moon. Book publishers, printers, librarians" },
  { name: "Visha dhagdha", description: "Burnt with poison. Deals with cloth, washerman/printer/dyers" },
  { name: "Kulnash", description: "Destroyer of lineage. Export/import, long journeys" },
  { name: "Vanskshya", description: "Destroyer of race. Head of religious institutes, high-level scholars" },
  { name: "Utpata", description: "Unusual events, scholars of higher knowledge in vedas" },
  { name: "Kala", description: "Time. End, bard, receptionist" },
  { name: "Somya", description: "Gentle. Sober. Great warriors, heads of military, defence/police" },
  { name: "Komal", description: "Delicate. Top officials of government. Bureaucrats" },
  { name: "Sheetal", description: "Cool. Scholars of mathematics/computer/astronomers/finance" },
  { name: "Drastakaral", description: "Having frightful teeth, who awards punishment" },
  { name: "Chandramukhi", description: "Beautiful. Commit heinous crime, torturers, hangman, robbers" },
  { name: "Praveen", description: "Skilled. Deals in all types of fuel items" },
  { name: "Kaalpavaka", description: "Fire eternal. Traders of fruits/vegetables, hoteliers" },
  { name: "Dandayudha", description: "Stick. Law enforcement authorities" },
  { name: "Nirmal", description: "Pure. Engaged in trade of gold and jewels" },
  { name: "Somya", description: "Gentle. Mining of gold/rich metal, land cultivators" },
  { name: "Kroor", description: "Cruel. Business of milk/meat/soft drinks" },
  { name: "Atisheetal", description: "Very cold. Performer of yagnas, priests" },
  { name: "Amrita", description: "Nectar. Preacher of vedas" },
  { name: "Payodhi", description: "Ocean of milk. Heads of institutions" },
  { name: "Bhraman", description: "Wandering. Beggars, take gifts as charity" },
  { name: "Indurekha", description: "Digit of moon. Fisherman, trader of pearl, owner of gardens" },
];

const reversed = <T>(a: T[]): T[] => [...a].reverse();

/** Clamp `i` into `[0, len)`. */
const clamp = (i: number, len: number) => Math.max(0, Math.min(len - 1, i));

/**
 * The presiding deity of `code` (e.g. "D60") for a planet at D1 longitude
 * `d1Longitude`, or `null` if that varga has no deity scheme.
 */
export function deityFor(code: string, d1Longitude: number): Deity | null {
  const lon = ((d1Longitude % 360) + 360) % 360;
  const signIndex = Math.floor(lon / 30);
  const sign = ZODIAC[signIndex];
  const degInSign = lon - signIndex * 30;
  const totalMin = degInSign * 60;
  const odd = signIndex % 2 === 0; // Aries, Gemini, … are the odd signs

  // Even-width varga: 1-based division and the deity for it.
  const divOf = (count: number) => Math.min(Math.floor(totalMin / (1800 / count)) + 1, count);
  const cyclicStart = (start: number, count: number) =>
    (start + Math.min(Math.floor(totalMin / (1800 / count)), count - 1)) % 12;

  switch (code) {
    case "D2": {
      const divIndex = totalMin < 900 ? 0 : 1;
      const sunHora = odd ? divIndex === 0 : divIndex === 1;
      const d = sunHora ? D2.sun : D2.moon;
      return { ...d, meta: sunHora ? "Sun Hora" : "Moon Hora" };
    }
    case "D3": {
      const drek = degInSign < 10 ? 0 : degInSign < 20 ? 1 : 2;
      const d = DREKKANA[sign][drek];
      const navamsa = ["Godly", "Human", "Demonic"][Math.floor(totalMin / 200) % 3];
      return {
        name: d.type,
        description: `${d.sign} · ${d.category} · ${d.gender}`,
        division: drek + 1,
        meta: `Navamsa: ${navamsa}`,
      };
    }
    case "D4": {
      const div = divOf(4);
      return { ...D4[(div - 1) % 4], division: div };
    }
    case "D7": {
      const div = divOf(7);
      return { ...D7[(div - 1) % 7], division: div };
    }
    case "D10": {
      const div = divOf(10);
      const list = odd ? D10_ODD : reversed(D10_ODD);
      return { ...list[div - 1], division: div };
    }
    case "D12": {
      const div = divOf(12);
      return { ...D12[(div - 1) % 4], division: div };
    }
    case "D16": {
      const div = divOf(16);
      const list = odd ? D16_ODD : reversed(D16_ODD);
      return { ...list[(div - 1) % 4], division: div };
    }
    case "D20": {
      const div = divOf(20);
      const list = odd ? D20_ODD : D20_EVEN;
      return { ...list[div - 1], division: div };
    }
    case "D24": {
      const div = divOf(24);
      const list = odd ? D24_ODD : reversed(D24_ODD);
      return { ...list[(div - 1) % 12], division: div };
    }
    case "D27": {
      const div = divOf(27);
      const d = D27[div - 1];
      return { name: d.name, description: d.description, division: div, meta: `Nakshatra: ${d.nak}` };
    }
    case "D30": {
      const bands = odd ? D30_ODD_BANDS : D30_EVEN_BANDS;
      const band = bands.find((b) => degInSign < b.end) ?? bands[bands.length - 1];
      const d = D30_BY_PLANET[band.planet];
      return { name: d.name, description: d.description, meta: `${d.element} · ${band.planet}` };
    }
    case "D40": {
      const div = divOf(40);
      return { ...D40[(div - 1) % 12], division: div };
    }
    case "D45": {
      // Deity by the quality (movable/fixed/dual) of the resulting D45 sign.
      // Count starts from Aries/Leo/Sagittarius for movable/fixed/dual rasis.
      const startIndex = [0, 3, 6, 9].includes(signIndex) ? 0 : [1, 4, 7, 10].includes(signIndex) ? 4 : 8;
      const resultSign = cyclicStart(startIndex, 45);
      return { ...D45[resultSign % 3], division: divOf(45) };
    }
    case "D60": {
      const list = odd ? D60_ODD : reversed(D60_ODD);
      const idx = clamp(Math.floor(totalMin / 30), list.length);
      return { ...list[idx], division: idx + 1 };
    }
    default:
      return null;
  }
}

/**
 * Map of D60 deity name → description. A few names recur in the 60-division
 * list with distinct meanings; those are joined with " · " so nothing is lost.
 */
export function d60DeityDescriptions(): Record<string, string> {
  const parts: Record<string, string[]> = {};
  for (const { name, description } of D60_ODD) {
    const list = (parts[name] ??= []);
    if (!list.includes(description)) list.push(description);
  }
  return Object.fromEntries(Object.entries(parts).map(([name, ds]) => [name, ds.join(" · ")]));
}
