import { describe, it, expect } from "vitest";
import { sortCells, ratioLabel, pct } from "./analysis";
import type { AnalysisCell } from "../lib/types";

const cell = (over: Partial<AnalysisCell>): AnalysisCell => ({
  bucket: "X",
  catCount: 5,
  catPct: 0.1,
  baseCount: 5,
  basePct: 0.1,
  ratio: 1,
  score: 1,
  lowConfidence: false,
  onlyInGroup: false,
  ...over,
});

describe("sortCells", () => {
  const a = cell({ bucket: "A", score: 3, catPct: 0.1 });
  const b = cell({ bucket: "B", score: 0.5, catPct: 0.3 });
  const c = cell({ bucket: "C", score: 1, catPct: 0.2 });

  it("over-represented sorts by score descending", () => {
    expect(sortCells([a, b, c], "over").map((x) => x.bucket)).toEqual(["A", "C", "B"]);
  });
  it("under-represented sorts by score ascending", () => {
    expect(sortCells([a, b, c], "under").map((x) => x.bucket)).toEqual(["B", "C", "A"]);
  });
  it("raw sorts by category percentage descending", () => {
    expect(sortCells([a, b, c], "raw").map((x) => x.bucket)).toEqual(["B", "C", "A"]);
  });
  it("does not mutate the input array", () => {
    const input = [a, b, c];
    sortCells(input, "over");
    expect(input.map((x) => x.bucket)).toEqual(["A", "B", "C"]);
  });
});

describe("ratioLabel", () => {
  it("labels only-in-group cells", () => {
    expect(ratioLabel(cell({ onlyInGroup: true, ratio: null }))).toBe("only in group");
  });
  it("formats a multiplier with one decimal and ×", () => {
    expect(ratioLabel(cell({ ratio: 2.73 }))).toBe("2.7×");
  });
  it("formats sub-1 ratios", () => {
    expect(ratioLabel(cell({ ratio: 0.34 }))).toBe("0.3×");
  });
});

describe("pct", () => {
  it("renders a fraction as a rounded percentage", () => {
    expect(pct(0.24)).toBe("24%");
    expect(pct(0.055)).toBe("6%");
  });
});
