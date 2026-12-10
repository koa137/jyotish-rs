/** The Shadbala card's chart view: which numbers each tab draws. */
export type BalaRow = Record<string, number | string | boolean>;
export type BalaData = { planets: BalaRow[]; houses: BalaRow[]; vimsopaka: BalaRow[]; vaiseshikamsa: BalaRow[] };
export type BalaView = keyof BalaData;

export interface BalaChartData {
  labels: string[];
  /** One series per component (stacked) or scheme (side by side). */
  series: { label: string; values: number[] }[];
  stacked: boolean;
  /** Per-label threshold drawn as a tick (Shadbala's required rupas), or null. */
  required: number[] | null;
  unit: string;
}

const PLANET_PARTS: [string, string][] = [
  ["sthana", "Sthana"],
  ["dig", "Dig"],
  ["kala", "Kala"],
  ["cheshta", "Cheshta"],
  ["naisargika", "Naisargika"],
  ["drik", "Drik"],
];
const HOUSE_PARTS: [string, string][] = [
  ["adhipati", "Bhavadhipati"],
  ["dig", "Dig"],
  ["drishti", "Drishti"],
];
const SCHEMES: [string, string][] = [
  ["shadvarga", "Shadvarga"],
  ["saptavarga", "Saptavarga"],
  ["dasavarga", "Dasavarga"],
  ["shodasavarga", "Shodasavarga"],
];

const num = (v: unknown) => (typeof v === "number" && Number.isFinite(v) ? v : 0);
// Virupas → rupas, kept to 4 decimals so float noise doesn't reach the tooltip.
const rupas = (v: unknown) => Math.round((num(v) / 60) * 1e4) / 1e4;

export function balaChartData(view: BalaView, d: BalaData): BalaChartData {
  if (view === "planets") {
    // Only the seven grahas have Shadbala (they alone carry required rupas).
    const rows = d.planets.filter((r) => typeof r.required === "number");
    return {
      labels: rows.map((r) => String(r.graha)),
      series: PLANET_PARTS.map(([k, label]) => ({ label, values: rows.map((r) => rupas(r[k])) })),
      stacked: true,
      required: rows.map((r) => num(r.required)),
      unit: "rupas",
    };
  }
  if (view === "houses") {
    return {
      labels: d.houses.map((r) => String(r.house)),
      series: HOUSE_PARTS.map(([k, label]) => ({ label, values: d.houses.map((r) => rupas(r[k])) })),
      stacked: true,
      required: null,
      unit: "rupas",
    };
  }
  const rows = d[view];
  return {
    labels: rows.map((r) => String(r.graha)),
    series: SCHEMES.map(([k, label]) => ({ label, values: rows.map((r) => num(r[k])) })),
    stacked: false,
    required: null,
    unit: view === "vimsopaka" ? "of 20" : "vargas",
  };
}
