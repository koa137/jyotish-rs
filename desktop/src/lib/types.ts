export type PlanetDto = { position: number; isRetrograde: boolean };

export type VargaGrahaRow = {
  graha: string;
  rashi: string;
  degreeInSign: number;
  retrograde: boolean;
  nakshatra: string;
  pada: number;
  /** Jaimini chara karaka (AK/AmK/…); null if the body takes none. */
  karaka?: string | null;
};

export type VargaLagna = {
  rashi: string;
  degreeInSign: number;
  nakshatra: string;
  pada: number;
};

/** An upagraha or special lagna within a divisional chart. */
export type SpecialPoint = {
  name: string;
  rashi: string;
  degreeInSign: number;
  nakshatra: string;
  pada: number;
};

/** A bhava arudha (A1 = Arudha Lagna … A12 = Upapada), with both the sign-level
 * (Jaimini counting) and degree-precise (PVR reflection) results. */
export type Arudha = {
  name: string;
  signRashi: string;
  signLongitude: number;
  /** PVR Rao's varga method: varga houses, lords' D1 positions. */
  raoRashi: string;
  raoLongitude: number;
  rashi: string;
  degreeInSign: number;
  nakshatra: string;
  pada: number;
  longitude: number;
};

export type ArudhaMode = "sign" | "degree" | "rao";

/** Badhaka sthana + badhakesh, from the chart lagna's modality
 * (movable → 11th, fixed → 9th, dual → 7th; whole-sign). */
export type Badhaka = {
  house: number;
  rashi: string;
  badhakesh: string;
};

/** Uranus, Neptune or Pluto within a divisional chart. */
export type OuterRow = {
  name: string;
  position: number;
  isRetrograde: boolean;
  rashi: string;
  degreeInSign: number;
  nakshatra: string;
  pada: number;
};

export type VargaChart = {
  code: string;
  name: string;
  /** Uranus, Neptune and Pluto (shown when the View menu asks). */
  outer: OuterRow[];
  divisions: number;
  planets: Record<string, PlanetDto>;
  ascendant: number;
  grahas: VargaGrahaRow[];
  lagna: VargaLagna;
  specialPoints: SpecialPoint[];
  arudhas: Arudha[];
  /** Badhaka sthana + badhakesh from this chart's lagna. */
  badhaka: Badhaka;
  /** Graha drishti %: 9 rows (aspecting Su..Ke) × 21 cols (Su..Ke, 1st..12th). */
  aspects: number[][];
  /** Friendship colour code per cell (same shape): 0 worst-enemy · 1 enemy ·
   * 2 neutral · 3 friend · 4 best-friend · 5 own sign (house columns only). */
  aspectRel: number[][];
  /** Each graha's dignity in this varga (Su..Ke), for the aspect-table labels. */
  dignities: Dignity[];
  /** Ashtakavarga: 8 BAV rows (Sun..Saturn, Lagna) × 12 signs, Aries-first. */
  bav: number[][];
  /** Sarvashtakavarga per sign — the 7 planet rows summed (grand total 337). */
  sav: number[];
};

/** A graha's sign-dignity (state) plus combustion, shown beside its name. */
export type Dignity = {
  /** exalted · moolatrikona · own · best_friend · friend · neutral · enemy ·
   * worst_enemy · debilitated. */
  state: string;
  combust: boolean;
};

export type DashaSpan = {
  lord: string;
  spanStart: number;
  spanEnd: number;
  startJd: number;
  endJd: number;
};

/** The birth payload sent to the backend (also reused for dasha drill-down). */
export type BirthPayload = {
  year: number;
  month: number;
  day: number;
  hour: number;
  minute: number;
  second: number;
  timezone: string;
  latitude: number;
  longitude: number;
  ayanamsa: string;
  node: string;
  varga_methods: Record<string, number>;
  /** Chara-karaka scheme: 7 or 8 (default 8). */
  karaka_scheme?: number;
  /** Calculation preferences, keyed by JHora's preference names (backend
   * `CALC_PREFS`); an absent key takes its default. */
  calc?: Record<string, number>;
  /** The calendar the date is written in; absent means Gregorian. */
  calendar?: "Gregorian" | "Julian";
  /** The native's sex, when recorded. */
  sex?: "Male" | "Female";
};

