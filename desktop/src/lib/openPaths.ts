import { createSignal } from "solid-js";

/** Which dasha rows are expanded, keyed by their path from the root (position and
 * lord at each level, e.g. `2:Venus/0:Sun`). Held by the card rather than each
 * row, so recomputing the periods (rectifying the birth time, changing an option)
 * keeps the same rows open instead of collapsing the tree. */
export type OpenPaths = {
  isOpen: (key: string) => boolean;
  toggle: (key: string) => void;
  /** The sub-periods a row last showed, so a rebuilt row starts filled instead of
   * flashing empty until its new ones arrive. */
  lastChildren: Map<string, unknown>;
};

export function createOpenPaths(): OpenPaths {
  const [set, setSet] = createSignal<ReadonlySet<string>>(new Set());
  return {
    isOpen: (key) => set().has(key),
    toggle: (key) => {
      const next = new Set(set());
      if (next.has(key)) next.delete(key);
      else next.add(key);
      setSet(next);
    },
    lastChildren: new Map(),
  };
}

/** A stable key for a dasha period across re-fetches: the same lord over the same
 * span is the same row, so an identical re-fetch reuses it instead of rebuilding it,
 * while a changed span (rectifying) or a different dasha gives a new row. */
export const periodKey = (p: { lord: string; startJd: number; endJd: number }) => `${p.lord}:${p.startJd}:${p.endJd}`;

export const childPath = (parent: string, index: number, lord: string) =>
  `${parent ? parent + "/" : ""}${index}:${lord}`;
