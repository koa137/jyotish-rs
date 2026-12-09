import { describe, it, expect } from "vitest";
import {
  clearRotations,
  snap,
  overlaps,
  clampCard,
  applyDrag,
  nextFreeSlot,
  defaultDashboard,
  defaultTpDashboard,
  defaultTajakaDashboard,
  jhoraDashaPresets,
  parseDashboard,
  newWorkspace,
  MAX_WORKSPACES,
  colsFor,
  reflow,
  TARGET_CELL,
  MAX_COLS,
  COLS,
  type Card,
  type Dashboard,
} from "./layout";

const card = (x: number, y: number, w: number, h: number): Card => ({ id: "t", type: "chart", x, y, w, h, config: {} });
const idCard = (id: string, x: number, y: number, w: number, h: number): Card => ({
  id,
  type: "chart",
  x,
  y,
  w,
  h,
  config: {},
});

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

describe("colsFor", () => {
  it("keeps the 12-column base on laptop-width canvases", () => {
    // The card sizes were designed at this width — it must not change.
    expect(colsFor(1472)).toBe(COLS); // MacBook Pro 14", minus p-5 page padding
  });

  it("adds columns on wider screens instead of widening cells", () => {
    // A 21:9 3440px monitor: more columns, each still ~TARGET_CELL wide.
    const cols = colsFor(3400);
    expect(cols).toBeGreaterThan(COLS);
    expect(3400 / cols).toBeGreaterThan(TARGET_CELL * 0.85);
    expect(3400 / cols).toBeLessThan(TARGET_CELL * 1.15);
  });

  it("never drops below the base or past the ceiling", () => {
    expect(colsFor(600)).toBe(COLS);
    expect(colsFor(100000)).toBe(MAX_COLS);
  });
});

