import { createContext, useContext } from "solid-js";
import type { JSX } from "@solidjs/web";
import type {
  ChartResponse,
  BirthPayload,
  Style,
  DashaScheme,
  VargaChart,
  ArudhaMode,
  TransitResponse,
} from "../lib/types";

/** Shared transit (gochara) state — one source of truth so the Transit table
 * (the editor) and Transit chart (the wheel) stay in lockstep. */
export type TransitCtx = {
  place: () => string;
  setPlace: (v: string) => void;
  lat: () => number;
  lon: () => number;
  zone: () => string;
  /** Set the location's coordinates + zone together (from a city pick). */
  setLocation: (lat: number, lon: number, zone: string) => void;
  date: () => string;
  setDate: (v: string) => void;
  time: () => string;
  setTime: (v: string) => void;
  /** Reset the date/time to the current instant in the selected zone. */
  now: () => void;
  data: () => TransitResponse | undefined;
};

/** Birth-time rectification: an offset (seconds) applied to the recorded
 * birth time when casting, kept apart from the birth data until applied. */
export type RectifyCtx = {
  offset: () => number;
  setOffset: (s: number) => void;
  /** The shifted wall-clock moment being cast, e.g. "2002-02-11 19:34:12". */
  castMoment: () => string;
  /** Write the shifted time into the birth fields and zero the offset. */
  apply: () => void;
};

/** The rectified-node slider (Node card): the node model and its blend. */
export type NodeCtl = {
  /** "Mean", "True" or "Custom". */
  node: () => string;
  /** Per-mille from the mean node (0) to the true node (1000). */
  blend: () => number;
  /** Move the slider; switches the node to Custom and re-casts. */
  setBlend: (permille: number) => void;
};

/** View → Dasha Style, app-wide: the expandable tree or the flat list, and
 * the list's depth (1 = mahadashas). */
export type DashaView = {
  style: () => "tree" | "list";
  depth: () => number;
  setDepth: (depth: number) => void;
};

export type ChartCtx = {
  chart: () => ChartResponse | null;
  castBirth: () => BirthPayload | null;
  /** The natal birth moment (Julian day, UT), for ages; the natal chart's even in annual tabs. */
  natalJd: () => number | null;
  /** The natal chart's place label, for defaulting location-aware cards. */
  place: () => string;
  style: () => Style;
  arudhaMode: () => ArudhaMode;
  /** Show Uranus, Neptune and Pluto alongside the grahas (View menu). */
  outerPlanets: () => boolean;
  /** Special lagnas / upagrahas drawn on every chart, by name (Calculation menu). */
  specialPoints: () => string[];
  /** Chart labels (View menu): nakshatras instead of signs; chara karakas. */
  chartNakshatras: () => boolean;
  chartKarakas: () => boolean;
  /** Charts draw planet (and wheel sign) glyphs instead of names (View menu). */
  planetSymbols: () => boolean;
  vargaMethods: () => Record<string, number>;
  /** JHora calculation preferences (Calculation menu), key → value; unset keys take their default. */
  calcPrefs: () => Record<string, number>;
  nakshatras: () => string[];
  dashaList: () => DashaScheme[];
  vargaByCode: (chart: ChartResponse, code: string) => VargaChart | undefined;
  vargaMethodCustom: (code: string) => boolean;
  vargaMethodLabel: (code: string) => string;
  vargaMethodAbbr: (code: string) => string;
  setError: (e: string) => void;
  editBirth: () => void;
  birthSummary: () => string;
  transit: TransitCtx;
  /** Annual charts (Tithi Pravesha): consolidate every dasha cycle into this
   * many days. Absent / null for the natal chart. */
  annualDays?: () => number | null;
  /** Tajaka annual charts: the natal chart and completed years, so a dasha can
   * be seeded Mudda-style (natal seed progressed one nakshatra per year). */
  mudda?: () => { natal: BirthPayload; years: number } | null;
  rectify?: RectifyCtx;
  nodeCtl?: NodeCtl;
  dashaView?: DashaView;
};

const Ctx = createContext<ChartCtx>();
export const ChartProvider = (p: { value: ChartCtx; children: JSX.Element }) => <Ctx value={p.value}>{p.children}</Ctx>;
/** The chart context; throws outside a ChartProvider. */
export function useChart(): ChartCtx {
  return useContext(Ctx);
}
