/** The base grid the default layouts and card sizes are authored in. */
export const COLS = 12;
export const ROW_H = 80;
export const GAP = 12;
/** The cell width the UI was designed at (COLS across a laptop canvas). Row
 * height is a fixed ROW_H, so holding cell width near this keeps every card's
 * aspect ratio the same on every monitor. */
export const TARGET_CELL = 123;
/** Ceiling on the column count, so an enormous canvas doesn't shred the grid
 * into cells too fine to aim at while dragging. */
export const MAX_COLS = 32;

export type CardType =
  | "chart"
  | "dasha"
  | "positions"
  | "birth"
  | "aspects"
  | "deities"
  | "ashtakavarga"
  | "transits"
  | "transitChart"
  | "rectify"
  | "node"
  | "shadbala"
  | "details"
  | "chakras"
  | "yogas"
  | "pushkara";
export type Card = {
  id: string;
  type: CardType;
  x: number;
  y: number;
  w: number;
  h: number;
  config: Record<string, unknown>;
};
/** `cols` is the column count this arrangement was last laid out at. A canvas
 * of a different width re-packs the cards (see [`reflow`]) rather than
 * stretching them, so a layout moves between monitors without distorting. */
export type Workspace = { id: string; name: string; cards: Card[]; cols: number };
export type Dashboard = { workspaces: Workspace[]; active: string };

/** Columns for a canvas `width` px wide. Cells stay ~TARGET_CELL, so a wider
 * screen fits MORE cards at their designed size instead of stretching the same
 * cards — the whole point on an ultrawide. */
export const colsFor = (width: number): number => Math.min(MAX_COLS, Math.max(COLS, Math.round(width / TARGET_CELL)));

const TYPES: CardType[] = [
  "chart",
  "dasha",
  "positions",
  "birth",
  "aspects",
  "deities",
  "ashtakavarga",
  "transits",
  "transitChart",
  "rectify",
  "node",
  "shadbala",
  "details",
  "chakras",
  "yogas",
  "pushkara",
];

