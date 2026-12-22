import { describe, it, expect } from "vitest";
import { sortCells, ratioLabel, pct, deityBodyCells, memberKey, BODY_NAMES } from "./analysis";
import type { Deity } from "../lib/types";
import type { AnalysisCell, AnalysisResponse, ChartRef } from "../lib/types";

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

describe("deityBodyCells", () => {
  const VENUS = BODY_NAMES.indexOf("Venus");

  // A stand-in for the engine's deity lookup: one deity per 15° band.
  const deityOf = (lon: number): Deity | null => ({
    name: lon < 15 ? "Ghora" : "Rakshasa",
    description: lon < 15 ? "Awful" : "Demon",
  });

  // A chart whose bodies all sit at `lon`, so every body shares one deity.
  const lons = (lon: number) => Array(BODY_NAMES.length).fill(lon);
  const ref = (name: string): ChartRef => ({ name, date: "1990-03-15", time: "14:30:00", place: "Delhi" });

  const response = (over: Partial<AnalysisResponse>): AnalysisResponse => ({
    category: "Cat",
    nCategory: 0,
    baselineLabel: "all other charts",
    nBaseline: 0,
    minSupport: 1,
    vargas: [],
    retrograde: [],
    catLongitudes: [],
    baseLongitudes: [],
    catCharts: [],
    ...over,
  });

  it("attributes each chart to the deity of its own longitude", () => {
    // Two D60 divisions (0.5° each) apart, so the two charts differ.
    const [a, b] = [0.25, 15.25];
    const deityA = deityOf(a)!.name;
    const deityB = deityOf(b)!.name;
    expect(deityA).not.toBe(deityB);

    const res = response({
      nCategory: 2,
      catLongitudes: [lons(a), lons(b)],
      catCharts: [ref("Chart A"), ref("Chart B")],
    });
    const { members } = deityBodyCells(res, deityOf);

    // The crux: row i's deity must carry row i's chart, not its neighbour's.
    expect(members[memberKey("Venus", deityA)].map((c) => c.name)).toEqual(["Chart A"]);
    expect(members[memberKey("Venus", deityB)].map((c) => c.name)).toEqual(["Chart B"]);
    // The full record travels, so the list can show date, time and place.
    expect(members[memberKey("Venus", deityA)][0]).toEqual(ref("Chart A"));
  });

  it("groups every chart sharing a deity, and counts them in the cell", () => {
    const shared = 0.25;
    const deity = deityOf(shared)!.name;
    const res = response({
      nCategory: 3,
      catLongitudes: [lons(shared), lons(shared), lons(15.25)],
      catCharts: [ref("One"), ref("Two"), ref("Other")],
    });
    const { bodies, members } = deityBodyCells(res, deityOf);

    expect(members[memberKey("Venus", deity)].map((c) => c.name)).toEqual(["One", "Two"]);
    const venus = bodies[VENUS];
    expect(venus.body).toBe("Venus");
    // The listed members match the count the cell reports.
    expect(venus.cells.find((c) => c.bucket === deity)!.catCount).toBe(2);
  });

  it("lists only category charts, never baseline ones", () => {
    const lon = 0.25;
    const deity = deityOf(lon)!.name;
    const res = response({
      nCategory: 1,
      nBaseline: 2,
      catLongitudes: [lons(lon)],
      catCharts: [ref("In category")],
      baseLongitudes: [lons(lon), lons(lon)],
    });
    const { bodies, members } = deityBodyCells(res, deityOf);

    expect(members[memberKey("Venus", deity)].map((c) => c.name)).toEqual(["In category"]);
    // The baseline still counts toward the cell, it just isn't listed.
    expect(bodies[VENUS].cells.find((c) => c.bucket === deity)!.baseCount).toBe(2);
  });

  it("has no members for a deity nothing falls under", () => {
    const res = response({
      nCategory: 1,
      catLongitudes: [lons(0.25)],
      catCharts: [ref("Only")],
    });
    const { members } = deityBodyCells(res, deityOf);
    expect(members[memberKey("Venus", "NotADeityName")]).toBeUndefined();
  });
});
