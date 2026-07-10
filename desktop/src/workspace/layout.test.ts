import { describe, it, expect } from "vitest";
import { snap, overlaps, clampCard, applyDrag, nextFreeSlot, defaultDashboard, parseDashboard, COLS, type Card } from "./layout";

const card = (x: number, y: number, w: number, h: number): Card =>
  ({ id: "t", type: "chart", x, y, w, h, config: {} });

describe("snap", () => {
  it("rounds pixels to the nearest cell, never negative", () => {
    expect(snap(0, 80)).toBe(0);
    expect(snap(119, 80)).toBe(1);
    expect(snap(121, 80)).toBe(2);
    expect(snap(-50, 80)).toBe(0);
  });
});

describe("overlaps", () => {
  it("detects overlap and separation", () => {
    expect(overlaps(card(0, 0, 4, 4), card(2, 2, 4, 4))).toBe(true);
    expect(overlaps(card(0, 0, 4, 4), card(4, 0, 4, 4))).toBe(false);
    expect(overlaps(card(0, 0, 4, 4), card(0, 4, 4, 4))).toBe(false);
  });
});

describe("clampCard", () => {
  it("keeps the card inside the column grid", () => {
    expect(clampCard(card(11, 0, 4, 2)).x).toBe(COLS - 4);
    expect(clampCard(card(-3, -3, 4, 2))).toMatchObject({ x: 0, y: 0 });
    expect(clampCard(card(0, 0, 99, 2)).w).toBe(COLS);
  });
});

describe("applyDrag", () => {
  it("moves by whole-cell deltas from the original position", () => {
    expect(applyDrag(card(0, 0, 4, 5), "move", 2, 1)).toMatchObject({ x: 2, y: 1 });
  });

  it("accumulates many small pointer moves without losing the sub-cell remainder", () => {
    // Regression: the old handler re-anchored on every pointermove, so a stream
    // of small (< half-cell) deltas each rounded to 0 and the card never moved.
    // Computing the delta from the fixed press point instead accumulates cleanly.
    const cellW = 100;
    const orig = card(0, 0, 4, 5);
    let moved = orig;
    let px = 0;
    let py = 0;
    for (let i = 0; i < 30; i++) {
      px += 5; // 30 events * 5px = 150px right  -> round(1.5) = 2 cols
      py += 4; // 30 events * 4px = 120px down   -> round(1.5) = 2 rows (ROW_H 80)
      moved = applyDrag(orig, "move", Math.round(px / cellW), Math.round(py / 80));
    }
    expect(moved).toMatchObject({ x: 2, y: 2 });
  });

  it("resizes from the original size and respects the per-type minimum", () => {
    expect(applyDrag(card(0, 0, 4, 5), "resize", 2, 1)).toMatchObject({ w: 6, h: 6 });
    expect(applyDrag(card(0, 0, 4, 5), "resize", -10, -10)).toMatchObject({ w: 4, h: 5 });
  });

  it("keeps the dragged card inside the grid", () => {
    expect(applyDrag(card(10, 0, 4, 2), "move", 5, 0).x).toBe(COLS - 4);
    expect(applyDrag(card(0, 0, 4, 2), "move", -5, -5)).toMatchObject({ x: 0, y: 0 });
  });
});

describe("nextFreeSlot", () => {
  it("returns 0,0 for an empty canvas", () => {
    expect(nextFreeSlot([], 4, 3)).toEqual({ x: 0, y: 0 });
  });
  it("finds a non-overlapping slot", () => {
    const slot = nextFreeSlot([card(0, 0, 12, 3)], 4, 3);
    expect(slot.y).toBeGreaterThanOrEqual(3);
  });
});

describe("defaultDashboard / parseDashboard", () => {
  it("has three workspaces with chart1 active", () => {
    const d = defaultDashboard();
    expect(d.workspaces.map((w) => w.id)).toEqual(["chart1", "chart2", "chart3"]);
    expect(d.active).toBe("chart1");
  });
  it("round-trips through JSON", () => {
    const d = defaultDashboard();
    expect(parseDashboard(JSON.parse(JSON.stringify(d)))).toEqual(d);
  });
  it("falls back to default on garbage", () => {
    expect(parseDashboard(null)).toEqual(defaultDashboard());
    expect(parseDashboard({ workspaces: "nope" })).toEqual(defaultDashboard());
  });
  it("drops unknown card types", () => {
    const dash = defaultDashboard();
    dash.workspaces[0].cards.push({ id: "x", type: "bogus" as never, x: 0, y: 0, w: 2, h: 2, config: {} });
    expect(parseDashboard(dash).workspaces[0].cards.every((c) => c.type !== ("bogus" as never))).toBe(true);
  });
});
