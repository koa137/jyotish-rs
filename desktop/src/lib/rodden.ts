/** The Rodden rating: Astro-Databank's convention for how well a chart's birth
 * time is sourced. Optional on a saved chart — absent means unrated, which is
 * the norm for charts the user enters by hand. */
export type RoddenRating = "AA" | "A" | "B" | "C" | "DD" | "X" | "XX";

/** The codes in descending order of reliability, with what each one asserts
 * about the source. Order is display order in the picker. */
export const RODDEN_RATINGS: readonly { code: RoddenRating; label: string }[] = [
  { code: "AA", label: "Birth certificate or official record" },
  { code: "A", label: "From the person, family, or a friend" },
  { code: "B", label: "Biography or autobiography" },
  { code: "C", label: "Caution — original source unknown" },
  { code: "DD", label: "Dirty data — sources conflict" },
  { code: "X", label: "No birth time" },
  { code: "XX", label: "No birth date" },
];

const CODES = new Set(RODDEN_RATINGS.map((r) => r.code));

/** Narrow an arbitrary stored string to a known rating; anything unrecognized
 * (or absent) reads as unrated rather than throwing, so a hand-edited or
 * imported `charts.json` can never break the picker. */
export function parseRoddenRating(v: string | null | undefined): RoddenRating | null {
  return v && CODES.has(v as RoddenRating) ? (v as RoddenRating) : null;
}

/** What a code means, for tooltips. Empty for an unknown code. */
export function roddenLabel(code: string | null | undefined): string {
  return RODDEN_RATINGS.find((r) => r.code === code)?.label ?? "";
}