export const MIN_SIZE: Record<CardType, { w: number; h: number }> = {
  chart: { w: 4, h: 5 },
  dasha: { w: 3, h: 5 },
  positions: { w: 4, h: 4 },
  birth: { w: 3, h: 3 },
  aspects: { w: 6, h: 4 },
  deities: { w: 5, h: 4 },
  ashtakavarga: { w: 5, h: 4 },
  transits: { w: 4, h: 5 },
  transitChart: { w: 4, h: 5 },
  rectify: { w: 4, h: 2 },
  node: { w: 4, h: 2 },
  shadbala: { w: 6, h: 5 },
  details: { w: 6, h: 4 },
  chakras: { w: 4, h: 5 },
  yogas: { w: 4, h: 4 },
  pushkara: { w: 5, h: 5 },
};
export const DEFAULT_SIZE: Record<CardType, { w: number; h: number }> = {
  chart: { w: 4, h: 7 },
  dasha: { w: 4, h: 8 },
  positions: { w: 6, h: 6 },
  birth: { w: 4, h: 4 },
  aspects: { w: 8, h: 6 },
  deities: { w: 7, h: 6 },
  ashtakavarga: { w: 7, h: 5 },
  transits: { w: 6, h: 7 },
  transitChart: { w: 5, h: 6 },
  rectify: { w: 6, h: 2 },
  node: { w: 5, h: 2 },
  shadbala: { w: 7, h: 9 },
  details: { w: 10, h: 5 },
  chakras: { w: 6, h: 9 },
  yogas: { w: 6, h: 8 },
  pushkara: { w: 7, h: 8 },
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

// Applies a drag delta (in whole grid cells) to a card, measured from the
// card's geometry at the moment the drag started. The caller must pass the
// ORIGINAL card and the cumulative delta since press — never re-anchor per
// pointermove, or sub-cell remainders round to 0 every event and nothing moves.
export const applyDrag = (orig: Card, mode: "move" | "resize", dCols: number, dRows: number, cols = COLS): Card => {
  if (mode === "move") return clampCard({ ...orig, x: orig.x + dCols, y: orig.y + dRows }, cols);
  const min = MIN_SIZE[orig.type];
  return clampCard({ ...orig, w: Math.max(min.w, orig.w + dCols), h: Math.max(min.h, orig.h + dRows) }, cols);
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

// Re-pack cards into a `cols`-wide grid, keeping every card's SIZE and the
// reading order (top-left to bottom-right) but choosing fresh positions. Used
// when a layout arranged at one column count is opened at another — i.e. on a
// different monitor. Widening the grid pulls wrapped cards up onto earlier
// rows; narrowing it pushes them down. Order-preserving, so moving a layout to
// a wide screen and back leaves the cards in the sequence they started in.
export const reflow = (cards: Card[], cols: number): Card[] => {
  const placed: Card[] = [];
  for (const c of [...cards].sort((a, b) => a.y - b.y || a.x - b.x)) {
    const w = Math.min(cols, Math.max(1, c.w));
    const h = Math.max(1, c.h);
    placed.push({ ...c, ...nextFreeSlot(placed, w, h, cols), w, h });
  }
  // Restore the caller's array order; only the geometry changes.
  return cards.map((c) => placed.find((p) => p.id === c.id)!);
};

// Default cards use STABLE ids (not uid()) so defaultDashboard() is
// deterministic — two calls are deep-equal, which the fallback/round-trip
// tests rely on. uid() is only for cards the user adds at runtime.
const chart = (id: string, x: number, y: number, varga: string): Card => ({
  id,
  type: "chart",
  x,
  y,
  ...DEFAULT_SIZE.chart,
  config: { varga, chalit: false },
});

/** The layout without chart cards' lagna rotations. A rotation is a
 * longitude in one chart, meaningless for any other, so it is cleared when a
 * new chart is cast and never saved. The key is removed, not nulled, so a
 * cleared card equals one that was never rotated. Returns `d` itself if no
 * card carries the key. */
export const clearRotations = (d: Dashboard): Dashboard => {
  const rotated = (c: Card) => c.type === "chart" && "lagna" in c.config;
  if (!d.workspaces.some((ws) => ws.cards.some(rotated))) return d;
  return {
    ...d,
    workspaces: d.workspaces.map((ws) => ({
      ...ws,
      cards: ws.cards.map((c) => {
        if (!rotated(c)) return c;
        const { lagna: _lagna, ...config } = c.config;
        return { ...c, config };
      }),
    })),
  };
};

/** What JHora's calculation presets (Restore Default and the author's
 * recommended options) do to the dasha options, on every dasha card:
 * nakshatra dashas start from the Janma tara (the Moon) with the standard
 * seed, the default antardasa order and no antizodiacal reckoning; rasi
 * dashas drop any hand-set strengths; Moola and Naisargika take their
 * defaults. Tara dasa takes Pt Rath's definition with its defaults (Default)
 * or Parasara's, its other settings kept (the author's). Divisional charts and
 * Chara's seed are kept, as in JHora. */
export const jhoraDashaPresets = (d: Dashboard, taraParasara = false): Dashboard => ({
  ...d,
  workspaces: d.workspaces.map((w) => ({
    ...w,
    cards: w.cards.map((c) => {
      if (c.type !== "dasha") return c;
      const {
        startingPoint: _s,
        seed: _seed,
        antarOrder: _a,
        antizodiacal: _z,
        rasiOverrides: _r,
        grahaOptions,
        ...config
      } = c.config;
      if (!taraParasara) return { ...c, config };
      const g = (grahaOptions ?? {}) as Record<string, unknown>;
      const tara = Object.fromEntries(
        ["taraNakshatraDirection", "taraSesham"].filter((k) => k in g).map((k) => [k, g[k]]),
      );
      return { ...c, config: { ...config, grahaOptions: { ...tara, taraDefinition: "parasara" } } };
    }),
  })),
});

export const defaultDashboard = (): Dashboard => ({
  active: "chart1",
  workspaces: [
    {
      id: "chart1",
      name: "Chart 1",
      cols: COLS,
      cards: [
        chart("w1-d1", 0, 0, "D1"),
        chart("w1-d9", 4, 0, "D9"),
        chart("w1-d10", 8, 0, "D10"),
        {
          id: "w1-pos",
          type: "positions",
          x: 0,
          y: DEFAULT_SIZE.chart.h,
          ...DEFAULT_SIZE.positions,
          config: { varga: "D1" },
        },
        { id: "w1-dasha", type: "dasha", x: 6, y: DEFAULT_SIZE.chart.h, ...DEFAULT_SIZE.dasha, config: {} },
      ],
    },
    {
      id: "chart2",
      name: "Chart 2",
      cols: COLS,
      cards: [
        { id: "w2-dasha", type: "dasha", x: 0, y: 0, ...DEFAULT_SIZE.dasha, config: {} },
        chart("w2-d1", 4, 0, "D1"),
        { id: "w2-pos", type: "positions", x: 8, y: 0, w: 4, h: 6, config: { varga: "D1" } },
      ],
    },
    {
      id: "chart3",
      name: "Chart 3",
      cols: COLS,
      cards: [
        { id: "w3-birth", type: "birth", x: 0, y: 0, ...DEFAULT_SIZE.birth, config: {} },
        chart("w3-d1", 0, 4, "D1"),
        { id: "w3-pos", type: "positions", x: 4, y: 4, ...DEFAULT_SIZE.positions, config: { varga: "D1" } },
      ],
    },
  ],
});

/** An annual-chart tab's own layout: the annual chart's D1/D9/D10, its
 * positions, and the dasha (consolidated into the year). Kept apart from the
 * natal dashboard so arranging one never disturbs the other. */
const annualDashboard = (prefix: string, name: string): Dashboard => ({
  active: `${prefix}1`,
  workspaces: [
    {
      id: `${prefix}1`,
      name,
      cols: COLS,
      cards: [
        chart(`${prefix}-d1`, 0, 0, "D1"),
        chart(`${prefix}-d9`, 4, 0, "D9"),
        chart(`${prefix}-d10`, 8, 0, "D10"),
        {
          id: `${prefix}-pos`,
          type: "positions",
          x: 0,
          y: DEFAULT_SIZE.chart.h,
          ...DEFAULT_SIZE.positions,
          config: { varga: "D1" },
        },
        { id: `${prefix}-dasha`, type: "dasha", x: 6, y: DEFAULT_SIZE.chart.h, ...DEFAULT_SIZE.dasha, config: {} },
      ],
    },
  ],
});
export const defaultTpDashboard = (): Dashboard => annualDashboard("tp", "Tithi Pravesha");
export const defaultTajakaDashboard = (): Dashboard => annualDashboard("tj", "Tajaka");
/** The Progressions tab: the progressed D1/D9/D10 and positions. */
export const defaultMiscDashboard = (): Dashboard => ({
  active: "pg1",
  workspaces: [
    {
      id: "pg1",
      name: "Progression",
      cols: COLS,
      cards: [
        chart("pg-d1", 0, 0, "D1"),
        chart("pg-d9", 4, 0, "D9"),
        chart("pg-d10", 8, 0, "D10"),
        { id: "pg-pos", type: "positions", x: 0, y: DEFAULT_SIZE.chart.h, w: 12, h: 6, config: { varga: "D1" } },
      ],
    },
  ],
});

/** The most chart workspaces a user can keep. */
export const MAX_WORKSPACES = 10;

/** A new workspace with the standard Chart layout (D1/D9/D10, positions,
 * dasha) and fresh card ids, named after the first free "Chart N". */
export const newWorkspace = (d: Dashboard): Workspace => {
  const names = new Set(d.workspaces.map((w) => w.name));
  let n = d.workspaces.length + 1;
  while (names.has(`Chart ${n}`)) n++;
  const template = defaultDashboard().workspaces[0];
  return {
    id: `ws-${uid()}`,
    name: `Chart ${n}`,
    cols: template.cols,
    cards: template.cards.map((c) => ({ ...c, id: uid(), config: { ...c.config } })),
  };
};

const isCard = (v: any): v is Card =>
  v &&
  TYPES.includes(v.type) &&
  ["x", "y", "w", "h"].every((k) => typeof v[k] === "number") &&
  typeof v.id === "string" &&
  typeof v.config === "object";

/** Validate a persisted dashboard, falling back to `fallback()` (the natal
 * defaults unless told otherwise) when it is missing or malformed. */
export const parseDashboard = (raw: unknown, fallback: () => Dashboard = defaultDashboard): Dashboard => {
  const d = raw as any;
  if (!d || !Array.isArray(d.workspaces) || typeof d.active !== "string") return fallback();
  try {
    const workspaces: Workspace[] = d.workspaces.map((w: any) => ({
      id: String(w.id),
      name: String(w.name),
      // Layouts saved before responsive columns have no `cols`; they were all
      // arranged in the 12-column base, so that's the honest default.
      cols: typeof w.cols === "number" && w.cols >= COLS ? Math.min(MAX_COLS, Math.round(w.cols)) : COLS,
      cards: (Array.isArray(w.cards) ? w.cards : []).filter(isCard).map((c: Card) => ({
        id: c.id,
        type: c.type,
        x: c.x,
        y: c.y,
        w: c.w,
        h: c.h,
        config: c.config ?? {},
      })),
    }));
    if (workspaces.length === 0) return fallback();
    const active = workspaces.some((w) => w.id === d.active) ? d.active : workspaces[0].id;
    return { workspaces, active };
  } catch {
    return fallback();
  }
};
