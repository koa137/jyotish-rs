# Customizable Dashboard Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Turn the fixed Chart tab into a card-based, drag/resize grid canvas with three switchable workspaces (Chart 1/2/3) of one shared active chart, and break up the App.tsx monolith into card/component files.

**Architecture:** A custom Solid CSS/absolute-positioned grid engine (layout = signals, pure math in `layout.ts`). App-global chart state moves into a `ChartContext`. Four card components (Chart/Dasha/Positions/Birth) consume the context + their own persisted config. A `Workspace` hosts the grid + a right palette; three global workspaces persist in `settings.json`.

**Tech Stack:** Solid.js, Tailwind v4, TypeScript (strict, noUnusedLocals), Tauri v2, Bun, Vitest (added here for the pure layout tests).

## Global Constraints

- Package manager is **Bun** — run `bun install`, `bun run …`, `bunx …`. Never `npm`.
- TypeScript is strict with `noUnusedLocals`/`noUnusedParameters` — no dead code; every task ends with `bunx tsc --noEmit` clean and `bun run build` succeeding.
- Solid.js reactivity: never destructure props; read signals as calls (`x()`).
- Keep the app building and functional at **every** task boundary. Behavior-preserving refactors must not change what the user sees until the integration task deliberately swaps the Chart tab.
- No backend calculation changes. The only Rust change is widening `AppSettings` with an opaque `workspaces` blob.
- Grid: **12 columns**, row height **80px**, gap **12px** (constants in `layout.ts`).
- Match existing style constants (`PANEL`, `SELECT`, `INPUT`, `BTN_PRIMARY`, `FIELD_LABEL`, `CONTROL`) and Tailwind conventions already in `App.tsx`.
- Frontend lives in `desktop/src`; run commands from `desktop/`.

---

## File Structure

```
desktop/src/
  App.tsx                      thin shell: tab bar, providers, modals wiring (shrinks a lot)
  lib/
    types.ts                   shared TS types (PlanetDto, VargaChart, ChartResponse, DashaSpan, BirthPayload, DashaOpts, …)
    format.ts                  dms(), fmtDate(), isActive(), dmsParts(), fromDms()
  chart/
    ChartContext.tsx           ChartCtx type, ChartProvider, useChart()
  workspace/
    layout.ts                  grid constants, Card/Workspace types, pure math, defaults, (de)serialize
    layout.test.ts             vitest unit tests for layout.ts
    Workspace.tsx              the canvas: measures width, renders GridCards, drag/resize, hosts Palette
    GridCard.tsx               card chrome (header drag handle, resize handle, remove) + dispatch by type
    Palette.tsx                right-side drawer; drag/click to add a card
  cards/
    ChartCard.tsx              divisional wheel + controls
    DashaCard.tsx              dasha panel (from DashaPanel)
    PositionsCard.tsx          positions table
    BirthCard.tsx              birth summary + edit trigger
  components/
    DmsInput.tsx               moved from App.tsx
    BirthSheet.tsx             the birth-data modal, extracted from App.tsx
```

Existing components already in `App.tsx` to relocate: `DmsInput` (~L157), `DashaNode` (~L201), `DashaPanel` (~L278), `TithiPraveshaView` (~L450, stays but imports shared types). Helpers `dms`/`fmtDate`/`isActive`/`dmsParts`/`fromDms` and the type aliases live near the top of `App.tsx`.

> **Testing note:** Only `layout.ts` carries genuine logic and is TDD'd with Vitest. The card/UI tasks are behavior-preserving extractions of working code; their gate is `tsc --noEmit` + `bun run build` + the explicit manual check listed in the task. Do not invent shallow render tests for visual components.

---

### Task 1: Extract shared types and format helpers

**Files:**
- Create: `desktop/src/lib/types.ts`
- Create: `desktop/src/lib/format.ts`
- Create: `desktop/src/lib/ui.ts`
- Modify: `desktop/src/App.tsx` (remove the moved decls, add imports)

**Interfaces:**
- Produces: `lib/types.ts` exports `PlanetDto, VargaGrahaRow, VargaLagna, VargaChart, DashaSpan, BirthPayload, ChartResponse, City, Style, DashaScheme, DashaOpts, LagnaTransit, MixedSpec, TithiPravesha` (copy the existing `type` aliases verbatim from `App.tsx`). `lib/format.ts` exports `dms(deg:number):string`, `fmtDate(jd:number):string`, `isActive(startJd:number,endJd:number):boolean`, `dmsParts(dec:number,axis:"lat"|"lon")`, `fromDms(deg:number,min:number,sec:number,hemi:string):number`. `lib/ui.ts` exports the style-class constants `CONTROL, INPUT, SELECT, BTN_PRIMARY, BTN_SECONDARY, FIELD_LABEL, PANEL`.

- [ ] **Step 1: Create `lib/types.ts`** — move every `type X = {…}` / `type X = …` alias currently declared at module scope in `App.tsx` (search for `^type ` and the `type Style`, `type DashaScheme`, `type MixedSpec`, `type TithiPravesha`, `type LagnaTransit`, `type DashaOpts` decls) into this file, each prefixed with `export`. Leave `DASHA_LEVELS`, `STARTING_POINTS` in App for now.

- [ ] **Step 2: Create `lib/format.ts`** — move the `dms`, `fmtDate`, `isActive` functions and the `dmsParts`/`fromDms` helpers from `App.tsx` here, each prefixed with `export`. (Leave `DmsInput` component in App for Task 8.)

