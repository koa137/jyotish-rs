# Customizable Dashboard — Design

Date: 2026-07-09
Status: Approved (design); implementation plan pending

## Overview

Replace the fixed Chart-tab layout with a **customizable, card-based canvas**.
The user opens a right-side palette, drags component cards (Chart, Dasha,
Positions, Birth) onto a grid canvas, and moves/resizes them with snapping and
visual cues. The current single Chart page becomes **three switchable workspaces**
(Chart 1 / Chart 2 / Chart 3), each a saved layout of the same active birth chart.

This also breaks up the 1619-line `App.tsx` monolith into focused component
files — a needed refactor that this feature forces in a clean direction.

### Goals

- A drag/resize **grid canvas** with controlled freedom (snapping, not pixel-free).
- A **right-side palette** to add cards; cards are movable/resizable/removable.
- **Three workspaces** (Chart 1/2/3) selectable from a dropdown, each with its own
  layout, all viewing the **one** active birth chart.
- Cards extracted into **self-contained component files**, driven by a shared
  chart context + their own persisted config.
- Layouts **persist globally** across restarts.

### Non-goals (v1)

- Per-card independent birth data / synastry (one active chart per workspace).
- Ashtakavarga / Shadbala cards (added later as new card types, same framework).
- Tithi Pravesha becoming a card/workspace (stays its own tab for now).
- Free-form pixel positioning or collision-reflow physics (grid snapping only).
- Inline birth-data *entry* on the canvas (stays the existing modal sheet).

## Key decisions (from brainstorming)

1. **One active chart per workspace.** Birth data is workspace/app level; every
   card is a configured lens on the single cast chart.
2. **Chart 1/2/3 = three layouts of one shared chart.** Enter birth once; the
   dropdown re-arranges which cards/views show. Changing the birth updates all.
3. **Global, persistent layouts.** The three layouts are app-wide presets applied
   to whatever chart is loaded; saved with settings.
4. **Four v1 card types:** Chart, Dasha, Positions, Birth-detail.

## Architecture

### Layout engine — custom, Solid-native, CSS grid (zero new deps)

Solid has no mature grid-layout library, and only *controlled* freedom is wanted,
so the engine is built directly:

- Layout is plain Solid signals: a list of cards, each with grid coords
  `{x, y, w, h}` in columns/rows.
- Rendered onto a **CSS grid** (12 columns × auto rows; row height a fixed unit).
- **Move:** drag a card's header; pointer deltas convert to grid cells and snap.
- **Resize:** a bottom-right handle; snaps to cell increments; per-type min size.
- **Add:** drag a palette item onto the canvas, or click to drop into the next
  free slot (`nextFreeSlot`).
- **Visual cues:** grid lines / a translucent placeholder shown only during a
  drag or resize, indicating where the card will land.
- No collision engine: overlapping is allowed but the placeholder + snapping make
  arrangement easy. (If richer snapping/collision is ever needed, `interact.js`
  is a drop-in escape hatch — not planned.)

Layout math lives in pure functions (`snapToGrid`, `nextFreeSlot`, layout
(de)serialize) so it is unit-testable independent of the DOM.

### File / component structure

Break up `App.tsx` (~1619 lines) into:

```
src/
  App.tsx                      thin shell: tab bar, providers, modals wiring
  chart/
    ChartContext.tsx           active chart + settings context + useChart()
  workspace/
    Workspace.tsx              the canvas: grid, drag/resize, palette host
    GridCard.tsx               card chrome (header/drag, resize, remove) + type dispatch
    Palette.tsx                right-side component drawer
    layout.ts                  layout types, pure grid math, (de)serialize, defaults
  cards/
    ChartCard.tsx              divisional wheel + its controls
    DashaCard.tsx              today's DashaPanel
    PositionsCard.tsx          positions table
    BirthCard.tsx              birth summary + edit trigger
  components/
    DmsInput.tsx
    BirthSheet.tsx             the existing birth-data modal (extracted)
    (other modals as needed)
  lib/
    types.ts                   shared TS types (ChartResponse, VargaChart, …)
    format.ts                  dms(), fmtDate(), isActive(), etc.
```

Each card is a component taking `(config, onConfigChange)` plus the shared context
via `useChart()`. Cards are reusable across all three workspaces and testable in
isolation. `TithiPraveshaView` stays as-is (its own tab), later refactorable to
reuse `ChartCard`/`DashaCard`.

