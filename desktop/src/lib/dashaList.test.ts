import { describe, expect, it } from "vitest";
import { flattenRasi, lordToken, pageOf } from "./dashaList";

describe("lordToken", () => {
  it("abbreviates planets and signs, English or Sanskrit, with a colour tone", () => {
    expect(lordToken("Mercury")).toEqual({ abbr: "Me", tone: "mercury" });
    expect(lordToken("Shani")).toEqual({ abbr: "Sa", tone: "saturn" });
    expect(lordToken("Rahu")).toEqual({ abbr: "Ra", tone: "rahu" });
    expect(lordToken("Sagittarius")).toEqual({ abbr: "Sg", tone: "fire" });
    expect(lordToken("Vrishchika")).toEqual({ abbr: "Sc", tone: "water" });
    expect(lordToken("Cancer")).toEqual({ abbr: "Cn", tone: "water" });
    expect(lordToken("Something")).toEqual({ abbr: "So", tone: "other" });
  });
});

describe("rasi rows", () => {
  const mahas = [
    {
      lord: "Aries",
      startJd: 0,
      endJd: 10,
      antars: [
        { lord: "Aries", startJd: 0, endJd: 5 },
        { lord: "Taurus", startJd: 5, endJd: 10 },
      ],
    },
    { lord: "Taurus", startJd: 10, endJd: 20, antars: [{ lord: "Gemini", startJd: 10, endJd: 20 }] },
  ];
  it("flattens to the chosen depth (1 or 2)", () => {
    expect(flattenRasi(mahas, 1).map((r) => r.lords)).toEqual([["Aries"], ["Taurus"]]);
    expect(flattenRasi(mahas, 2).map((r) => r.lords)).toEqual([
      ["Aries", "Aries"],
      ["Aries", "Taurus"],
      ["Taurus", "Gemini"],
    ]);
    // A maha without antars still shows at depth 2, alone.
    expect(flattenRasi([{ lord: "Leo", startJd: 0, endJd: 9, antars: [] }], 2).map((r) => r.lords)).toEqual([["Leo"]]);
  });
  it("pages a list from the row containing an anchor, both ways", () => {
    const rows = flattenRasi(mahas, 2);
    expect(pageOf(rows, 6, 2, false).map((r) => r.startJd)).toEqual([5, 10]);
    expect(pageOf(rows, 10, 2, true).map((r) => r.startJd)).toEqual([0, 5]);
    expect(pageOf(rows, 99, 2, false)).toEqual([]);
    expect(pageOf(rows, 99, 2, true).map((r) => r.startJd)).toEqual([5, 10]);
  });
});