- [ ] **Step 3: Create `lib/ui.ts`** — move the module-level style constants `CONTROL, INPUT, SELECT, BTN_PRIMARY, BTN_SECONDARY, FIELD_LABEL, PANEL` from `App.tsx` here, each prefixed with `export` (copy the exact class strings). These are imported by App and every card/component in later tasks.

- [ ] **Step 4: Update `App.tsx` imports** — delete the moved decls; add at top:
```ts
import type { PlanetDto, VargaGrahaRow, VargaLagna, VargaChart, DashaSpan, BirthPayload, ChartResponse, City, Style, DashaScheme, DashaOpts, LagnaTransit, MixedSpec, TithiPravesha } from "./lib/types";
import { dms, fmtDate, isActive, dmsParts, fromDms } from "./lib/format";
import { CONTROL, INPUT, SELECT, BTN_PRIMARY, BTN_SECONDARY, FIELD_LABEL, PANEL } from "./lib/ui";
```
Keep `DmsInput` in App.tsx but have it call the imported `dmsParts`/`fromDms`.

- [ ] **Step 5: Verify** — `cd desktop && bunx tsc --noEmit` (Expected: clean) and `bun run build` (Expected: `✓ built`).

- [ ] **Step 6: Commit**
```bash
git add desktop/src/lib desktop/src/App.tsx && git commit -m "refactor: extract shared types, format helpers, and ui constants to lib/"
```

---

### Task 2: Set up Vitest for the frontend

**Files:**
- Modify: `desktop/package.json`
- Create: `desktop/vitest.config.ts`
- Create: `desktop/src/lib/format.test.ts` (a trivial test to prove the runner works)

**Interfaces:**
- Produces: a `bun run test` script that runs Vitest.

- [ ] **Step 1: Install Vitest**
```bash
cd desktop && bun add -d vitest
```

- [ ] **Step 2: Add `vitest.config.ts`**
```ts
import { defineConfig } from "vitest/config";
import solid from "vite-plugin-solid";

export default defineConfig({
  plugins: [solid()],
  test: { environment: "node", include: ["src/**/*.test.ts"] },
});
```

- [ ] **Step 3: Add test script to `package.json`** — inside `"scripts"`, add `"test": "vitest run"`.

- [ ] **Step 4: Write a proving test `src/lib/format.test.ts`**
```ts
import { describe, it, expect } from "vitest";
import { dms } from "./format";

describe("dms", () => {
  it("formats degrees as d°m'", () => {
    expect(dms(18.5)).toContain("18");
  });
});
```

- [ ] **Step 5: Run it** — `cd desktop && bun run test` (Expected: 1 passed).

- [ ] **Step 6: Commit**
```bash
git add desktop/package.json desktop/vitest.config.ts desktop/bun.lock desktop/src/lib/format.test.ts && git commit -m "chore: add vitest for frontend unit tests"
```

---

### Task 3: Layout engine (`workspace/layout.ts`) — TDD

**Files:**
- Create: `desktop/src/workspace/layout.ts`
- Create: `desktop/src/workspace/layout.test.ts`

**Interfaces:**
- Produces:
  - Constants: `COLS = 12`, `ROW_H = 80`, `GAP = 12`.
  - Types:
    ```ts
    export type CardType = "chart" | "dasha" | "positions" | "birth";
    export type Card = { id: string; type: CardType; x: number; y: number; w: number; h: number; config: Record<string, unknown> };
    export type Workspace = { id: string; name: string; cards: Card[] };
    export type Dashboard = { workspaces: Workspace[]; active: string };
    ```
  - Functions:
    - `snap(px: number, cell: number): number` — nearest cell index (`Math.max(0, Math.round(px / cell))`).
    - `overlaps(a: Card, b: Card): boolean`.
    - `clampCard(c: Card, cols?: number): Card` — keep `x>=0`, `x+w<=cols`, `w>=1`, `h>=1`, `y>=0`.
    - `nextFreeSlot(cards: Card[], w: number, h: number, cols?: number): { x: number; y: number }`.
    - `MIN_SIZE: Record<CardType, { w: number; h: number }>` and `DEFAULT_SIZE: Record<CardType, { w: number; h: number }>`.
    - `defaultDashboard(): Dashboard` — the three preset workspaces.
    - `parseDashboard(raw: unknown): Dashboard` — validate an unknown blob, falling back to `defaultDashboard()` on anything malformed; unknown card types dropped.
    - `uid(): string`.

- [ ] **Step 1: Write failing tests `layout.test.ts`**
```ts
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
```

- [ ] **Step 2: Run to verify failure** — `cd desktop && bun run test` (Expected: FAIL — `layout.ts` not found).

