import type { RasiOverrides } from "./types";

/** The hand-set strengths as a card stores them: never the Chara seed, which
 * the card keeps in its own `charaSeed` setting. */
export function storedRasiOverrides(o: RasiOverrides): RasiOverrides {
  const { charaSeed: _seed, ...rest } = o;
  return rest;
}

/** The overrides sent with a rasi dasha request: the stored strengths, plus
 * the card's Chara seed for Chara dasa. A seed left in the stored strengths
 * (saved by older builds) is ignored, so choosing Lagna again takes effect. */
export function rasiOverridesFor(
  stored: RasiOverrides | undefined,
  system: string,
  seed: string | undefined,
): RasiOverrides | undefined {
  const o = stored && storedRasiOverrides(stored);
  const s = system === "Chara" ? seed : undefined;
  return s ? { ...o, charaSeed: s } : o;
}
