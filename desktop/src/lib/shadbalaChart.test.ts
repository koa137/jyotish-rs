import { describe, expect, it } from "vitest";
import { balaChartData } from "./shadbalaChart";

const sun = {
  graha: "Sun",
  sthana: 180,
  dig: 30,
  kala: 120,
  cheshta: 30,
  naisargika: 60,
  drik: -6,
  rupas: 6.9,
  required: 6.5,
  ratio: 106,
};
const rahu = { graha: "Rahu", sthana: 0 }; // no required rupas: not a Shadbala planet

describe("balaChartData", () => {
  it("stacks the six balas per planet in rupas, with the required rupas", () => {
    const c = balaChartData("planets", { planets: [sun, rahu], houses: [], vimsopaka: [], vaiseshikamsa: [] });
    expect(c.labels).toEqual(["Sun"]);
    expect(c.stacked).toBe(true);
    expect(c.series.map((s) => s.label)).toEqual(["Sthana", "Dig", "Kala", "Cheshta", "Naisargika", "Drik"]);
    expect(c.series.map((s) => s.values[0])).toEqual([3, 0.5, 2, 0.5, 1, -0.1]);
    expect(c.required).toEqual([6.5]);
    expect(c.unit).toBe("rupas");
  });
  it("stacks bhava bala per house", () => {
    const c = balaChartData("houses", {
      planets: [],
      houses: [{ house: 1, adhipati: 300, dig: 60, drishti: -30 }],
      vimsopaka: [],
      vaiseshikamsa: [],
    });
    expect(c.labels).toEqual(["1"]);
    expect(c.series.map((s) => s.values[0])).toEqual([5, 1, -0.5]);
    expect(c.required).toBeNull();
  });
  it("groups the vimsopaka schemes side by side, unscaled", () => {
    const c = balaChartData("vimsopaka", {
      planets: [],
      houses: [],
      vimsopaka: [{ graha: "Moon", shadvarga: 12, saptavarga: 13, dasavarga: 14, shodasavarga: 15 }],
      vaiseshikamsa: [],
    });
    expect(c.stacked).toBe(false);
    expect(c.labels).toEqual(["Moon"]);
    expect(c.series.map((s) => s.values[0])).toEqual([12, 13, 14, 15]);
  });
});

describe("percentOfRequired", () => {
  it("is the column total over its required rupas", async () => {
    const { percentOfRequired } = await import("./balaChartConfig");
    const c = balaChartData("planets", { planets: [sun], houses: [], vimsopaka: [], vaiseshikamsa: [] });
    expect(percentOfRequired(c, 0)).toBeCloseTo((6.9 / 6.5) * 100, 6);
    const h = balaChartData("houses", {
      planets: [],
      houses: [{ house: 1, adhipati: 60 }],
      vimsopaka: [],
      vaiseshikamsa: [],
    });
    expect(percentOfRequired(h, 0)).toBeNull();
  });
});