- [ ] **Step 3: Implement `layout.ts`**
```ts
export const COLS = 12;
export const ROW_H = 80;
export const GAP = 12;

export type CardType = "chart" | "dasha" | "positions" | "birth";
export type Card = { id: string; type: CardType; x: number; y: number; w: number; h: number; config: Record<string, unknown> };
export type Workspace = { id: string; name: string; cards: Card[] };
export type Dashboard = { workspaces: Workspace[]; active: string };

const TYPES: CardType[] = ["chart", "dasha", "positions", "birth"];

export const MIN_SIZE: Record<CardType, { w: number; h: number }> = {
  chart: { w: 4, h: 5 },
  dasha: { w: 3, h: 5 },
  positions: { w: 4, h: 4 },
  birth: { w: 3, h: 2 },
};
export const DEFAULT_SIZE: Record<CardType, { w: number; h: number }> = {
  chart: { w: 4, h: 6 },
  dasha: { w: 4, h: 8 },
  positions: { w: 6, h: 6 },
  birth: { w: 4, h: 2 },
};

let counter = 0;
export const uid = (): string => `c${Date.now().toString(36)}${(counter++).toString(36)}`;

export const snap = (px: number, cell: number): number => Math.max(0, Math.round(px / cell));

export const overlaps = (a: Card, b: Card): boolean =>
  a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;

export const clampCard = (c: Card, cols = COLS): Card => {
  const w = Math.min(cols, Math.max(1, c.w));
  const h = Math.max(1, c.h);
  return { ...c, w, h, x: Math.min(cols - w, Math.max(0, c.x)), y: Math.max(0, c.y) };
};

export const nextFreeSlot = (cards: Card[], w: number, h: number, cols = COLS): { x: number; y: number } => {
  for (let y = 0; y < 1000; y++) {
    for (let x = 0; x <= cols - w; x++) {
      const probe: Card = { id: "", type: "chart", x, y, w, h, config: {} };
      if (!cards.some((c) => overlaps(probe, c))) return { x, y };
    }
  }
  return { x: 0, y: 0 };
};

// Default cards use STABLE ids (not uid()) so defaultDashboard() is
// deterministic — two calls are deep-equal, which the fallback/round-trip
// tests rely on. uid() is only for cards the user adds at runtime.
const chart = (id: string, x: number, y: number, varga: string): Card =>
  ({ id, type: "chart", x, y, ...DEFAULT_SIZE.chart, config: { varga, chalit: false } });

export const defaultDashboard = (): Dashboard => ({
  active: "chart1",
  workspaces: [
    {
      id: "chart1",
      name: "Chart 1",
      cards: [
        chart("w1-d1", 0, 0, "D1"),
        chart("w1-d9", 4, 0, "D9"),
        chart("w1-d10", 8, 0, "D10"),
        { id: "w1-pos", type: "positions", x: 0, y: 6, ...DEFAULT_SIZE.positions, config: { varga: "D1" } },
        { id: "w1-dasha", type: "dasha", x: 6, y: 6, ...DEFAULT_SIZE.dasha, config: {} },
      ],
    },
    {
      id: "chart2",
      name: "Chart 2",
      cards: [
        { id: "w2-dasha", type: "dasha", x: 0, y: 0, ...DEFAULT_SIZE.dasha, config: {} },
        chart("w2-d1", 4, 0, "D1"),
        { id: "w2-pos", type: "positions", x: 8, y: 0, w: 4, h: 6, config: { varga: "D1" } },
      ],
    },
    {
      id: "chart3",
      name: "Chart 3",
      cards: [
        { id: "w3-birth", type: "birth", x: 0, y: 0, ...DEFAULT_SIZE.birth, config: {} },
        chart("w3-d1", 0, 2, "D1"),
        { id: "w3-pos", type: "positions", x: 4, y: 2, ...DEFAULT_SIZE.positions, config: { varga: "D1" } },
      ],
    },
  ],
});

const isCard = (v: any): v is Card =>
  v && TYPES.includes(v.type) && ["x", "y", "w", "h"].every((k) => typeof v[k] === "number") &&
  typeof v.id === "string" && typeof v.config === "object";

export const parseDashboard = (raw: unknown): Dashboard => {
  const d = raw as any;
  if (!d || !Array.isArray(d.workspaces) || typeof d.active !== "string") return defaultDashboard();
  try {
    const workspaces: Workspace[] = d.workspaces.map((w: any) => ({
      id: String(w.id),
      name: String(w.name),
      cards: (Array.isArray(w.cards) ? w.cards : []).filter(isCard).map((c: Card) => ({
        id: c.id, type: c.type, x: c.x, y: c.y, w: c.w, h: c.h, config: c.config ?? {},
      })),
    }));
    if (workspaces.length === 0) return defaultDashboard();
    const active = workspaces.some((w) => w.id === d.active) ? d.active : workspaces[0].id;
    return { workspaces, active };
  } catch {
    return defaultDashboard();
  }
};
```

- [ ] **Step 4: Run tests** — `cd desktop && bun run test` (Expected: all passing).

- [ ] **Step 5: Commit**
```bash
git add desktop/src/workspace/layout.ts desktop/src/workspace/layout.test.ts && git commit -m "feat: grid layout engine (pure math + defaults)"
```

---

### Task 4: ChartContext

**Files:**
- Create: `desktop/src/chart/ChartContext.tsx`
- Modify: `desktop/src/App.tsx` (wrap render tree in provider; expose current signals through it)

**Interfaces:**
- Produces:
  ```ts
  export type ChartCtx = {
    chart: () => ChartResponse | null;
    castBirth: () => BirthPayload | null;
    style: () => Style;
    vargaMethods: () => Record<string, number>;
    nakshatras: () => string[];
    dashaList: () => DashaScheme[];
    vargaByCode: (chart: ChartResponse, code: string) => VargaChart | undefined;
    vargaMethodCustom: (code: string) => boolean;
    vargaMethodLabel: (code: string) => string;
    setError: (e: string) => void;
    editBirth: () => void;
  };
  export function useChart(): ChartCtx;
  export const ChartProvider: (p: { value: ChartCtx; children: any }) => any;
  ```

