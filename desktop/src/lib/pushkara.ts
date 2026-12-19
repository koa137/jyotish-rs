/** A body in a Pushkara spot, with its degree within the sign. */
export type PushkaraOccupant = { body: string; degree: number };
export type PushkaraAmsa = {
  start: number;
  end: number;
  navamsaSign: string;
  /** The navamsa is the sign itself. */
  vargottama: boolean;
  occupants: PushkaraOccupant[];
};
/** One sign's row from the backend's `pushkara_table`. */
export type PushkaraSign = {
  sign: string;
  /** 1-based: degree n spans n−1…n. */
  bhagaDegree: number;
  bhagaOccupants: PushkaraOccupant[];
  amsas: PushkaraAmsa[];
};

/** Degrees and minutes, e.g. 23°20′, rounded to the minute so the thirds of a
 * degree that bound navamsas print exactly. */
export const fmtArc = (deg: number): string => {
  const total = Math.round(deg * 60);
  return `${Math.floor(total / 60)}°${String(total % 60).padStart(2, "0")}′`;
};

const ABBR: Record<string, string> = { Lagna: "As" };
/** Two-letter body name: As for the lagna, else the graha's first two letters. */
export const bodyAbbr = (body: string): string => ABBR[body] ?? body.slice(0, 2);

export type PushkaraKind = "Pushkara bhaga" | "Pushkara navamsa" | "Pushkara vargottama";

/** Each occupied body with the kinds of Pushkara spot it holds, in the order
 * the bodies first appear. */
export function pushkaraSummary(signs: PushkaraSign[]): { body: string; kinds: PushkaraKind[] }[] {
  const out = new Map<string, PushkaraKind[]>();
  const add = (body: string, kind: PushkaraKind) => out.set(body, [...(out.get(body) ?? []), kind]);
  for (const s of signs) {
    for (const a of s.amsas)
      for (const o of a.occupants) add(o.body, a.vargottama ? "Pushkara vargottama" : "Pushkara navamsa");
    for (const o of s.bhagaOccupants) add(o.body, "Pushkara bhaga");
  }
  const rank = (k: PushkaraKind) => (k === "Pushkara bhaga" ? 0 : 1);
  return [...out].map(([body, kinds]) => ({ body, kinds: kinds.sort((a, b) => rank(a) - rank(b)) }));
}
