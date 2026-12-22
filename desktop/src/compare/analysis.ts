import type { AnalysisBodyCells, AnalysisCell, AnalysisResponse, ChartRef, Deity, SortMode } from "../lib/types";

/** Sort a copy of the cells for display; never mutates the input. */
export function sortCells<T extends AnalysisCell>(cells: T[], mode: SortMode): T[] {
  const copy = [...cells];
  if (mode === "raw") return copy.sort((a, b) => b.catPct - a.catPct);
  if (mode === "under") return copy.sort((a, b) => a.score - b.score);
  return copy.sort((a, b) => b.score - a.score); // "over"
}

/** The enrichment badge text for a cell. */
export function ratioLabel(cell: AnalysisCell): string {
  if (cell.onlyInGroup || cell.ratio === null) return "only in group";
  return `${cell.ratio.toFixed(1)}×`;
}

/** A fraction in [0,1] as a rounded whole-percent string. */
export function pct(fraction: number): string {
  return `${Math.round(fraction * 100)}%`;
}

/** Build one enrichment cell from raw counts — the TS twin of the Rust `cell()`,
 * for metrics aggregated client-side (e.g. deities). */
export function computeCell(
  bucket: string,
  catCount: number,
  catN: number,
  baseCount: number,
  baseN: number,
  minSupport: number,
): AnalysisCell {
  const catPct = catN > 0 ? catCount / catN : 0;
  const basePct = baseN > 0 ? baseCount / baseN : 0;
  // Add-one (Laplace) smoothing on both proportions for a stable sort key.
  const score = (catCount + 1) / (catN + 2) / ((baseCount + 1) / (baseN + 2));
  return {
    bucket,
    catCount,
    catPct,
    baseCount,
    basePct,
    ratio: basePct > 0 ? catPct / basePct : null,
    score,
    lowConfidence: catCount < minSupport,
    onlyInGroup: baseCount === 0 && catCount > 0,
  };
}

/** The 10 analyzed bodies, in the order their D1 longitude is sent (grahas 0–8,
 * then the Lagna at index 9). */
export const BODY_NAMES = ["Sun", "Moon", "Mars", "Mercury", "Jupiter", "Venus", "Saturn", "Rahu", "Ketu", "Lagna"];

/** Key for the members map: one body's charts under one deity. The body names
 * are a fixed list with no punctuation, so `|` cannot be ambiguous. */
export const memberKey = (body: string, deity: string) => `${body}|${deity}`;

/** Per-body presiding-deity distribution, from the sent D1 longitudes and
 * `deityOf` (the engine's deity for one longitude in the chosen varga); also
 * collects each deity's description for tooltips, and which category charts
 * sit under each deity so a bucket can name them. */
export function deityBodyCells(
  res: AnalysisResponse,
  deityOf: (lon: number) => Deity | null,
): {
  bodies: AnalysisBodyCells[];
  desc: Record<string, string>;
  members: Record<string, ChartRef[]>;
} {
  const desc: Record<string, string> = {};
  const members: Record<string, ChartRef[]> = {};
  const bodies = BODY_NAMES.map((body, i) => {
    const cat = new Map<string, number>();
    const base = new Map<string, number>();
    // `charts` is index-aligned with `rows` for the category, and absent for
    // the baseline — only the category's members are listed.
    const tally = (rows: number[][], into: Map<string, number>, charts?: ChartRef[]) => {
      rows.forEach((lons, row) => {
        const d = deityOf(lons[i]);
        if (!d) return;
        into.set(d.name, (into.get(d.name) ?? 0) + 1);
        if (!(d.name in desc)) desc[d.name] = d.description;
        const chart = charts?.[row];
        if (chart) (members[memberKey(body, d.name)] ??= []).push(chart);
      });
    };
    tally(res.catLongitudes, cat, res.catCharts);
    tally(res.baseLongitudes, base);
    const names = new Set([...cat.keys(), ...base.keys()]);
    const cells = [...names].map((name) =>
      computeCell(name, cat.get(name) ?? 0, res.nCategory, base.get(name) ?? 0, res.nBaseline, res.minSupport),
    );
    return { body, cells };
  });
  return { bodies, desc, members };
}