### Data flow — ChartContext

App-global state that cards consume moves into a Solid `createContext`, provided
once at the App root:

- `chart: ChartResponse | null`, `castBirth: BirthPayload | null`
- `style`, `ayanamsa`, `node`, `vargaMethods`, `vargaMethodNames`
- `nakshatras`, `dashaList`
- helpers: `vargaByCode`, `vargaMethodCustom`, `vargaMethodLabel`, `setError`, …

Cards read via `useChart()`; they never prop-drill. Each card owns only its
type-specific **config** (persisted in the layout), e.g. a Chart card's
`{varga, style, chalit, mixed, lagnaOverride}`.

### Layout data model

```ts
type CardType = "chart" | "dasha" | "positions" | "birth";

type Card = {
  id: string;                        // stable uuid
  type: CardType;
  x: number; y: number;              // grid cell of top-left
  w: number; h: number;              // width/height in cells
  config: Record<string, unknown>;   // type-specific; see card specs
};

type Workspace = {
  id: "chart1" | "chart2" | "chart3";
  name: string;
  cards: Card[];
};

type DashboardState = { workspaces: Workspace[]; active: Workspace["id"] };
```

### Persistence

The three workspaces (layout + every card's config) serialize to one JSON blob
stored with the existing settings (which already persist style / ayanamsa / node /
vargaMethods). Global; loaded on startup; **saved debounced** on any layout or
card-config change. Implementation: widen the *existing* settings persistence —
the same store already used for style / ayanamsa / vargaMethods — to include a
`workspaces` field, mirroring how those settings load on startup and save on
change. (The exact call site is confirmed during planning by following the
current settings save/load path.) No per-chart storage.

### Workspace UI

- **Tab bar:** `[ Chart ▾ ]  [ Tithi Pravesha ]`. The Chart tab carries a dropdown
  to pick the active workspace (Chart 1/2/3). TP is a separate tab (unchanged).
- **Right palette:** a toolbox button toggles a right drawer listing the four card
  types. Drag a type onto the canvas to add it (or click → next free slot).
- **Card chrome:** header = drag handle + title + ✕ (remove); bottom-right =
  resize handle. The card's own controls live inside it. Cards are always
  draggable via their header (no separate edit mode).
- **Reset:** each workspace has "reset to default layout."

### Default layouts

- **Chart 1** — today's exact layout: three Chart cards (D1, D9, D10) + a
  Positions card + a Dasha card. Nothing is lost on migration.
- **Chart 2** — a dasha-focused preset (e.g. Dasha card + D1 Chart + Positions).
- **Chart 3** — a minimal preset (D1 Chart + Positions) to build on.

Defaults are code-defined; a workspace with no saved layout falls back to them.

## Card specs

- **ChartCard** — `config: {varga, style?, chalit, mixed?: {base,sub}, lagnaOverride?}`.
  Renders the `VedicChart` wheel + the existing controls (varga dropdown incl.
  "＋ Sub-division…", Rasi/Chalit toggle, method badge, right-click lagna rotation
  & transit). Wraps today's chart-panel logic.
- **DashaCard** — `config: {system, startingPoint, varga, seed, backward, annual?}`.
  The existing `DashaPanel` (system selector, ⚙ options, drill-down).
- **PositionsCard** — `config: {varga}`. The positions table (varga selector,
  grahas + lagna row with nakshatra/pada).
- **BirthCard** — `config: {}`. Birth summary line; "Edit" opens the existing
  birth sheet; also shows ayanamsa/ephemeris line.

## Testing

- **Pure layout math** (`layout.ts`): unit tests for `snapToGrid`, `nextFreeSlot`,
  and layout (de)serialize round-trip (including defaults).
- **Cards**: light coverage; primarily visual. Type-check + build must stay green.
- **No backend logic changes** — only the settings blob widens to carry
  `workspaces`; a round-trip test of settings (de)serialization if the backend is
  involved.

## Future extensibility

- New card types (Ashtakavarga, Shadbala, transits) register in one place
  (card-type registry: type → component + default size + palette label) so adding
  a card is a small, local change.
- Tithi Pravesha can later become a workspace or reuse `ChartCard`/`DashaCard`.

## Open questions

None blocking. Minor polish to settle during implementation: exact grid column
count (proposed 12) and default row height; whether the palette also offers a
"duplicate card" affordance (nice-to-have, deferred).