export type Panchanga = {
  tithi: string;
  vara: string;
  varaLord: string;
  nakshatra: string;
  pada: number;
  yoga: string;
  karana: string;
  sunrise: string | null;
  sunset: string | null;
};

/** IANA applied DST to a date from before this zone standardized it — the
 * offset is a guess (pre-1966 US observance was city/state-local). */
export type DstWarning = {
  /** What IANA applied, DST included, e.g. "-05:00". */
  ianaOffset: string;
  /** The standard-time alternative for the same moment, e.g. "-06:00". */
  standardOffset: string;
};

export type ChartResponse = {
  ayanamsa: number;
  ayanamsaName: string;
  /** The nakshatras' zodiac, when it differs from the signs' (tropical signs
   * with sidereal nakshatras); null otherwise. */
  nakshatraAyanamsaName: string | null;
  nakshatraAyanamsa: number | null;
  ephemeris: string;
  vargas: VargaChart[];
  dashas: DashaSpan[];
  jdUt: number;
  panchanga: Panchanga;
};

export type City = {
  label: string;
  name: string;
  region: string;
  country: string;
  latitude: number;
  longitude: number;
  timezone: string;
};

export type Style = "north" | "south" | "circle";

export type DashaScheme = { name: string; condition: string; seed: string; backward: boolean };

/** A rasi (sign-based) dasha period: a sign lord over a JD span. */
export type RasiSpan = { lord: string; startJd: number; endJd: number };
/** A rasi mahadasha with its precomputed antardashas. */
export type RasiMahaSpan = RasiSpan & { antars: RasiSpan[] };

/** Strengths set by hand for a rasi dasha (JHora's rasi dasa options); unset
 * fields keep the computed values. Signs are 0 = Aries. */
export type RasiOverrides = {
  aquariusLord?: string;
  scorpioLord?: string;
  start?: number;
  startException?: string;
  /** The stronger of each pair Ar/Li … Vi/Pi. */
  stronger?: (number | null)[];
  /** The exception of each pair's stronger sign: "none" | "saturn" | "ketu". */
  exceptions?: (string | null)[];
  /** Chara dasa's seed from the tripod of life: "Lagna" | "Sun" | "Moon". */
  charaSeed?: string;
};

/** JHora's Moola, Naisargika and Tara dasa options; unset fields keep JHora's
 * defaults. */
export type GrahaOptions = {
  moolaLagna?: boolean;
  moolaMoon?: boolean;
  moolaSun?: boolean;
  moolaZeroCorrection?: boolean;
  naisargikaNoLordAntar?: boolean;
  naisargikaNo310?: boolean;
  naisargikaNo261112?: boolean;
  /** "rath" (default) or "parasara". */
  taraDefinition?: string;
  taraNakshatraDirection?: boolean;
  /** "none" | "moon" (default) | "reversed". */
  taraSesham?: string;
};

/** The computed strengths behind a rasi dasha. */
export type RasiStrengths = {
  aquariusLord: string;
  scorpioLord: string;
  stronger: number[];
  exceptions: string[];
  startable: boolean;
  /** Whether the dasha can run on another divisional chart. */
  anyChart: boolean;
};

/** A body's place in the bhava (chalit) chakra: its sign there and house. */
export type BhavaBody = { body: string; sign: number; house: number };

/** When the (divisional) lagna changes sign around the birth moment. */
export type LagnaTransit = {
  varga: string;
  currentSign: string;
  prevSign: string;
  nextSign: string;
  minutesBefore: number;
  minutesAfter: number;
};

/** Nakshatra-dasha options (JHora-style): which body seeds the dasha, in which
 * divisional chart, from which seed nakshatra, and antizodiacal reckoning. */
