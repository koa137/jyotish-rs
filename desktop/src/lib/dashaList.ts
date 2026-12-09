import type { RasiMahaSpan } from "./types";

/** One row of the dasha list: a period as its chain of lords (mahadasha first). */
export type DashaRow = { lords: string[]; startJd: number; endJd: number };

/** The colour a lord takes in the list: its planet, or for a sign its element. */
export type Tone =
  | "sun"
  | "moon"
  | "mars"
  | "mercury"
  | "jupiter"
  | "venus"
  | "saturn"
  | "rahu"
  | "ketu"
  | "fire"
  | "earth"
  | "air"
  | "water"
  | "other";

const PLANETS: [names: string[], abbr: string, tone: Tone][] = [
  [["sun", "surya"], "Su", "sun"],
  [["moon", "chandra"], "Mo", "moon"],
  [["mars", "mangala", "kuja"], "Ma", "mars"],
  [["mercury", "budha"], "Me", "mercury"],
  [["jupiter", "guru"], "Ju", "jupiter"],
  [["venus", "shukra"], "Ve", "venus"],
  [["saturn", "shani"], "Sa", "saturn"],
  [["rahu"], "Ra", "rahu"],
  [["ketu"], "Ke", "ketu"],
];
const ELEMENTS: Tone[] = ["fire", "earth", "air", "water"];
const SIGNS: [names: string[], abbr: string][] = [
  [["aries", "mesha"], "Ar"],
  [["taurus", "vrishabha"], "Ta"],
  [["gemini", "mithuna"], "Ge"],
  [["cancer", "karka", "karkata", "kataka"], "Cn"],
  [["leo", "simha"], "Le"],
  [["virgo", "kanya"], "Vi"],
  [["libra", "tula"], "Li"],
  [["scorpio", "vrishchika"], "Sc"],
  [["sagittarius", "dhanu", "dhanus"], "Sg"],
  [["capricorn", "makara"], "Cp"],
  [["aquarius", "kumbha"], "Aq"],
  [["pisces", "meena", "mina"], "Pi"],
];

/** A lord's two-letter abbreviation (JHora's) and colour. */
export function lordToken(name: string): { abbr: string; tone: Tone } {
  const n = name.trim().toLowerCase();
  const p = PLANETS.find(([names]) => names.includes(n));
  if (p) return { abbr: p[1], tone: p[2] };
  const s = SIGNS.findIndex(([names]) => names.includes(n));
  if (s >= 0) return { abbr: SIGNS[s][1], tone: ELEMENTS[s % 4] };
  return { abbr: name.slice(0, 2), tone: "other" };
}

/** Rasi dashas (two levels, both already loaded) as list rows at `depth`;
 * a mahadasha without antars stands alone at depth 2. */
export function flattenRasi(mahas: RasiMahaSpan[], depth: number): DashaRow[] {
  return mahas.flatMap((m) =>
    depth < 2 || m.antars.length === 0
      ? [{ lords: [m.lord], startJd: m.startJd, endJd: m.endJd }]
      : m.antars.map((a) => ({ lords: [m.lord, a.lord], startJd: a.startJd, endJd: a.endJd })),
  );
}

/** `count` rows from an already-loaded list, as `dasha_window` pages the
 * backend's: forward from the row containing `anchorJd`, or backward the
 * rows before it (ending with the last row if the anchor is past the end). */
export function pageOf(rows: DashaRow[], anchorJd: number, count: number, backward: boolean): DashaRow[] {
  let i = rows.findIndex((r) => anchorJd < r.endJd);
  if (i < 0) {
    if (!backward) return [];
    i = rows.length;
  }
  return backward ? rows.slice(Math.max(0, i - count), i) : rows.slice(i, i + count);
}
