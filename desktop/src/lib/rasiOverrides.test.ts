import { describe, expect, it } from "vitest";
import { rasiOverridesFor, storedRasiOverrides } from "./rasiOverrides";

describe("rasi dasha overrides", () => {
  it("the seed comes only from the card's own setting, never a stale stored copy", () => {
    // A card saved while the seed leaked into the stored strengths.
    const stored = { stronger: [0, null, null, null, null, null], charaSeed: "Sun" };
    expect(rasiOverridesFor(stored, "Chara", undefined)).toEqual({ stronger: [0, null, null, null, null, null] });
    expect(rasiOverridesFor(stored, "Chara", "Moon")?.charaSeed).toBe("Moon");
  });
  it("other systems never get a seed", () => {
    expect(rasiOverridesFor({ start: 3 }, "Narayana", "Sun")).toEqual({ start: 3 });
  });
  it("nothing stored and no seed is undefined", () => {
    expect(rasiOverridesFor(undefined, "Chara", undefined)).toBeUndefined();
  });
  it("what the options panel saves leaves the seed out", () => {
    expect(storedRasiOverrides({ start: 2, charaSeed: "Sun" })).toEqual({ start: 2 });
  });
});
