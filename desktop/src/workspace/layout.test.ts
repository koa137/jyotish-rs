import { describe, it, expect } from "vitest";
import { snap, overlaps, clampCard, nextFreeSlot, defaultDashboard, parseDashboard, COLS, type Card } from "./layout";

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
