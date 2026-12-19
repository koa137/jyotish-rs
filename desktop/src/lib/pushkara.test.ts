import { describe, expect, it } from "vitest";
import { bodyAbbr, fmtArc, pushkaraSummary, type PushkaraSign } from "./pushkara";

describe("fmtArc", () => {
  it("prints degrees and minutes, rounding thirds of a degree cleanly", () => {
    expect(fmtArc(20)).toBe("20°00′");
    expect(fmtArc(70 / 3)).toBe("23°20′");
    expect(fmtArc(80 / 3)).toBe("26°40′");
    expect(fmtArc(30)).toBe("30°00′");
  });
});

describe("bodyAbbr", () => {
  it("shortens grahas and the lagna", () => {
    expect(bodyAbbr("Lagna")).toBe("As");
    expect(bodyAbbr("Mercury")).toBe("Me");
    expect(bodyAbbr("Ketu")).toBe("Ke");
  });
});

describe("pushkaraSummary", () => {
  const sign = (over: Partial<PushkaraSign>): PushkaraSign => ({
    sign: "Taurus",
    bhagaDegree: 14,
    bhagaOccupants: [],
    amsas: [
      { start: 20 / 3, end: 10, navamsaSign: "Pisces", vargottama: false, occupants: [] },
      { start: 40 / 3, end: 50 / 3, navamsaSign: "Taurus", vargottama: true, occupants: [] },
    ],
    ...over,
  });
  it("names each body by the strongest kind of spot it holds", () => {
    const s = sign({
      bhagaOccupants: [{ body: "Jupiter", degree: 13.6 }],
    });
    s.amsas[0].occupants = [{ body: "Moon", degree: 8 }];
    s.amsas[1].occupants = [{ body: "Jupiter", degree: 13.6 }];
    expect(pushkaraSummary([s])).toEqual([
      { body: "Moon", kinds: ["Pushkara navamsa"] },
      { body: "Jupiter", kinds: ["Pushkara bhaga", "Pushkara vargottama"] },
    ]);
  });
  it("is empty when nothing occupies a spot", () => {
    expect(pushkaraSummary([sign({})])).toEqual([]);
  });
});