describe("reflow", () => {
  it("is a no-op for a layout that already fits", () => {
    const cards = [idCard("a", 0, 0, 4, 6), idCard("b", 4, 0, 4, 6)];
    expect(reflow(cards, 12)).toEqual(cards);
  });

  it("packs a 12-column row into one row when given more columns", () => {
    // Three charts across at 12 cols, then a positions card wrapped below.
    const cards = [
      idCard("d1", 0, 0, 4, 6),
      idCard("d9", 4, 0, 4, 6),
      idCard("d10", 8, 0, 4, 6),
      idCard("pos", 0, 6, 6, 6),
    ];
    const out = reflow(cards, 27);
    // Same sizes — cards must not stretch to fill the extra width.
    expect(out.map((c) => c.w)).toEqual([4, 4, 4, 6]);
    // The wrapped card now fits on the first row.
    expect(out.find((c) => c.id === "pos")).toMatchObject({ x: 12, y: 0 });
  });

  it("wraps cards that no longer fit when columns shrink", () => {
    const cards = [idCard("a", 0, 0, 6, 4), idCard("b", 12, 0, 6, 4), idCard("c", 18, 0, 6, 4)];
    const out = reflow(cards, 12);
    expect(out.every((c) => c.x + c.w <= 12)).toBe(true);
    expect(out.some((c) => c.y > 0)).toBe(true);
  });

  it("clamps a card wider than the grid", () => {
    expect(reflow([idCard("wide", 0, 0, 20, 4)], 12)[0]).toMatchObject({ x: 0, w: 12 });
  });

  it("preserves reading order, so switching monitors round-trips stably", () => {
    const cards = [
      idCard("a", 0, 0, 4, 6),
      idCard("b", 4, 0, 4, 6),
      idCard("c", 8, 0, 4, 6),
      idCard("d", 0, 6, 6, 6),
      idCard("e", 6, 6, 4, 8),
    ];
    const wide = reflow(cards, 27);
    const backAgain = reflow(wide, 12);
    expect(backAgain.map((c) => c.id)).toEqual(cards.map((c) => c.id));
    expect(reflow(backAgain, 12)).toEqual(backAgain); // idempotent
  });

  it("never overlaps cards", () => {
    const out = reflow(defaultDashboard().workspaces[0].cards, 27);
    for (let i = 0; i < out.length; i++)
      for (let j = i + 1; j < out.length; j++) expect(overlaps(out[i], out[j])).toBe(false);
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
  it("preserves the column count a workspace was arranged at", () => {
    const d = defaultDashboard();
    d.workspaces[0].cols = 27;
    expect(parseDashboard(JSON.parse(JSON.stringify(d))).workspaces[0].cols).toBe(27);
  });

  it("treats a workspace with no stored cols as the 12-column base", () => {
    // Layouts saved before responsive columns existed.
    const legacy = { active: "a", workspaces: [{ id: "a", name: "A", cards: [] }] };
    expect(parseDashboard(legacy).workspaces[0].cols).toBe(COLS);
  });

  it("drops unknown card types", () => {
    const dash = defaultDashboard();
    dash.workspaces[0].cards.push({ id: "x", type: "bogus" as never, x: 0, y: 0, w: 2, h: 2, config: {} });
    expect(parseDashboard(dash).workspaces[0].cards.every((c) => c.type !== ("bogus" as never))).toBe(true);
  });
});

describe("defaultTpDashboard", () => {
  it("is a single annual-chart workspace with charts, positions and a dasha", () => {
    const d = defaultTpDashboard();
    expect(d.workspaces).toHaveLength(1);
    expect(d.active).toBe(d.workspaces[0].id);
    const types = d.workspaces[0].cards.map((c) => c.type);
    expect(types.filter((t) => t === "chart")).toHaveLength(3);
    expect(types).toContain("positions");
    expect(types).toContain("dasha");
  });
  it("is what parseDashboard falls back to when asked", () => {
    expect(parseDashboard(undefined, defaultTpDashboard)).toEqual(defaultTpDashboard());
    const d = defaultTpDashboard();
    expect(parseDashboard(JSON.parse(JSON.stringify(d)), defaultTpDashboard)).toEqual(d);
  });
});

describe("defaultTajakaDashboard", () => {
  it("mirrors the TP layout under its own ids", () => {
    const tj = defaultTajakaDashboard();
    const tp = defaultTpDashboard();
    expect(tj.workspaces[0].name).toBe("Tajaka");
    expect(tj.workspaces[0].cards.map((c) => c.type)).toEqual(tp.workspaces[0].cards.map((c) => c.type));
    const tpIds = new Set(tp.workspaces[0].cards.map((c) => c.id));
    expect(tj.workspaces[0].cards.some((c) => tpIds.has(c.id))).toBe(false);
  });
});

describe("jhoraDashaPresets", () => {
  it("resets every dasha card's options as JHora's presets do, keeping the varga", () => {
    const d = defaultDashboard();
    const dasha: Card = {
      id: "x",
      type: "dasha",
      x: 0,
      y: 0,
      w: 4,
      h: 8,
      config: {
        system: "Vimshottari",
        startingPoint: "Kshema",
        seed: "Ardra",
        antarOrder: 3,
        antizodiacal: true,
        varga: "D9",
        rasiOverrides: { Chara: { start: 4 } },
      },
    };
    d.workspaces[0].cards.push(dasha);
    const out = jhoraDashaPresets(d);
    const c = out.workspaces[0].cards.find((x) => x.id === "x")!;
    expect(c.config).toEqual({ system: "Vimshottari", varga: "D9" });
    // Other cards are untouched.
    expect(out.workspaces[0].cards[0]).toBe(d.workspaces[0].cards[0]);
  });

  it("resets the graha dasha options, with the author's Tara definition", () => {
    const d = defaultDashboard();
    d.workspaces[0].cards.push({
      id: "g",
      type: "dasha",
      x: 0,
      y: 0,
      w: 4,
      h: 8,
      config: {
        mode: "other",
        otherVarga: "D9",
        charaSeed: "Moon",
        grahaOptions: { moolaSun: false, naisargikaNo310: true, taraSesham: "none", taraDefinition: "rath" },
      },
    });
    const at = (o: ReturnType<typeof jhoraDashaPresets>) => o.workspaces[0].cards.find((x) => x.id === "g")!.config;
    expect(at(jhoraDashaPresets(d))).toEqual({ mode: "other", otherVarga: "D9", charaSeed: "Moon" });
    expect(at(jhoraDashaPresets(d, true))).toEqual({
      mode: "other",
      otherVarga: "D9",
      charaSeed: "Moon",
      grahaOptions: { taraSesham: "none", taraDefinition: "parasara" },
    });
  });
});

describe("newWorkspace", () => {
  it("takes the next free Chart name and the standard layout with fresh ids", () => {
    const d = defaultDashboard();
    const w = newWorkspace(d);
    expect(w.name).toBe("Chart 4");
    expect(w.cards.map((c) => c.type)).toEqual(defaultDashboard().workspaces[0].cards.map((c) => c.type));
    const ids = new Set(d.workspaces.flatMap((x) => x.cards.map((c) => c.id)));
    expect(w.cards.every((c) => !ids.has(c.id))).toBe(true);
    expect(d.workspaces.some((x) => x.id === w.id)).toBe(false);
  });
  it("skips a name already taken", () => {
    const d = defaultDashboard();
    d.workspaces[2] = { ...d.workspaces[2], name: "Chart 4" };
    expect(newWorkspace(d).name).toBe("Chart 5");
  });
  it("allows ten", () => expect(MAX_WORKSPACES).toBe(10));
});

describe("clearRotations", () => {
  const card = (id: string, config: Record<string, unknown>, type: Card["type"] = "chart"): Card => ({
    id,
    type,
    x: 0,
    y: 0,
    w: 4,
    h: 5,
    config,
  });
  it("drops chart cards' lagna rotations and keeps everything else", () => {
    const d: Dashboard = {
      active: "a",
      workspaces: [
        { id: "a", name: "A", cols: 12, cards: [card("1", { varga: "D9", lagna: 123.4 }), card("2", { varga: "D1" })] },
      ],
    };
    const out = clearRotations(d);
    // The key goes too, so a cleared card matches a saved one that never had it.
    expect(out.workspaces[0].cards[0].config).toEqual({ varga: "D9" });
    expect(out.workspaces[0].cards[1]).toBe(d.workspaces[0].cards[1]);
  });
  it("also drops a reset rotation's leftover null", () => {
    const d: Dashboard = {
      active: "a",
      workspaces: [{ id: "a", name: "A", cols: 12, cards: [card("1", { varga: "D1", lagna: null })] }],
    };
    expect(clearRotations(d).workspaces[0].cards[0].config).toEqual({ varga: "D1" });
  });
  it("returns the same layout when nothing is rotated", () => {
    const d: Dashboard = {
      active: "a",
      workspaces: [{ id: "a", name: "A", cols: 12, cards: [card("1", { varga: "D1" })] }],
    };
    expect(clearRotations(d)).toBe(d);
  });
});