- [ ] **Step 1: Create `ChartContext.tsx`**
```tsx
import { createContext, useContext, type JSX } from "solid-js";
import type { ChartResponse, BirthPayload, Style, DashaScheme, VargaChart } from "../lib/types";

export type ChartCtx = {
  chart: () => ChartResponse | null;
  castBirth: () => BirthPayload | null;
  style: () => Style;
  vargaMethods: () => Record<string, number>;
  nakshatras: () => string[];
  dashaList: () => DashaScheme[];
  vargaByCode: (chart: ChartResponse, code: string) => VargaChart | undefined;
  vargaMethodCustom: (code: string) => boolean;
  vargaMethodLabel: (code: string) => string;
  setError: (e: string) => void;
  editBirth: () => void;
};

const Ctx = createContext<ChartCtx>();
export const ChartProvider = (p: { value: ChartCtx; children: JSX.Element }) => (
  <Ctx.Provider value={p.value}>{p.children}</Ctx.Provider>
);
export function useChart(): ChartCtx {
  const c = useContext(Ctx);
  if (!c) throw new Error("useChart must be used within ChartProvider");
  return c;
}
```

- [ ] **Step 2: Provide it in App.tsx** — near the top of `App()` after the relevant signals exist, build the value and wrap the returned JSX. Change `vargaByCode` to take the chart explicitly (it currently closes over `chart()`); define a local `const vargaByCode = (c: ChartResponse, code: string) => c.vargas.find(v => v.code === code);` and update existing call sites to pass the chart. Then:
```tsx
const chartCtx: ChartCtx = {
  chart, castBirth, style, vargaMethods, nakshatras, dashaList,
  vargaByCode, vargaMethodCustom, vargaMethodLabel, setError, editBirth,
};
```
Wrap the outermost returned element: `<ChartProvider value={chartCtx}> … </ChartProvider>`.

- [ ] **Step 3: Verify** — `cd desktop && bunx tsc --noEmit` clean; `bun run build` succeeds; app still renders identically (manual: launch dev, confirm Chart tab unchanged).

- [ ] **Step 4: Commit**
```bash
git add desktop/src/chart desktop/src/App.tsx && git commit -m "feat: ChartContext provider for shared chart state"
```

---

### Task 5: ChartCard component

**Files:**
- Create: `desktop/src/cards/ChartCard.tsx`
- Modify: none yet (component is built and compiled; wired in Task 12)

**Interfaces:**
- Consumes: `useChart()`, `layout.ts` types.
- Produces: `export function ChartCard(p: { config: ChartCardConfig; onConfig: (c: ChartCardConfig) => void }): JSX.Element` where
  ```ts
  export type ChartCardConfig = { varga: string; chalit?: boolean; mixed?: { base: string; sub: string } | null; lagna?: number | null };
  ```

- [ ] **Step 1: Build `ChartCard.tsx`** — port the per-panel logic currently in `App.tsx`'s chart-panel `<For each={panelVargas()}>` block (the effective-chart accessor, varga `<select>` with `＋ Sub-division…` and `__mixed__`, Rasi/Chalit toggle, method badge, and the `<VedicChart>` with `bhavaChalit`, `onSelectLagna`, `lagnaMarker`, right-click `onContextMenu` lagna transit). Replace panel-array state with the single card's `p.config` fields via `p.onConfig({...p.config, …})`. Read `chart()`, `style()`, `vargaMethodCustom/Label`, `castBirth()`, `setError` from `useChart()`. Mixed-chart generation calls `invoke<VargaChart>("mixed_chart", { birth: castBirth(), base, sub })`; lagna transit uses the existing menu/popover pattern but scoped inside the card. The card renders only when `chart()` is non-null (`<Show when={ctx.chart()}>`). Root element fills its GridCard: `class="flex h-full w-full flex-col"`.

- [ ] **Step 2: Verify** — `bunx tsc --noEmit` clean; `bun run build` succeeds. (`ChartCard` is exported, so `noUnusedLocals` does not flag it despite not being imported anywhere yet; Vite tree-shakes it out of the bundle until Task 12 wires it in.)

- [ ] **Step 3: Commit**
```bash
git add desktop/src/cards/ChartCard.tsx && git commit -m "feat: ChartCard (divisional wheel + controls)"
```

---

### Task 6: DashaCard component

**Files:**
- Create: `desktop/src/cards/DashaCard.tsx`
- Create: `desktop/src/components/DashaNode.tsx` (moved from App.tsx)

**Interfaces:**
- Consumes: `useChart()`.
- Produces: `export function DashaCard(p: { config: DashaCardConfig; onConfig: (c: DashaCardConfig) => void }): JSX.Element` where
  ```ts
  export type DashaCardConfig = { system?: string; startingPoint?: string; varga?: string; seed?: string; backward?: boolean; annualDays?: number | null };
  ```

- [ ] **Step 1: Move `DashaNode`** into `components/DashaNode.tsx` (export it); it imports `DashaSpan, DashaOpts, BirthPayload` from `lib/types`, `fmtDate, isActive` from `lib/format`, and `DASHA_LEVELS` (move that const here too).

- [ ] **Step 2: Build `DashaCard.tsx`** from the existing `DashaPanel` component: same JSX (system selector, ⚙ options details, `<DashaNode>` list), but instead of props `{birth, vargas, dashaList, nakshatras, annualDays}` it reads `chart()`, `castBirth()`, `dashaList()`, `nakshatras()` from `useChart()` and stores its dasha selection in `p.config` (defaulting from the scheme). `birth` for `get_dasha`/`expand_dasha` is `castBirth()`; `vargas` for the divisional-chart dropdown is `chart()?.vargas ?? []`. Guard with `<Show when={ctx.castBirth()}>`.

- [ ] **Step 3: Verify** — `bunx tsc --noEmit` clean; `bun run build` succeeds.

- [ ] **Step 4: Commit**
```bash
git add desktop/src/cards/DashaCard.tsx desktop/src/components/DashaNode.tsx && git commit -m "feat: DashaCard + extract DashaNode"
```

