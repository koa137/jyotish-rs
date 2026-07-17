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
