import type { AnalysisCell, SortMode } from "../lib/types";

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
  const score = ((catCount + 1) / (catN + 2)) / ((baseCount + 1) / (baseN + 2));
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