export type DashaOpts = {
  startingPoint: string;
  varga: string;
  seed: string;
  backward: boolean;
  /** JHora's antardasa order, 0..5 (0: from the dasa lord, forward). */
  antarOrder?: number;
  /** Reckon everything antizodiacally (Vimshottari only). */
  antizodiacal?: boolean;
  annualDays: number | null;
  /** Seed from this chart instead (e.g. the natal chart, for Mudda dasha). */
  seedBirth?: BirthPayload | null;
  /** Advance the seed by this many nakshatras (Mudda: completed years). */
  seedShift?: number;
};

/** One labelled contribution to a conditional-dasha strength score. */
export type StrengthFactor = { label: string; weight: number };

/** Mirrors the backend `assess_conditional_dashas`: Parasara's condition and
 * Rao's controlling-planet strength for each conditional dasha in one chart. */
export type ConditionalAssessment = {
  checks: {
    dasha: string;
    controller: string;
    applies: boolean;
    reason: string;
    strength: number;
    factors: StrengthFactor[];
  }[];
  recommended: string;
  recommendedSeed: string;
  seeds: { seed: string; score: number; factors: StrengthFactor[] }[];
  threshold: number;
};

/** How house-based conditions are reckoned: whole sign, chalit (Calculation → Houses), or either. */
export type HouseRule = "rao" | "either" | "sign" | "chalit";

/** A custom sub-divisional (mixed) chart: the `sub` varga of the `base` varga. */
export type MixedSpec = { base: string; sub: string; chart: VargaChart };

/** One bucket's frequency + enrichment from the comparative analysis. */
export type AnalysisCell = {
  bucket: string;
  catCount: number;
  catPct: number;
  baseCount: number;
  basePct: number;
  /** catPct / basePct; null when the baseline never shows this bucket. */
  ratio: number | null;
  score: number;
  lowConfidence: boolean;
  onlyInGroup: boolean;
};

export type AnalysisBodyCells = { body: string; cells: AnalysisCell[] };

/** A conjunction row: two grahas plus the shared cell fields (flattened). */
export type AnalysisConjCell = AnalysisCell & { a: string; b: string };

export type AnalysisVarga = {
  code: string;
  name: string;
  sign: AnalysisBodyCells[];
  /** The same placements grouped by the sign's element: Fire, Earth, Air, Water. */
  element: AnalysisBodyCells[];
  /** Whole-sign houses (body's sign counted from the lagna sign). */
  house: AnalysisBodyCells[];
  /** Chalit bhavas by the configured method (Calculation → Houses). */
  houseChalit: AnalysisBodyCells[];
  nakshatra: AnalysisBodyCells[];
  /** How far each body moved from its D1 sign to this varga's, counted
   * inclusively from the D1 sign (so the 1st is the same sign — vargottama). */
  shift: AnalysisBodyCells[];
  /** Which sign each body is vargottama in, over just its vargottama charts —
   * the breakdown behind the shift metric's vargottama bucket. */
  vargottamaSigns: AnalysisBodyCells[];
  conjunctions: AnalysisConjCell[];
};

/** Which house system the House metric displays. */
export type HouseSystem = "whole" | "chalit";

export type AnalysisResponse = {
  category: string;
  nCategory: number;
  baselineLabel: string;
  nBaseline: number;
  minSupport: number;
  vargas: AnalysisVarga[];
  /** Retrograde-vs-direct per retro-capable graha — chart-level (not per varga);
   * each body's cells are Direct and Retrograde. */
  retrograde: AnalysisBodyCells[];
  /** Per-chart D1 sidereal longitudes of the 10 bodies (grahas 0–8, Lagna 9),
   * for computing presiding deities of any deity-carrying varga client-side. */
  catLongitudes: number[][];
  baseLongitudes: number[][];
  /** The category charts behind `catLongitudes`, index-aligned — used to name
   * the charts sitting in a bucket. */
  catCharts: ChartRef[];
};

/** Just enough of a saved chart to identify it in a drill-down list. */
export type ChartRef = { name: string; date: string; time: string; place: string };

export type SortMode = "over" | "under" | "raw";
export type AnalysisMetric =
  | "sign"
  | "element"
  | "house"
  | "nakshatra"
  | "shift"
  | "conjunctions"
  | "retrograde"
  | "deity";