---

### Task 7: PositionsCard component

**Files:**
- Create: `desktop/src/cards/PositionsCard.tsx`

**Interfaces:**
- Consumes: `useChart()`, `dms` from `lib/format`.
- Produces: `export function PositionsCard(p: { config: { varga: string }; onConfig: (c: { varga: string }) => void }): JSX.Element`.

- [ ] **Step 1: Build `PositionsCard.tsx`** — port the positions `<section>` from `App.tsx`'s info panel: the varga `<select>` (from `chart()?.vargas`), and the `<table>` with the Lagna row + `<For each={v().grahas}>` rows (graha, rashi, `dms(degreeInSign)`, nakshatra, pada, retrograde ℞). Uses `useChart().vargaByCode(chart(), p.config.varga)`. Root `class="flex h-full w-full flex-col overflow-auto"`.

- [ ] **Step 2: Verify** — `bunx tsc --noEmit` clean; `bun run build` succeeds.

- [ ] **Step 3: Commit**
```bash
git add desktop/src/cards/PositionsCard.tsx && git commit -m "feat: PositionsCard (positions table)"
```

---

### Task 8: BirthCard + BirthSheet + DmsInput extraction

**Files:**
- Create: `desktop/src/cards/BirthCard.tsx`
- Create: `desktop/src/components/DmsInput.tsx` (moved from App.tsx)
- Create: `desktop/src/components/BirthSheet.tsx` (the birth-data modal, extracted from App.tsx)
- Modify: `desktop/src/App.tsx` (import moved components; the sheet's open/submit state stays in App and is passed to `BirthSheet`)

**Interfaces:**
- Consumes: `useChart()` (`castBirth`, `editBirth`, ayanamsa/ephemeris display via `chart()`).
- Produces:
  - `export function DmsInput(p: { value: number; axis: "lat"|"lon"; onChange: (v: number) => void })` (moved verbatim, imports `dmsParts/fromDms`).
  - `export function BirthSheet(p: BirthSheetProps)` — props are the existing sheet's signals/handlers lifted to an interface (name/place/date/time/timezone/lat/lon getters+setters, suggestions, `onCast`, `onSaveAndCast`, `onCancel`, `editing`, `loading`, `error`). Move the sheet JSX (`<Show when={sheetOpen()}>…</Show>`) here.
  - `export function BirthCard(p: { config: {} })` — renders the birth summary line + ayanamsa/ephemeris line, with an "✎ Edit" button calling `useChart().editBirth()`.

- [ ] **Step 1: Move `DmsInput`** into `components/DmsInput.tsx`.
- [ ] **Step 2: Extract `BirthSheet`** — cut the birth-data `<Show when={sheetOpen()}>` modal into `components/BirthSheet.tsx` as `BirthSheet(props)`; App keeps the signals and renders `<BirthSheet …props/>` where it used to be. Verify the modal still opens/edits/casts unchanged.
- [ ] **Step 3: Build `BirthCard.tsx`** — the birth summary button (`birthSummary()` text + ✎ Edit) and the `Sidereal · … · Swiss Ephemeris` line, reading `chart()` from context and calling `ctx.editBirth()`.
- [ ] **Step 4: Verify** — `bunx tsc --noEmit` clean; `bun run build`; manual: New/Edit chart sheet still works.
- [ ] **Step 5: Commit**
```bash
git add desktop/src/cards/BirthCard.tsx desktop/src/components/DmsInput.tsx desktop/src/components/BirthSheet.tsx desktop/src/App.tsx && git commit -m "feat: BirthCard + extract BirthSheet and DmsInput"
```

---

### Task 9: GridCard chrome

**Files:**
- Create: `desktop/src/workspace/GridCard.tsx`

**Interfaces:**
- Consumes: `layout.ts` (`Card`, `ROW_H`, `MIN_SIZE`), the four card components.
- Produces:
  ```ts
  export function GridCard(p: {
    card: Card; cellW: number;
    onMoveStart: (e: PointerEvent) => void;
    onResizeStart: (e: PointerEvent) => void;
    onRemove: () => void;
    onConfig: (config: Record<string, unknown>) => void;
    dragging: boolean;
  }): JSX.Element;
  ```

- [ ] **Step 1: Build `GridCard.tsx`** — absolutely-positioned wrapper sized from grid coords:
```tsx
import { Show } from "solid-js";
import { type Card, ROW_H, GAP } from "./layout";
import { ChartCard, type ChartCardConfig } from "../cards/ChartCard";
import { DashaCard, type DashaCardConfig } from "../cards/DashaCard";
import { PositionsCard } from "../cards/PositionsCard";
import { BirthCard } from "../cards/BirthCard";
import { PANEL } from "../lib/ui"; // (see Step 2)

export function GridCard(p: {
  card: Card; cellW: number;
  onMoveStart: (e: PointerEvent) => void;
  onResizeStart: (e: PointerEvent) => void;
  onRemove: () => void;
  onConfig: (config: Record<string, unknown>) => void;
  dragging: boolean;
}) {
  const c = () => p.card;
  const title = () => ({ chart: "Chart", dasha: "Dasha", positions: "Positions", birth: "Birth" })[c().type];
  return (
    <div
      class={`absolute overflow-hidden flex flex-col ${PANEL}`}
      classList={{ "z-20 opacity-90 shadow-lg": p.dragging }}
      style={{
        left: `${c().x * p.cellW}px`,
        top: `${c().y * ROW_H}px`,
        width: `${c().w * p.cellW - GAP}px`,
        height: `${c().h * ROW_H - GAP}px`,
      }}
    >
      <div
        class="flex cursor-move items-center justify-between border-b border-line px-2 py-1 text-[0.72rem] font-semibold text-muted select-none"
        onPointerDown={p.onMoveStart}
      >
        <span>{title()}</span>
        <button class="px-1 text-faint hover:text-error" onPointerDown={(e) => e.stopPropagation()} onClick={p.onRemove}>✕</button>
      </div>
      <div class="min-h-0 flex-1 overflow-auto p-2">
        <Show when={c().type === "chart"}>
          <ChartCard config={c().config as ChartCardConfig} onConfig={p.onConfig} />
        </Show>
        <Show when={c().type === "dasha"}>
          <DashaCard config={c().config as DashaCardConfig} onConfig={p.onConfig} />
        </Show>
        <Show when={c().type === "positions"}>
          <PositionsCard config={c().config as { varga: string }} onConfig={p.onConfig} />
        </Show>
        <Show when={c().type === "birth"}>
          <BirthCard config={{}} />
        </Show>
      </div>
      <div
        class="absolute bottom-0 right-0 h-4 w-4 cursor-se-resize"
        style={{ background: "linear-gradient(135deg, transparent 50%, var(--color-line-strong) 50%)" }}
        onPointerDown={p.onResizeStart}
      />
    </div>
  );
}
```

- [ ] **Step 2: Verify** — `bunx tsc --noEmit` clean; `bun run build` succeeds. (`PANEL` is imported from `lib/ui` created in Task 1.)

- [ ] **Step 3: Commit**
```bash
git add desktop/src/workspace/GridCard.tsx && git commit -m "feat: GridCard chrome + card type dispatch"
```

---

### Task 10: Palette drawer

**Files:**
- Create: `desktop/src/workspace/Palette.tsx`

**Interfaces:**
- Consumes: `layout.ts` (`Card`, `CardType`, `DEFAULT_SIZE`, `nextFreeSlot`, `uid`).
- Produces: `export function Palette(p: { open: boolean; existing: Card[]; onAdd: (c: Card) => void }): JSX.Element`.

- [ ] **Step 1: Build `Palette.tsx`**
```tsx
import { For, Show } from "solid-js";
import { type Card, type CardType, DEFAULT_SIZE, nextFreeSlot, uid } from "./layout";

const ITEMS: { type: CardType; label: string }[] = [
  { type: "chart", label: "Chart" },
  { type: "dasha", label: "Dasha" },
  { type: "positions", label: "Positions" },
  { type: "birth", label: "Birth details" },
];

export function Palette(p: { open: boolean; existing: Card[]; onAdd: (c: Card) => void }) {
  const add = (type: CardType) => {
    const size = DEFAULT_SIZE[type];
    const slot = nextFreeSlot(p.existing, size.w, size.h);
    const config = type === "chart" ? { varga: "D1", chalit: false } : type === "positions" ? { varga: "D1" } : {};
    p.onAdd({ id: uid(), type, x: slot.x, y: slot.y, w: size.w, h: size.h, config });
  };
  return (
    <Show when={p.open}>
      <div class="ml-3 w-48 shrink-0 rounded-panel border border-line bg-panel p-3">
        <h3 class="mb-2 text-[0.72rem] font-semibold uppercase tracking-[0.04em] text-faint">Add card</h3>
        <div class="flex flex-col gap-2">
          <For each={ITEMS}>
            {(it) => (
              <button
                class="rounded-md border border-line-strong px-3 py-2 text-left text-[0.85rem] hover:border-accent hover:bg-panel-2"
                onClick={() => add(it.type)}
              >
                + {it.label}
              </button>
            )}
          </For>
        </div>
      </div>
    </Show>
  );
}
```
(V1: click-to-add into the next free slot — the spec's simpler affordance. Drag-from-palette can be layered on later without changing interfaces.)

- [ ] **Step 2: Verify** — `bunx tsc --noEmit` clean; `bun run build` succeeds (Palette compiles standalone; Task 11 imports it).

- [ ] **Step 3: Commit**
```bash
git add desktop/src/workspace/Palette.tsx && git commit -m "feat: Palette drawer (click to add cards)"
```

---

### Task 11: Workspace canvas (grid + drag/resize)

**Files:**
- Create: `desktop/src/workspace/Workspace.tsx`

**Interfaces:**
- Consumes: `layout.ts`, `GridCard`.
- Produces:
  ```ts
  export function Workspace(p: {
    workspace: Workspace;
    onChange: (ws: Workspace) => void;
    paletteOpen: boolean;
  }): JSX.Element;
  ```

- [ ] **Step 1: Build `Workspace.tsx`** — measure container width, render each card via `GridCard`, and handle pointer-based move/resize with grid snapping:
```tsx
import { Index, createSignal, onCleanup, onMount } from "solid-js";
import { GridCard } from "./GridCard";
import { type Workspace as WS, type Card, COLS, ROW_H, clampCard, MIN_SIZE } from "./layout";
import { Palette } from "./Palette";

export function Workspace(p: { workspace: WS; onChange: (ws: WS) => void; paletteOpen: boolean }) {
  let host!: HTMLDivElement;
  const [width, setWidth] = createSignal(1200);
  const cell = () => width() / COLS; // pixel width of one grid column
  const [drag, setDrag] = createSignal<{ id: string; mode: "move" | "resize"; sx: number; sy: number; ox: number; oy: number } | null>(null);

  onMount(() => {
    const ro = new ResizeObserver(() => setWidth(host.clientWidth));
    ro.observe(host);
    setWidth(host.clientWidth);
    onCleanup(() => ro.disconnect());
  });

  const update = (id: string, fn: (c: Card) => Card) =>
    p.onChange({ ...p.workspace, cards: p.workspace.cards.map((c) => (c.id === id ? clampCard(fn(c)) : c)) });

  const start = (id: string, mode: "move" | "resize") => (e: PointerEvent) => {
    e.preventDefault();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    const c = p.workspace.cards.find((x) => x.id === id)!;
    setDrag({ id, mode, sx: e.clientX, sy: e.clientY, ox: c.x, oy: c.y });
    const move = (ev: PointerEvent) => {
      const d = drag(); if (!d) return;
      const dcx = Math.round((ev.clientX - d.sx) / cell());
      const dcy = Math.round((ev.clientY - d.sy) / ROW_H);
      update(id, (card) => {
        if (d.mode === "move") return { ...card, x: d.ox + dcx, y: d.oy + dcy };
        const min = MIN_SIZE[card.type];
        return { ...card, w: Math.max(min.w, card.w + dcx), h: Math.max(min.h, card.h + dcy) };
      });
      // re-anchor so deltas are incremental
      setDrag({ ...d, sx: ev.clientX, sy: ev.clientY, ox: d.mode === "move" ? d.ox + dcx : d.ox, oy: d.mode === "move" ? d.oy + dcy : d.oy });
    };
    const up = () => { setDrag(null); window.removeEventListener("pointermove", move); window.removeEventListener("pointerup", up); };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
  };

  const rows = () => Math.max(6, ...p.workspace.cards.map((c) => c.y + c.h)) + 2;

  const addCard = (card: Card) => p.onChange({ ...p.workspace, cards: [...p.workspace.cards, card] });
  const removeCard = (id: string) => p.onChange({ ...p.workspace, cards: p.workspace.cards.filter((c) => c.id !== id) });

  return (
    <div class="relative flex">
      <div ref={host} class="relative flex-1" style={{ height: `${rows() * ROW_H}px` }}>
        {/* <Index> keys by position (not object reference), so a dragged card
            re-renders in place instead of unmounting/remounting on each move. */}
        <Index each={p.workspace.cards}>
          {(card) => (
            <GridCard
              card={card()} cellW={cell()}
              dragging={drag()?.id === card().id}
              onMoveStart={(e) => start(card().id, "move")(e)}
              onResizeStart={(e) => start(card().id, "resize")(e)}
              onRemove={() => removeCard(card().id)}
              onConfig={(config) => update(card().id, (c) => ({ ...c, config }))}
            />
          )}
        </Index>
      </div>
      <Palette open={p.paletteOpen} onAdd={addCard} existing={p.workspace.cards} />
    </div>
  );
}
```
(Snapping happens because deltas are integer cell counts; `clampCard` keeps cards in-bounds. The re-anchor keeps moves incremental so the card tracks the pointer.)

- [ ] **Step 2: Verify** — `bunx tsc --noEmit` clean; `bun run build` succeeds. (Imports `GridCard` from Task 9 and `Palette` from Task 10 — both exist. The component isn't mounted yet; that happens in Task 12.)

- [ ] **Step 3: Commit**
```bash
git add desktop/src/workspace/Workspace.tsx && git commit -m "feat: Workspace canvas with grid drag/resize"
```

---

### Task 12: Wire the Chart tab to the Workspace; remove old dashboard

**Files:**
- Modify: `desktop/src/App.tsx`

**Interfaces:**
- Consumes: `Workspace`, `layout.ts` (`Dashboard`, `defaultDashboard`), `ChartProvider`.

- [ ] **Step 1: Add dashboard state** in App:
```tsx
import { defaultDashboard, type Dashboard, type Workspace as WS } from "./workspace/layout";
import { Workspace } from "./workspace/Workspace";
const [dashboard, setDashboard] = createSignal<Dashboard>(defaultDashboard());
const [paletteOpen, setPaletteOpen] = createSignal(false);
const activeWs = () => dashboard().workspaces.find((w) => w.id === dashboard().active)!;
const updateWs = (ws: WS) =>
  setDashboard({ ...dashboard(), workspaces: dashboard().workspaces.map((w) => (w.id === ws.id ? ws : w)) });
```

- [ ] **Step 2: Replace the Chart-tab content** — the block currently rendered when `tab() === "chart"` (the `<div classList={{ hidden: tab() !== "chart" }}>` wrapping the three-panel dashboard) becomes:
```tsx
<div classList={{ hidden: tab() !== "chart" }}>
  <Show when={chart()} fallback={<p class="p-6 text-faint">No chart yet — File → New.</p>}>
    <Workspace workspace={activeWs()} onChange={updateWs} paletteOpen={paletteOpen()} />
  </Show>
</div>
```
Add a palette toggle button to the tab bar: `<button onClick={() => setPaletteOpen(!paletteOpen())}>🧰</button>`.

- [ ] **Step 3: Delete dead code** — remove the now-unused inline dashboard JSX (the three-varga `<For each={panelVargas()}>` block, the info `<section>`, and the inline `<DashaPanel>` usage) and the App-level signals that only fed it (`panelVargas, panelLagna, panelChalit, panelMixed, mixedPanel/Base/Sub, lagnaMenu, infoVarga`, and their helpers) — these now live inside the cards. Keep `chart, castBirth, style, ayanamsa, node, vargaMethods(+Names), nakshatras, dashaList, sheet* , picker*` (still used by context / sheet / TP). Keep `DashaPanel`? No — it's superseded by `DashaCard`; delete `DashaPanel` from App (TithiPraveshaView uses its own `<DashaPanel>` — update TP to import/use `DashaCard` OR keep a thin `DashaPanel` used only by TP; simplest: leave `DashaPanel` in App for TP, and note in comments it is TP-only. Choose leave-for-TP to avoid touching TP now.)

- [ ] **Step 4: Verify parity** — `bunx tsc --noEmit` clean; `bun run build`; launch dev: Chart tab shows the three charts (D1/D9/D10), positions, and dasha as before, now inside draggable cards; drag a header to move, drag the corner to resize, ✕ removes, 🧰 opens the palette and "+ Chart" adds a card. TP tab unchanged.

- [ ] **Step 5: Commit**
```bash
git add desktop/src/App.tsx && git commit -m "feat: render Chart tab as a Workspace canvas; remove old inline dashboard"
```

---

### Task 13: Workspace switcher (Chart 1/2/3) + reset

**Files:**
- Modify: `desktop/src/App.tsx`

- [ ] **Step 1: Replace the "Chart" tab label with a dropdown** — in the tab bar, when the Chart tab is active, render a `<select>` bound to `dashboard().active`:
```tsx
<select class={SELECT} value={dashboard().active}
  onChange={(e) => setDashboard({ ...dashboard(), active: e.currentTarget.value })}>
  <For each={dashboard().workspaces}>{(w) => <option value={w.id}>{w.name}</option>}</For>
</select>
```
(Keep it inside the "Chart" tab button area; clicking the tab selects Chart mode, the dropdown picks the workspace.)

- [ ] **Step 2: Add "reset layout"** — a small button near the palette toggle:
```tsx
<button title="Reset this layout" onClick={() => {
  const def = defaultDashboard().workspaces.find((w) => w.id === dashboard().active)!;
  updateWs(def);
}}>⟲</button>
```

- [ ] **Step 3: Verify** — switching the dropdown swaps layouts (Chart 2 = dasha-focused, Chart 3 = minimal); each is independently editable; reset restores the default for the current workspace.

- [ ] **Step 4: Commit**
```bash
git add desktop/src/App.tsx && git commit -m "feat: Chart 1/2/3 workspace switcher and reset"
```

---

### Task 14: Persistence (save/load workspaces in settings.json)

**Files:**
- Modify: `desktop/src-tauri/src/lib.rs` (widen `AppSettings`)
- Modify: `desktop/src/App.tsx` (include/read `workspaces` in save/load; debounced save)

**Interfaces:**
- Consumes: `parseDashboard`, existing `save_settings`/`load_settings` commands.

- [ ] **Step 1: Widen `AppSettings`** — add `#[serde(default)] workspaces: Option<serde_json::Value>` to the `AppSettings` struct. Ensure `serde_json` is a dep of `desktop` (it is). `save_settings`/`load_settings` already pass the whole struct, so no command signature change.

- [ ] **Step 2: Save on change** — in App, after `save_settings`'s payload, add `workspaces: dashboard()`; and add a debounced effect:
```tsx
let saveTimer: number | undefined;
createEffect(() => {
  dashboard(); // track
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => saveSettings(), 400) as unknown as number;
});
```
Extend `saveSettings()`'s invoked object with `workspaces: dashboard()`.

- [ ] **Step 3: Load on startup** — where `load_settings` is consumed, after applying style/ayanamsa/etc., add:
```tsx
setDashboard(parseDashboard(s.workspaces));
```
(Import `parseDashboard` from `./workspace/layout`; type the settings response's `workspaces` as `unknown`.)

- [ ] **Step 4: Verify** — arrange a layout, move/resize/add cards, quit and relaunch dev: the layout and card configs persist; a fresh install (delete `settings.json`) falls back to defaults.

- [ ] **Step 5: Run full checks + commit**
```bash
cd desktop && bunx tsc --noEmit && bun run build && bun run test
cd .. && source "$HOME/.cargo/env" && cargo build -p desktop 2>&1 | grep -E "error|Finished"
git add desktop/src/App.tsx desktop/src-tauri/src/lib.rs && git commit -m "feat: persist customizable workspaces in settings.json"
```

---

### Task 15: Final review, full suite, docs

**Files:**
- Modify: memory / spec status as needed.

- [ ] **Step 1: Full verification** — `cd desktop && bunx tsc --noEmit && bun run build && bun run test`; `cargo test` at repo root (all green); manual smoke test of all three workspaces, palette add/remove, drag/resize, persistence, and that the Tithi Pravesha tab is unaffected.

- [ ] **Step 2: Confirm App.tsx shrank** — it should now be a thin shell (tab bar, providers, sheet/picker modals, TP tab) with cards/workspace logic in their own files.

- [ ] **Step 3: Commit any cleanup** and push.
```bash
git add -A && git commit -m "chore: customizable dashboard cleanup" && git push origin main
```

---

## Notes for the implementer

- The card extraction tasks (5–8) move **working** code out of `App.tsx`. Before deleting the source block, diff the rendered card against the old panel to confirm parity — same controls, same behavior.
- `ChartCard` is the largest extraction (sub-division modal + lagna transit popover). Keep those interactions **inside** the card so each card is self-contained; the modal/popover can render via a Solid `<Portal>` if z-index/overflow fights the grid.
- Grid math is intentionally simple (integer cell deltas, no collision reflow). Overlaps are allowed; the user arranges by eye. Do not add a collision engine.
- If `noUnusedLocals` rejects a not-yet-wired component in Tasks 5–8, prefer landing its consumer in the same PR ordering; otherwise a bare `export` with no local use is fine (exports aren't "unused locals").