/** One graha's transit (gochara), related to the natal chart. */
export type TransitRow = {
  graha: string;
  rashi: string;
  degreeInSign: number;
  retrograde: boolean;
  /** House (1–12) from the natal Moon — the classical gochara reference. */
  houseFromMoon: number;
  /** House (1–12) from the natal lagna. */
  houseFromLagna: number;
  /** Auspicious transit house for this graha (from the Moon)? */
  favorable: boolean;
  /** Benefic transit cancelled by vedha (obstruction)? */
  obstructed: boolean;
  /** Natal Sarvashtakavarga bindus of the transited sign. */
  sav: number;
  /** The graha's own natal BAV bindus in the transited sign; null for nodes. */
  bav: number | null;
};

/** Gochara (transits) at a moment, related to a natal chart. */
export type TransitResponse = {
  moment: string;
  /** Transiting Uranus, Neptune and Pluto (shown when the View menu asks). */
  outer: OuterRow[];
  jdUt: number;
  natalMoonRashi: string;
  natalLagnaRashi: string;
  /** The ascendant rising at the transit place and moment. */
  transitLagnaRashi: string;
  transitLagnaDegree: number;
  /** Transit planet longitudes (name → position/retrograde) for the wheel. */
  planets: Record<string, PlanetDto>;
  /** Reference longitudes for the wheel's ascendant options. */
  natalMoonLongitude: number;
  natalLagnaLongitude: number;
  transitLagnaLongitude: number;
  ayanamsa: number;
  rows: TransitRow[];
};

/** The Tithi Pravesha annual chart returned by the backend. */
/** What every annual chart (Tithi Pravesha, Tajaka) carries. */
export type AnnualChart = {
  year: number;
  moment: string;
  parts: { year: number; month: number; day: number; hour: number; minute: number; second: number };
  /** Days until the next annual chart — the span the dashas consolidate into. */
  yearLengthDays: number;
  chart: ChartResponse;
};

export type TithiPravesha = AnnualChart & { natalTithi: string };

/** A progressed chart (the Progressions tab). */
export type Progression = {
  /** JHora-style title, e.g. "Progressed (30 deg)". */
  label: string;
  /** Solar: the progressed moment; nakshatra: the natal moment (birth zone). */
  moment: string;
  parts: { year: number; month: number; day: number; hour: number; minute: number; second: number };
  ageYears: number;
  /** Solar: degrees the Sun moved; nakshatra: the rotation applied. */
  arc: number;
  chart: ChartResponse;
};

/** JHora's Tajaka calculation options. */
export type TajakaOpts = {
  motion: "exact" | "mean";
  solarYear: "tropical" | "sidereal";
  muntha: "varga" | "rasi";
};

export type Tajaka = AnnualChart & {
  /** 0 for the annual chart, 1–11 for a monthly chart. */
  month: number;
  yearsCompleted: number;
  /** The D1 Muntha sign. */
  muntha: string;
  officeBearers: {
    munthaLord: string;
    janmaLagnaLord: string;
    varshaLagnaLord: string;
    triRasiLord: string;
    dinaRatriLord: string;
    day: boolean;
  };
  /** The year lord (Varsheshvara), chosen from the office-bearers. */
  yearLord: string;
  /** Sun..Saturn strengths in the annual chart. */
  strengths: {
    graha: string;
    house: number;
    panchaVargeeya: number;
    panchaVargeeyaClass: number;
    harsha: number;
    aspectsLagna: boolean;
  }[];
};

/** A varga presiding deity (BPHS), from `deities_for`. */
export type Deity = {
  name: string;
  description: string;
  /** 1-based division the body falls in (where meaningful). */
  division?: number;
  /** A short qualifier: direction, element, nakshatra, hora … */
  meta?: string;
};

/** The deity-carrying vargas and each D60 deity's meaning, from `deity_options`. */
export type DeityOptions = {
  vargas: { code: string; name: string }[];
  d60Descriptions: Record<string, string>;
};
