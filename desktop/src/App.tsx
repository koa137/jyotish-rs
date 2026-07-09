import { createSignal, createEffect, on, onMount, Show, For } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { VedicChart, type VedicChartProps } from "vedic-astrology-chart-solid";
import "vedic-astrology-chart-solid/styles";
import "./App.css";

type PlanetDto = { position: number; isRetrograde: boolean };

type VargaGrahaRow = {
  graha: string;
  rashi: string;
  degreeInSign: number;
  retrograde: boolean;
  nakshatra: string;
  pada: number;
};

type VargaLagna = {
  rashi: string;
  degreeInSign: number;
  nakshatra: string;
  pada: number;
};

type VargaChart = {
  code: string;
  name: string;
  divisions: number;
  planets: Record<string, PlanetDto>;
  ascendant: number;
  grahas: VargaGrahaRow[];
  lagna: VargaLagna;
};

type DashaSpan = {
  lord: string;
  spanStart: number;
  spanEnd: number;
  startJd: number;
  endJd: number;
};

/** The birth payload sent to the backend (also reused for dasha drill-down). */
type BirthPayload = {
  year: number;
  month: number;
  day: number;
  hour: number;
  minute: number;
  second: number;
  timezone: string;
  latitude: number;
  longitude: number;
  ayanamsa: string;
  node: string;
  varga_methods: Record<string, number>;
};

type ChartResponse = {
  ayanamsa: number;
  ayanamsaName: string;
  ephemeris: string;
  vargas: VargaChart[];
  dashas: DashaSpan[];
  jdUt: number;
};

type City = {
  label: string;
  name: string;
  region: string;
  country: string;
  latitude: number;
  longitude: number;
  timezone: string;
};

type Style = "north" | "south";

type SavedChart = {
  id: string;
  name: string;
  place: string;
  date: string;
  time: string;
  timezone: string;
  latitude: number;
  longitude: number;
};

// --- formatting helpers ------------------------------------------------------

function jdToDate(jd: number): Date {
  return new Date((jd - 2440587.5) * 86400000);
}

function fmtDate(jd: number): string {
  return jdToDate(jd).toLocaleDateString(undefined, {
    year: "numeric",
    month: "short",
    day: "numeric",
  });
}

function isActive(startJd: number, endJd: number): boolean {
  const now = Date.now();
  return now >= jdToDate(startJd).getTime() && now < jdToDate(endJd).getTime();
}

/** Format degrees-within-sign as D°MM′SS″, truncating (not rounding) each
 * component — matching how Vedic software shows "completed" degrees. */
function dms(deg: number): string {
  const x = ((deg % 30) + 30) % 30;
  const d = Math.floor(x);
  const mFull = (x - d) * 60;
  const m = Math.floor(mFull);
  const s = Math.floor((mFull - m) * 60);
  return `${d}°${String(m).padStart(2, "0")}′${String(s).padStart(2, "0")}″`;
}

/** Vimshottari level names, deepest last. A node at level `i` can be drilled
 * into while `i < DASHA_LEVELS.length - 1`. */
const DASHA_LEVELS = ["Maha", "Antar", "Pratyantar", "Sookshma", "Prana", "Deha"];

// Shared Tailwind class strings for the repeated form controls.
const CONTROL =
  "text-fg bg-panel-2 border border-line-strong rounded-lg focus:outline-none focus:border-accent focus:ring-2 focus:ring-accent-soft";
const INPUT = `w-full text-[0.9rem] px-2.5 py-2 ${CONTROL}`;
const SELECT = `text-[0.85rem] px-2.5 py-1.5 cursor-pointer ${CONTROL}`;
const BTN_PRIMARY =
  "px-4 py-2 text-[0.9rem] font-semibold text-white bg-accent rounded-[9px] cursor-pointer disabled:opacity-60 disabled:cursor-default";
const BTN_SECONDARY =
  "px-4 py-2 text-[0.9rem] font-semibold text-fg bg-panel-2 border border-line-strong rounded-[9px] cursor-pointer";
const FIELD_LABEL =
  "block text-[0.72rem] font-semibold uppercase tracking-[0.04em] text-faint mb-[0.3rem]";
const PANEL = "bg-panel border border-line rounded-panel shadow-[var(--shadow)]";

/** Decimal degrees → {deg, min, sec, hemisphere} for a latitude/longitude axis. */
function dmsParts(dec: number, axis: "lat" | "lon") {
  const hemi = dec < 0 ? (axis === "lat" ? "S" : "W") : axis === "lat" ? "N" : "E";
  const total = Math.round(Math.abs(dec || 0) * 3600);
  return {
    deg: Math.floor(total / 3600),
    min: Math.floor((total % 3600) / 60),
    sec: total % 60,
    hemi,
  };
}
function fromDms(deg: number, min: number, sec: number, hemi: string): number {
  const v = Math.abs(deg) + min / 60 + sec / 3600;
  return hemi === "S" || hemi === "W" ? -v : v;
}

/** DMS coordinate entry (deg ° min ′ sec ″ hemisphere), matching JHora's atlas
 * format, bound to a decimal-degrees signal so places can be replicated exactly. */
function DmsInput(props: { value: number; axis: "lat" | "lon"; onChange: (v: number) => void }) {
  const p = () => dmsParts(props.value, props.axis);
  const set = (patch: Partial<ReturnType<typeof dmsParts>>) => {
    const c = { ...p(), ...patch };
    props.onChange(fromDms(c.deg, c.min, c.sec, c.hemi));
  };
  const box = `w-12 text-center text-[0.9rem] px-1 py-2 ${CONTROL}`;
  return (
    <div class="flex items-center gap-1">
      <input class={box} type="number" value={p().deg} onInput={(e) => set({ deg: parseInt(e.currentTarget.value) || 0 })} />
      <span class="text-faint">°</span>
      <input class={box} type="number" value={p().min} onInput={(e) => set({ min: parseInt(e.currentTarget.value) || 0 })} />
      <span class="text-faint">′</span>
      <input class={box} type="number" value={p().sec} onInput={(e) => set({ sec: parseInt(e.currentTarget.value) || 0 })} />
      <span class="text-faint">″</span>
      <select class={`${box} w-14`} value={p().hemi} onChange={(e) => set({ hemi: e.currentTarget.value })}>
        <option>{props.axis === "lat" ? "N" : "E"}</option>
        <option>{props.axis === "lat" ? "S" : "W"}</option>
      </select>
    </div>
  );
}

/** A recursive dasha row that lazily fetches its sub-periods on expand. */
/** When the (divisional) lagna changes sign around the birth moment. */
type LagnaTransit = {
  varga: string;
  currentSign: string;
  prevSign: string;
  nextSign: string;
  minutesBefore: number;
  minutesAfter: number;
};

/** Nakshatra-dasha options (JHora-style): which body seeds the dasha, in which
 * divisional chart, from which seed nakshatra, and antizodiacal reckoning. */
type DashaOpts = {
  startingPoint: string;
  varga: string;
  seed: string;
  backward: boolean;
  annualDays: number | null;
};

function DashaNode(props: {
  node: DashaSpan;
  level: number;
  birth: BirthPayload;
  dasha: string;
  opts: DashaOpts;
}) {
  const [open, setOpen] = createSignal(false);
  const [children, setChildren] = createSignal<DashaSpan[] | null>(null);
  const canExpand = () => props.level < DASHA_LEVELS.length - 1;

  async function toggle() {
    if (!canExpand()) return;
    if (children() === null) {
      const kids = await invoke<DashaSpan[]>("expand_dasha", {
        birth: props.birth,
        dasha: props.dasha,
        opts: props.opts,
        spanStart: props.node.spanStart,
        spanEnd: props.node.spanEnd,
        lord: props.node.lord,
      });
      setChildren(kids);
    }
    setOpen(!open());
  }

  const running = () => isActive(props.node.startJd, props.node.endJd);
  return (
    <li>
      <button
        class="flex w-full items-baseline gap-2 rounded-md py-[0.32rem] px-2 text-left text-fg hover:bg-panel-2"
        classList={{ "bg-accent-soft": running() }}
        style={{ "padding-left": `${0.4 + props.level * 0.85}rem` }}
        onClick={toggle}
      >
        <span class="w-3 shrink-0 text-[0.7rem] text-faint">
          {canExpand() ? (open() ? "▾" : "▸") : "·"}
        </span>
        <span class="min-w-[4.5rem] text-[0.85rem] font-semibold" classList={{ "text-accent": running() }}>
          {props.node.lord}
          <Show when={running()}>
            <span class="ml-1.5 text-[0.6rem] font-bold text-accent">● now</span>
          </Show>
        </span>
        <span class="flex-1 whitespace-nowrap text-right text-[0.76rem] text-muted tabular-nums">
          {fmtDate(props.node.startJd)} – {fmtDate(props.node.endJd)}
        </span>
      </button>
      <Show when={open() && children()}>
        <ul>
          <For each={children()!}>
            {(child) => (
              <DashaNode
                node={child}
                level={props.level + 1}
                birth={props.birth}
                dasha={props.dasha}
                opts={props.opts}
              />
            )}
          </For>
        </ul>
      </Show>
    </li>
  );
}

const STARTING_POINTS = [
  "Moon", "Lagna", "Sun", "Mars", "Mercury", "Jupiter", "Venus", "Saturn", "Rahu", "Ketu",
];

type DashaScheme = { name: string; condition: string; seed: string; backward: boolean };

/** The dasha panel: a dasha-type selector, JHora-style options (starting point,
 * divisional chart, seed, antizodiacal), and a drill-down tree — all computed
 * for `birth` (the natal chart or a Tithi Pravesha moment). */
function DashaPanel(props: {
  birth: BirthPayload;
  vargas: VargaChart[];
  dashaList: DashaScheme[];
  nakshatras: string[];
  /** For annual charts (TP): consolidate the whole cycle into this many days. */
  annualDays?: number | null;
}) {
  const forType = (name: string) => props.dashaList.find((d) => d.name === name);
  const initial = forType("Vimshottari");
  const [dashaType, setDashaType] = createSignal("Vimshottari");
  const [mahadashas, setMahadashas] = createSignal<DashaSpan[]>([]);
  const [start, setStart] = createSignal("Moon");
  const [varga, setVarga] = createSignal("D1");
  const [seed, setSeed] = createSignal(initial?.seed ?? "Ashwini");
  const [backward, setBackward] = createSignal(initial?.backward ?? false);
  const opts = (): DashaOpts => ({
    startingPoint: start(),
    varga: varga(),
    seed: seed(),
    backward: backward(),
    annualDays: props.annualDays ?? null,
  });
  const condition = () => forType(dashaType())?.condition ?? "";

  async function load() {
    try {
      setMahadashas(
        await invoke<DashaSpan[]>("get_dasha", {
          birth: props.birth,
          dasha: dashaType(),
          opts: opts(),
        }),
      );
    } catch {
      setMahadashas([]);
    }
  }
  function selectDasha(name: string) {
    setDashaType(name);
    const d = forType(name);
    if (d) {
      setSeed(d.seed);
      setBackward(d.backward);
    }
    load();
  }
  // Recompute when the chart (birth/TP moment) changes; also the initial load.
  createEffect(on(() => props.birth, () => load()));
  // If the scheme list arrives after mount, sync the seed for the current type.
  createEffect(
    on(
      () => props.dashaList.length,
      (len) => {
        if (len) {
          const d = forType(dashaType());
          if (d) {
            setSeed(d.seed);
            setBackward(d.backward);
          }
          load();
        }
      },
      { defer: true },
    ),
  );

  return (
    <section
      class={`min-w-[320px] flex-[1_1_340px] max-h-[620px] overflow-y-auto px-[1.1rem] pt-[1.1rem] pb-5 ${PANEL}`}
    >
      <div class="mb-3 flex flex-wrap items-center gap-2">
        <select class={`font-semibold ${SELECT}`} onChange={(e) => selectDasha(e.currentTarget.value)}>
          <For each={props.dashaList}>
            {(d) => (
              <option value={d.name} selected={d.name === dashaType()}>
                {d.name}
              </option>
            )}
          </For>
        </select>
        <span
          class="rounded-md bg-accent-soft px-2 py-1 text-[0.72rem] font-semibold text-accent"
          title="Divisional chart used for this dasha (change in options below)"
        >
          {varga()}
          {start() !== "Moon" ? ` · from ${start()}` : ""}
        </span>
        <span class="text-[0.7rem] text-faint">click to drill down</span>
      </div>
      <Show when={condition()}>
        <p class="mt-[-0.35rem] mb-[0.85rem] text-[0.78rem] leading-snug text-muted">{condition()}</p>
      </Show>

      <details class="mb-3">
        <summary class="cursor-pointer text-[0.72rem] font-semibold text-faint select-none">
          ⚙ Nakshatra dasha options
        </summary>
        <div class="mt-2 grid grid-cols-2 gap-2 rounded-lg border border-line bg-panel-2 p-2">
          <label class="flex flex-col gap-1">
            <span class="text-[0.68rem] text-faint">Starting point</span>
            <select class={`w-full ${SELECT}`} onChange={(e) => { setStart(e.currentTarget.value); load(); }}>
              <For each={STARTING_POINTS}>
                {(p) => (
                  <option value={p} selected={p === start()}>
                    {p === "Moon" ? "Moon (Janma)" : p}
                  </option>
                )}
              </For>
            </select>
          </label>
          <label class="flex flex-col gap-1">
            <span class="text-[0.68rem] text-faint">Divisional chart</span>
            <select class={`w-full ${SELECT}`} onChange={(e) => { setVarga(e.currentTarget.value); load(); }}>
              <For each={props.vargas}>
                {(o) => (
                  <option value={o.code} selected={o.code === varga()}>
                    {o.code} · {o.name}
                  </option>
                )}
              </For>
            </select>
          </label>
          <label class="flex flex-col gap-1">
            <span class="text-[0.68rem] text-faint">Seed nakshatra</span>
            <select class={`w-full ${SELECT}`} onChange={(e) => { setSeed(e.currentTarget.value); load(); }}>
              <For each={props.nakshatras}>
                {(n) => (
                  <option value={n} selected={n === seed()}>
                    {n}
                  </option>
                )}
              </For>
            </select>
          </label>
          <label class="flex items-center gap-2 self-end pb-1.5">
            <input
              type="checkbox"
              checked={backward()}
              onChange={(e) => { setBackward(e.currentTarget.checked); load(); }}
            />
            <span class="text-[0.72rem] text-muted">Antizodiacal</span>
          </label>
        </div>
      </details>
      <ul>
        <For each={mahadashas()}>
          {(m) => (
            <DashaNode node={m} level={0} birth={props.birth} dasha={dashaType()} opts={opts()} />
          )}
        </For>
      </ul>
    </section>
  );
}

/** A custom sub-divisional (mixed) chart: the `sub` varga of the `base` varga. */
type MixedSpec = { base: string; sub: string; chart: VargaChart };

/** The Tithi Pravesha annual chart returned by the backend. */
type TithiPravesha = {
  year: number;
  moment: string;
  parts: { year: number; month: number; day: number; hour: number; minute: number; second: number };
  yearLengthDays: number;
  natalTithi: string;
  chart: ChartResponse;
};

/** Tithi Pravesha tab: a year form that casts the annual chart (the moment the
 * natal tithi recurs) and renders its divisional charts, positions, and the
 * Vimshottari dasha from that moment. Self-contained (its own panel state). */
function TithiPraveshaView(props: {
  birth: BirthPayload | null;
  style: Style;
  dashaList: DashaScheme[];
  nakshatras: string[];
  vargaMethodCustom: (code: string) => boolean;
  vargaMethodLabel: (code: string) => string;
  onError: (e: string) => void;
}) {
  // A birth payload representing the TP instant (same place/settings, TP date).
  const tpBirth = (t: TithiPravesha): BirthPayload => ({ ...props.birth!, ...t.parts });
  const [year, setYear] = createSignal(new Date().getFullYear());
  const [tp, setTp] = createSignal<TithiPravesha | null>(null);
  const [loading, setLoading] = createSignal(false);
  const [panelVargas, setPanelVargas] = createSignal<string[]>(["D1", "D9", "D10"]);
  const [panelChalit, setPanelChalit] = createSignal<boolean[]>([false, false, false]);
  const [panelMixed, setPanelMixed] = createSignal<(MixedSpec | null)[]>([null, null, null]);
  const [mixedPanel, setMixedPanel] = createSignal<number | null>(null);
  const [mixedBase, setMixedBase] = createSignal("D9");
  const [mixedSub, setMixedSub] = createSignal("D10");
  const [infoVarga, setInfoVarga] = createSignal("D1");

  const vargaByCode = (code: string) => tp()?.chart.vargas.find((v) => v.code === code);

  // Sub-divisional (mixed) chart for a TP panel — computed from the TP instant.
  async function generateMixed() {
    const panel = mixedPanel();
    const t = tp();
    if (panel === null || !t) return;
    try {
      const chart = await invoke<VargaChart>("mixed_chart", {
        birth: tpBirth(t),
        base: mixedBase(),
        sub: mixedSub(),
      });
      setPanelMixed(
        panelMixed().map((m, i) =>
          i === panel ? { base: mixedBase(), sub: mixedSub(), chart } : m,
        ),
      );
      setMixedPanel(null);
    } catch (err) {
      props.onError(String(err));
    }
  }

  // When the natal chart changes — a new cast, or a varga-method / ayanamsa
  // change (all re-cast, changing `birth`) — recompute the annual chart so it
  // stays in sync. (Tab switches don't change `birth`, so it survives those.)
  createEffect(on(() => props.birth, () => { if (tp()) calculate(); }, { defer: true }));

  async function calculate(e?: Event) {
    e?.preventDefault();
    if (!props.birth) return;
    setLoading(true);
    try {
      setTp(await invoke<TithiPravesha>("tithi_pravesha", { birth: props.birth, year: year() }));
      setPanelMixed([null, null, null]); // fresh annual chart → drop sub-divisions
    } catch (err) {
      props.onError(String(err));
    } finally {
      setLoading(false);
    }
  }

  return (
    <div class="flex flex-col gap-5">
      <form class={`flex flex-wrap items-end gap-4 p-[0.9rem] ${PANEL}`} onSubmit={calculate}>
        <label class="block">
          <span class={FIELD_LABEL}>Year</span>
          <input
            class={`w-28 ${INPUT}`}
            type="number"
            value={year()}
            onInput={(e) => setYear(Number(e.currentTarget.value))}
          />
        </label>
        <button class={BTN_PRIMARY} type="submit" disabled={loading() || !props.birth}>
          {loading() ? "Calculating…" : "Calculate"}
        </button>
        <Show when={tp()}>
          {(t) => (
            <p class="text-[0.82rem] text-muted">
              Entered <b class="text-fg">{t().moment}</b> · natal tithi{" "}
              <b class="text-fg">{t().natalTithi}</b>
            </p>
          )}
        </Show>
      </form>

      <Show
        when={tp()}
        fallback={
          <p class="p-4 text-[0.9rem] text-faint">
            Enter a year and calculate the annual (Tithi Pravesha) chart.
          </p>
        }
      >
        {(t) => (
          <>
            <div class="flex flex-wrap gap-5">
              <For each={panelVargas()}>
                {(code, i) => {
                  const mixed = () => panelMixed()[i()];
                  const v = () => mixed()?.chart ?? vargaByCode(code);
                  const selectValue = () => (mixed() ? "__mixed__" : code);
                  return (
                    <Show when={v()}>
                      {(vc) => (
                        <div class={`flex flex-1 min-w-[420px] flex-col items-center p-[0.9rem] ${PANEL}`}>
                          <div class="mb-3 flex w-full items-center justify-center gap-2">
                            <select
                              class={SELECT}
                              value={selectValue()}
                              onChange={(e) => {
                                const val = e.currentTarget.value;
                                if (val === "__custom__") {
                                  setMixedPanel(i());
                                } else if (val !== "__mixed__") {
                                  setPanelMixed(panelMixed().map((m, j) => (j === i() ? null : m)));
                                  setPanelVargas(panelVargas().map((c, j) => (j === i() ? val : c)));
                                }
                              }}
                            >
                              <For each={t().chart.vargas}>
                                {(o) => (
                                  <option value={o.code} selected={o.code === selectValue()}>
                                    {o.code} · {o.name}
                                  </option>
                                )}
                              </For>
                              <Show when={mixed()}>
                                {(m) => (
                                  <option value="__mixed__" selected>
                                    {m().chart.code}
                                  </option>
                                )}
                              </Show>
                              <option value="__custom__">＋ Sub-division…</option>
                            </select>
                            <button
                              class="rounded-md border border-line-strong px-2 py-1 text-[0.72rem] font-semibold"
                              classList={{
                                "bg-accent text-white border-transparent": panelChalit()[i()],
                                "text-muted": !panelChalit()[i()],
                              }}
                              title="Toggle Bhava Chalit (house-cusp placement)"
                              onClick={() =>
                                setPanelChalit(panelChalit().map((c, j) => (j === i() ? !c : c)))
                              }
                            >
                              {panelChalit()[i()] ? "Chalit" : "Rasi"}
                            </button>
                            <Show when={!mixed() && props.vargaMethodCustom(code)}>
                              <span
                                class="rounded-md bg-accent-soft px-2 py-1 text-[0.72rem] font-semibold text-accent"
                                title="Varga method (change in View → Varga Methods)"
                              >
                                {props.vargaMethodLabel(code)}
                              </span>
                            </Show>
                          </div>
                          <VedicChart
                            planets={vc().planets as unknown as VedicChartProps["planets"]}
                            ascendant={vc().ascendant}
                            lagnaMarker={vc().ascendant}
                            ayanamsa={t().chart.ayanamsa}
                            style={props.style}
                            planetDisplayMode="names"
                            showRetrograde={true}
                            allowKetuOverride={true}
                            bhavaChalit={panelChalit()[i()]}
                            width={400}
                            height={400}
                          />
                        </div>
                      )}
                    </Show>
                  );
                }}
              </For>
            </div>

            <div class="flex flex-wrap gap-5">
              <section class={`min-w-[360px] flex-1 p-[1.1rem] ${PANEL}`}>
                <Show when={vargaByCode(infoVarga())}>
                  {(v) => (
                    <>
                      <div class="mb-[0.9rem] flex items-center gap-4">
                        <select class={SELECT} onChange={(e) => setInfoVarga(e.currentTarget.value)}>
                          <For each={t().chart.vargas}>
                            {(o) => (
                              <option value={o.code} selected={o.code === infoVarga()}>
                                {o.code} · {o.name}
                              </option>
                            )}
                          </For>
                        </select>
                      </div>
                      <table class="w-full border-collapse text-[0.9rem]">
                        <thead>
                          <tr class="[&>th]:border-b [&>th]:border-line [&>th]:px-[0.8rem] [&>th]:py-2 [&>th]:text-left [&>th]:text-[0.7rem] [&>th]:font-semibold [&>th]:uppercase [&>th]:tracking-[0.04em] [&>th]:text-faint">
                            <th>Graha</th>
                            <th>Rashi</th>
                            <th>Degree</th>
                            <th>Nakshatra</th>
                            <th>Pada</th>
                            <th></th>
                          </tr>
                        </thead>
                        <tbody>
                          <tr class="hover:bg-panel-2 [&>td]:border-b [&>td]:border-line [&>td]:px-[0.8rem] [&>td]:py-2">
                            <td class="font-semibold text-accent">Lagna</td>
                            <td>{v().lagna.rashi}</td>
                            <td class="text-left tabular-nums">{dms(v().lagna.degreeInSign)}</td>
                            <td>{v().lagna.nakshatra}</td>
                            <td class="text-left tabular-nums">{v().lagna.pada}</td>
                            <td></td>
                          </tr>
                          <For each={v().grahas}>
                            {(g) => (
                              <tr class="hover:bg-panel-2 [&>td]:border-b [&>td]:border-line [&>td]:px-[0.8rem] [&>td]:py-2">
                                <td class="font-semibold">{g.graha}</td>
                                <td>{g.rashi}</td>
                                <td class="text-left tabular-nums">{dms(g.degreeInSign)}</td>
                                <td>{g.nakshatra}</td>
                                <td class="text-left tabular-nums">{g.pada}</td>
                                <td class="text-center text-accent">{g.retrograde ? "℞" : ""}</td>
                              </tr>
                            )}
                          </For>
                        </tbody>
                      </table>
                    </>
                  )}
                </Show>
              </section>

              <DashaPanel
                birth={tpBirth(t())}
                vargas={t().chart.vargas}
                dashaList={props.dashaList}
                nakshatras={props.nakshatras}
                annualDays={t().yearLengthDays}
              />
            </div>
          </>
        )}
      </Show>

      {/* Custom sub-divisional (mixed) chart modal — computed from the TP moment. */}
      <Show when={mixedPanel() !== null}>
        <div class="fixed inset-0 z-[100] flex items-start justify-center bg-black/40 pt-[12vh]">
          <div class="flex w-[420px] max-w-[90vw] flex-col gap-[0.9rem] rounded-2xl border border-line-strong bg-panel p-6 shadow-[var(--shadow)]">
            <h2 class="mb-1 text-[1.15rem] font-semibold">Custom sub-divisional chart</h2>
            <p class="text-[0.82rem] text-muted">
              Generate one divisional chart from another — e.g. the D10 of the D9.
            </p>
            <label class="block">
              <span class={FIELD_LABEL}>Base chart</span>
              <select class={`w-full ${SELECT}`} onChange={(e) => setMixedBase(e.currentTarget.value)}>
                <For each={tp()?.chart.vargas ?? []}>
                  {(o) => (
                    <option value={o.code} selected={o.code === mixedBase()}>
                      {o.code} · {o.name}
                    </option>
                  )}
                </For>
              </select>
            </label>
            <label class="block">
              <span class={FIELD_LABEL}>Sub-division to generate</span>
              <select class={`w-full ${SELECT}`} onChange={(e) => setMixedSub(e.currentTarget.value)}>
                <For each={tp()?.chart.vargas ?? []}>
                  {(o) => (
                    <option value={o.code} selected={o.code === mixedSub()}>
                      {o.code} · {o.name}
                    </option>
                  )}
                </For>
              </select>
            </label>
            <p class="text-[0.8rem] font-semibold text-accent">
              {mixedSub()} of {mixedBase()}
            </p>
            <div class="mt-[0.4rem] flex justify-end gap-[0.65rem]">
              <button type="button" class={BTN_SECONDARY} onClick={() => setMixedPanel(null)}>
                Cancel
              </button>
              <button type="button" class={BTN_PRIMARY} onClick={generateMixed}>
                Generate
              </button>
            </div>
          </div>
        </div>
      </Show>
    </div>
  );
}

function App() {
  // Birth data.
  const [name, setName] = createSignal("");
  const [place, setPlace] = createSignal("New Delhi, Delhi, India");
  const [date, setDate] = createSignal("1990-03-15");
  const [time, setTime] = createSignal("14:30:00");
  const [timezone, setTimezone] = createSignal("Asia/Kolkata");
  const [latitude, setLatitude] = createSignal(28.6139);
  const [longitude, setLongitude] = createSignal(77.209);

  // Display + navigation.
  const [style, setStyle] = createSignal<Style>("north");
  const [ayanamsa, setAyanamsa] = createSignal("Lahiri");
  const [node, setNode] = createSignal("Mean");
  // Per-varga calculation method (varga code → method number); default 1.
  const [vargaMethods, setVargaMethods] = createSignal<Record<string, number>>({});
  // varga code → { method number → label }, from list_varga_methods.
  const [vargaMethodNames, setVargaMethodNames] = createSignal<
    Record<string, Record<number, string>>
  >({});
  // A varga shows a method badge only when a non-default (≠ 1) method is active.
  const vargaMethodCustom = (code: string) => (vargaMethods()[code] ?? 1) !== 1;
  const vargaMethodLabel = (code: string) =>
    vargaMethodNames()[code]?.[vargaMethods()[code] ?? 1] ?? "";
  // Available dasha schemes (name + condition + default seed) and the nakshatra
  // list for the seed dropdown; the DashaPanel component owns per-chart state.
  const [dashaList, setDashaList] = createSignal<DashaScheme[]>([]);
  const [nakshatras, setNakshatras] = createSignal<string[]>([]);
  const [panelVargas, setPanelVargas] = createSignal<string[]>(["D1", "D9", "D10"]);
  // Optional per-panel "view from" lagna override (an ecliptic longitude). When
  // set, that panel's chart is drawn from this point instead of the natal
  // ascendant — the rotate-the-chart / any-planet-as-lagna technique.
  const [panelLagna, setPanelLagna] = createSignal<(number | null)[]>([null, null, null]);
  // Per-panel Bhava Chalit toggle: draw that panel's varga by house cusps
  // (lagna at the 1st-bhava middle) instead of whole sign.
  const [panelChalit, setPanelChalit] = createSignal<boolean[]>([false, false, false]);
  // Per-panel custom sub-divisional (mixed) chart, e.g. the D10 of the D9.
  const [panelMixed, setPanelMixed] = createSignal<(MixedSpec | null)[]>([null, null, null]);
  // Sub-division modal: which panel it's for, and the chosen base + sub vargas.
  const [mixedPanel, setMixedPanel] = createSignal<number | null>(null);
  const [mixedBase, setMixedBase] = createSignal("D9");
  const [mixedSub, setMixedSub] = createSignal("D10");
  // Right-click "when will lagna change" menu/popover: cursor + varga + result.
  const [lagnaMenu, setLagnaMenu] = createSignal<{
    x: number;
    y: number;
    code: string;
    base?: string;
    result?: LagnaTransit | "loading";
  } | null>(null);
  const fmtMinutes = (min: number) => {
    const s = Math.round(min * 60);
    const [h, m, sec] = [Math.floor(s / 3600), Math.floor((s % 3600) / 60), s % 60];
    return h > 0 ? `${h}h ${m}m` : m > 0 ? `${m}m ${sec}s` : `${sec}s`;
  };
  async function computeLagnaTransit() {
    const menu = lagnaMenu();
    const birth = castBirth();
    if (!menu || !birth) return;
    setLagnaMenu({ ...menu, result: "loading" });
    try {
      const r = await invoke<LagnaTransit>("lagna_transit", {
        birth,
        varga: menu.code,
        base: menu.base,
      });
      setLagnaMenu((prev) => (prev ? { ...prev, result: r } : null));
    } catch (e) {
      setError(String(e));
      setLagnaMenu(null);
    }
  }
  const [infoVarga, setInfoVarga] = createSignal("D1");
  // The exact birth payload used for the current chart — reused for dasha
  // drill-down so sub-periods are computed against the same moment.
  const [castBirth, setCastBirth] = createSignal<BirthPayload | null>(null);

  const [sheetOpen, setSheetOpen] = createSignal(false);
  // Whether the birth sheet is editing the current chart (vs. creating a new one).
  const [sheetEditing, setSheetEditing] = createSignal(false);
  function editBirth() {
    setSheetEditing(true);
    setSheetOpen(true);
  }
  const [pickerOpen, setPickerOpen] = createSignal(false);
  const [savedCharts, setSavedCharts] = createSignal<SavedChart[]>([]);
  const [currentChartId, setCurrentChartId] = createSignal<string | null>(null);
  const [suggestions, setSuggestions] = createSignal<City[]>([]);
  const [chart, setChart] = createSignal<ChartResponse | null>(null);
  const [tab, setTab] = createSignal<"chart" | "tithi">("chart");
  const [error, setError] = createSignal<string | null>(null);
  const [loading, setLoading] = createSignal(false);

  let searchTimer: ReturnType<typeof setTimeout> | undefined;

  const vargaByCode = (code: string): VargaChart | undefined =>
    chart()?.vargas.find((v) => v.code === code);

  const RASHIS = [
    "Aries", "Taurus", "Gemini", "Cancer", "Leo", "Virgo",
    "Libra", "Scorpio", "Sagittarius", "Capricorn", "Aquarius", "Pisces",
  ];
  const rashiOf = (longitude: number) =>
    RASHIS[Math.floor((((longitude % 360) + 360) % 360) / 30)];

  function setPanelLagnaAt(index: number, longitude: number | null) {
    setPanelLagna(panelLagna().map((l, i) => (i === index ? longitude : l)));
  }

  function togglePanelChalit(index: number) {
    setPanelChalit(panelChalit().map((c, i) => (i === index ? !c : c)));
  }

  function setPanelMixedAt(index: number, spec: MixedSpec | null) {
    setPanelMixed(panelMixed().map((m, i) => (i === index ? spec : m)));
  }

  // Build the chosen sub-divisional chart (base varga → sub varga) for a panel.
  async function generateMixed() {
    const panel = mixedPanel();
    const birth = castBirth();
    if (panel === null || !birth) return;
    try {
      const chart = await invoke<VargaChart>("mixed_chart", {
        birth,
        base: mixedBase(),
        sub: mixedSub(),
      });
      setPanelMixedAt(panel, { base: mixedBase(), sub: mixedSub(), chart });
      setMixedPanel(null);
    } catch (err) {
      setError(String(err));
    }
  }

  function setPanelVarga(index: number, code: string) {
    setPanelVargas(panelVargas().map((c, i) => (i === index ? code : c)));
    // A varga switch changes the longitudes, so drop the panel's lagna override.
    setPanelLagnaAt(index, null);
  }

  function onPlaceInput(value: string) {
    setPlace(value);
    if (searchTimer) clearTimeout(searchTimer);
    if (value.trim().length < 2) {
      setSuggestions([]);
      return;
    }
    searchTimer = setTimeout(async () => {
      try {
        setSuggestions(await invoke<City[]>("search_cities", { query: value, limit: 8 }));
      } catch {
        setSuggestions([]);
      }
    }, 180);
  }

  function selectCity(c: City) {
    setPlace(c.label);
    setLatitude(c.latitude);
    setLongitude(c.longitude);
    setTimezone(c.timezone);
    setSuggestions([]);
  }

  async function castChart() {
    setError(null);
    const [year, month, day] = date().split("-").map(Number);
    const [hour, minute, second = 0] = time().split(":").map(Number);
    // Validate before hitting the backend, so bad/partial input gives a clear
    // message instead of a cryptic ephemeris error.
    const fields = [year, month, day, hour, minute, second, latitude(), longitude()];
    if (!fields.every((n) => Number.isFinite(n))) {
      setError("Please enter a valid date, time, and coordinates.");
      return;
    }
    if (year < 1 || year > 3000) {
      setError("Year must be between 1 and 3000.");
      return;
    }
    setLoading(true);
    try {
      const birth: BirthPayload = {
        year,
        month,
        day,
        hour,
        minute,
        second,
        timezone: timezone(),
        latitude: latitude(),
        longitude: longitude(),
        ayanamsa: ayanamsa(),
        node: node(),
        varga_methods: vargaMethods(),
      };
      const result = await invoke<ChartResponse>("cast_chart", { birth });
      setChart(result);
      setPanelLagna([null, null, null]); // fresh chart → back to natal lagnas
      setPanelMixed([null, null, null]); // and drop any custom sub-divisions
      setCastBirth(birth);
      setSheetOpen(false);
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  }

  async function saveSettings() {
    try {
      await invoke("save_settings", {
        settings: {
          style: style(),
          ayanamsa: ayanamsa(),
          node: node(),
          vargaMethods: vargaMethods(),
        },
      });
    } catch {
      /* best-effort */
    }
  }

  function newChart() {
    setCurrentChartId(null);
    setName("");
    setSheetEditing(false);
    setSheetOpen(true);
  }

  function newId(): string {
    return typeof crypto !== "undefined" && crypto.randomUUID
      ? crypto.randomUUID()
      : Date.now().toString(36) + Math.random().toString(36).slice(2);
  }

  async function saveCurrentChart() {
    const id = currentChartId() ?? newId();
    setCurrentChartId(id);
    const record: SavedChart = {
      id,
      name: name().trim() || place(),
      place: place(),
      date: date(),
      time: time(),
      timezone: timezone(),
      latitude: latitude(),
      longitude: longitude(),
    };
    try {
      setSavedCharts(await invoke<SavedChart[]>("save_chart", { chart: record }));
    } catch (err) {
      setError(String(err));
    }
  }

  async function openPicker() {
    try {
      setSavedCharts(await invoke<SavedChart[]>("list_charts"));
    } catch {
      setSavedCharts([]);
    }
    setPickerOpen(true);
  }

  function openSavedChart(c: SavedChart) {
    setName(c.name);
    setPlace(c.place);
    setDate(c.date);
    setTime(c.time);
    setTimezone(c.timezone);
    setLatitude(c.latitude);
    setLongitude(c.longitude);
    setCurrentChartId(c.id);
    setPickerOpen(false);
    castChart();
  }

  async function deleteSavedChart(id: string) {
    try {
      setSavedCharts(await invoke<SavedChart[]>("delete_chart", { id }));
      if (currentChartId() === id) setCurrentChartId(null);
    } catch {
      /* ignore */
    }
  }

  onMount(async () => {
    // Native menu-bar actions.
    listen("menu-new-chart", () => newChart());
    listen("menu-open-chart", () => openPicker());
    listen("menu-save-chart", () => saveCurrentChart());
    listen<string>("menu-style", (e) => {
      setStyle(e.payload as Style);
      saveSettings();
    });
    listen<string>("menu-ayanamsa", (e) => {
      setAyanamsa(e.payload);
      saveSettings();
      if (chart()) castChart();
    });
    listen<string>("menu-node", (e) => {
      setNode(e.payload);
      saveSettings();
      if (chart()) castChart();
    });
    listen<string>("menu-varga-method", (e) => {
      // payload "code:num", e.g. "D9:3".
      const [code, num] = e.payload.split(":");
      setVargaMethods({ ...vargaMethods(), [code]: parseInt(num, 10) });
      saveSettings();
      if (chart()) castChart();
    });

    // Available dasha systems (with their applicability conditions + base seed)
    // and the nakshatra list for the seed picker.
    try {
      setDashaList(await invoke<DashaScheme[]>("list_dashas"));
      setNakshatras(await invoke<string[]>("list_nakshatras"));
      // Per-varga method labels (varga code → { number → label }).
      const vm = await invoke<{ varga: string; methods: [number, string][] }[]>(
        "list_varga_methods",
      );
      const names: Record<string, Record<number, string>> = {};
      for (const v of vm) {
        names[v.varga] = Object.fromEntries(v.methods);
      }
      setVargaMethodNames(names);
    } catch {
      /* keep default */
    }

    // Restore saved settings, then cast the (example or restored) chart.
    try {
      const s = await invoke<{
        style?: string;
        ayanamsa?: string;
        node?: string;
        vargaMethods?: Record<string, number>;
      }>("load_settings");
      if (s.style === "north" || s.style === "south") setStyle(s.style);
      if (s.ayanamsa) setAyanamsa(s.ayanamsa);
      if (s.node) setNode(s.node);
      if (s.vargaMethods) setVargaMethods(s.vargaMethods);
    } catch {
      /* defaults */
    }
    castChart();
  });

  const birthSummary = () =>
    `${name() ? name() + " · " : ""}${place()} · ${date()} ${time()} · ${timezone()}`;

  return (
    <div class="min-h-screen">
      <Show
        when={chart()}
        fallback={
          <div class="flex h-screen flex-col items-center justify-center gap-4 text-faint">
            <p>{loading() ? "Casting…" : "No chart yet."}</p>
            <button class={BTN_PRIMARY} onClick={newChart}>
              New chart
            </button>
            <Show when={error()}>
              <p class="text-[0.84rem] text-error">{error()}</p>
            </Show>
          </div>
        }
      >
        {(c) => (
          <div class="flex flex-col gap-5 p-5">
            {/* Top-level content tabs. */}
            <div class="flex gap-1 border-b border-line">
              <For each={[["chart", "Chart"], ["tithi", "Tithi Pravesha"]] as const}>
                {([id, label]) => (
                  <button
                    class="-mb-px border-b-2 px-4 py-2 text-[0.88rem] font-semibold"
                    classList={{
                      "border-accent text-accent": tab() === id,
                      "border-transparent text-muted hover:text-fg": tab() !== id,
                    }}
                    onClick={() => setTab(id)}
                  >
                    {label}
                  </button>
                )}
              </For>
            </div>

            {/* Both tabs stay mounted (hidden, not unmounted) so their state
                — computed TP charts, panel selections — persists across switches. */}
            <div class="flex flex-col gap-5" classList={{ hidden: tab() !== "chart" }}>
            <div class="flex flex-wrap gap-5">
              <For each={panelVargas()}>
                {(code, i) => {
                  // Effective chart: a custom sub-division overrides the varga.
                  const mixed = () => panelMixed()[i()];
                  const v = () => mixed()?.chart ?? vargaByCode(code);
                  const selectValue = () => (mixed() ? "__mixed__" : code);
                  return (
                    <Show when={v()}>
                      {(vc) => (
                        <div
                          class={`flex flex-1 min-w-[420px] flex-col items-center p-[0.9rem] ${PANEL}`}
                          onContextMenu={(e) => {
                            // Planet/house right-clicks are the chart's own
                            // (rotate); only the background opens this menu.
                            const t = e.target as Element;
                            if (t.closest?.(".planet-text, .house-label, .ascendant-text")) return;
                            e.preventDefault();
                            const mx = mixed();
                            setLagnaMenu({
                              x: e.clientX,
                              y: e.clientY,
                              code: mx ? mx.sub : panelVargas()[i()],
                              base: mx?.base,
                            });
                          }}
                        >
                          <div class="mb-3 flex w-full items-center justify-center gap-2">
                            <select
                              class={SELECT}
                              value={selectValue()}
                              onChange={(e) => {
                                const val = e.currentTarget.value;
                                if (val === "__custom__") {
                                  setMixedPanel(i());
                                } else if (val !== "__mixed__") {
                                  setPanelMixedAt(i(), null);
                                  setPanelVarga(i(), val);
                                }
                              }}
                            >
                              <For each={c().vargas}>
                                {(o) => (
                                  <option value={o.code} selected={o.code === selectValue()}>
                                    {o.code} · {o.name}
                                  </option>
                                )}
                              </For>
                              <Show when={mixed()}>
                                {(m) => (
                                  <option value="__mixed__" selected>
                                    {m().chart.code}
                                  </option>
                                )}
                              </Show>
                              <option value="__custom__">＋ Sub-division…</option>
                            </select>
                            <Show when={panelLagna()[i()] != null}>
                              <button
                                class="rounded-md bg-accent-soft px-2 py-1 text-[0.72rem] font-semibold text-accent"
                                title={`Reset to natal lagna (${rashiOf(vc().ascendant)})`}
                                onClick={() => setPanelLagnaAt(i(), null)}
                              >
                                ⟲ {rashiOf(vc().ascendant)} lagna
                              </button>
                            </Show>
                            <button
                              class="rounded-md border border-line-strong px-2 py-1 text-[0.72rem] font-semibold"
                              classList={{
                                "bg-accent text-white border-transparent": panelChalit()[i()],
                                "text-muted": !panelChalit()[i()],
                              }}
                              title="Toggle Bhava Chalit (house-cusp placement)"
                              onClick={() => togglePanelChalit(i())}
                            >
                              {panelChalit()[i()] ? "Chalit" : "Rasi"}
                            </button>
                            {/* Flag when this varga uses a non-default method. */}
                            <Show when={!mixed() && vargaMethodCustom(code)}>
                              <span
                                class="rounded-md bg-accent-soft px-2 py-1 text-[0.72rem] font-semibold text-accent"
                                title="Varga method (change in View → Varga Methods)"
                              >
                                {vargaMethodLabel(code)}
                              </span>
                            </Show>
                          </div>
                          <VedicChart
                            planets={vc().planets as unknown as VedicChartProps["planets"]}
                            ascendant={panelLagna()[i()] ?? vc().ascendant}
                            // ASC marker always sits at the real natal ascendant,
                            // even when the chart is rotated to another lagna.
                            lagnaMarker={vc().ascendant}
                            ayanamsa={c().ayanamsa}
                            style={style()}
                            planetDisplayMode="names"
                            showRetrograde={true}
                            // Honor the Ketu position we compute per varga (nodes
                            // aren't always opposite in divisional charts) instead
                            // of forcing Ketu = Rahu + 180°.
                            allowKetuOverride={true}
                            // Right-click a planet or house number to re-cast the
                            // chart from it (view-from-any-lagna technique).
                            onSelectLagna={(lon) => setPanelLagnaAt(i(), lon)}
                            // Bhava Chalit: place planets by house cusps instead
                            // of whole sign (lagna at the 1st-bhava middle).
                            bhavaChalit={panelChalit()[i()]}
                            width={400}
                            height={400}
                          />
                        </div>
                      )}
                    </Show>
                  );
                }}
              </For>
            </div>

            <div class="flex flex-wrap items-start gap-5">
              {/* Info panel: birth summary + varga picker + positions table. */}
              <section class={`min-w-[420px] flex-[1_1_640px] px-5 py-[1.1rem] ${PANEL}`}>
                <button
                  class="group -mx-2 -mt-[0.35rem] mb-[0.9rem] flex w-full items-center justify-between gap-3 rounded-md border border-line px-2 py-[0.4rem] text-left text-[0.86rem] text-muted hover:border-accent hover:bg-panel-2 hover:text-fg"
                  onClick={editBirth}
                  title="Edit birth data"
                >
                  <span class="truncate">{birthSummary()}</span>
                  <span class="shrink-0 text-[0.72rem] font-semibold text-accent">✎ Edit</span>
                </button>
                <p class="mb-[0.9rem] text-[0.76rem] text-faint tabular-nums">
                  Sidereal · {c().ayanamsaName} {c().ayanamsa.toFixed(4)}° · {c().ephemeris}
                </p>
                <Show when={vargaByCode(infoVarga())}>
                  {(v) => (
                    <>
                      <div class="mb-[0.9rem] flex items-center gap-4">
                        <select class={SELECT} onChange={(e) => setInfoVarga(e.currentTarget.value)}>
                          <For each={c().vargas}>
                            {(o) => (
                              <option value={o.code} selected={o.code === infoVarga()}>
                                {o.code} · {o.name}
                              </option>
                            )}
                          </For>
                        </select>
                      </div>
                      <table class="w-full border-collapse text-[0.9rem]">
                        <thead>
                          <tr class="[&>th]:border-b [&>th]:border-line [&>th]:px-[0.8rem] [&>th]:py-2 [&>th]:text-left [&>th]:text-[0.7rem] [&>th]:font-semibold [&>th]:uppercase [&>th]:tracking-[0.04em] [&>th]:text-faint">
                            <th>Graha</th>
                            <th>Rashi</th>
                            <th>Degree</th>
                            <th>Nakshatra</th>
                            <th>Pada</th>
                            <th></th>
                          </tr>
                        </thead>
                        <tbody>
                          <tr class="hover:bg-panel-2 [&>td]:border-b [&>td]:border-line [&>td]:px-[0.8rem] [&>td]:py-2">
                            <td class="font-semibold text-accent">Lagna</td>
                            <td>{v().lagna.rashi}</td>
                            <td class="text-left tabular-nums">{dms(v().lagna.degreeInSign)}</td>
                            <td>{v().lagna.nakshatra}</td>
                            <td class="text-left tabular-nums">{v().lagna.pada}</td>
                            <td></td>
                          </tr>
                          <For each={v().grahas}>
                            {(g) => (
                              <tr class="hover:bg-panel-2 [&>td]:border-b [&>td]:border-line [&>td]:px-[0.8rem] [&>td]:py-2">
                                <td class="font-semibold">{g.graha}</td>
                                <td>{g.rashi}</td>
                                <td class="text-left tabular-nums">{dms(g.degreeInSign)}</td>
                                <td>{g.nakshatra}</td>
                                <td class="text-left tabular-nums">{g.pada}</td>
                                <td class="text-center text-accent">{g.retrograde ? "℞" : ""}</td>
                              </tr>
                            )}
                          </For>
                        </tbody>
                      </table>
                    </>
                  )}
                </Show>
              </section>

              {/* Dasha panel — drill down Maha → Antar → … → Deha. */}
              <Show when={castBirth()}>
                {(birth) => (
                  <DashaPanel
                    birth={birth()}
                    vargas={c().vargas}
                    dashaList={dashaList()}
                    nakshatras={nakshatras()}
                  />
                )}
              </Show>
            </div>
            </div>

            <div classList={{ hidden: tab() !== "tithi" }}>
              <TithiPraveshaView
                birth={castBirth()}
                style={style()}
                dashaList={dashaList()}
                nakshatras={nakshatras()}
                vargaMethodCustom={vargaMethodCustom}
                vargaMethodLabel={vargaMethodLabel}
                onError={setError}
              />
            </div>
          </div>
        )}
      </Show>

      {/* Birth-data sheet. */}
      <Show when={sheetOpen()}>
        <div class="fixed inset-0 z-[100] flex items-start justify-center bg-black/40 pt-[12vh]">
          <form
            class={`flex w-[420px] max-w-[90vw] flex-col gap-[0.9rem] rounded-2xl border border-line-strong bg-panel p-6 shadow-[var(--shadow)]`}
            onSubmit={(e) => {
              e.preventDefault();
              castChart();
            }}
          >
            <h2 class="mb-1 text-[1.15rem] font-semibold">
              {sheetEditing() ? "Edit birth data" : "New chart"}
            </h2>

            <label class="block">
              <span class={FIELD_LABEL}>Name</span>
              <input
                class={INPUT}
                type="text"
                value={name()}
                onInput={(e) => setName(e.currentTarget.value)}
                placeholder="Chart name (optional)"
              />
            </label>

            <label class="relative block">
              <span class={FIELD_LABEL}>Place</span>
              <input
                class={INPUT}
                type="text"
                value={place()}
                onInput={(e) => onPlaceInput(e.currentTarget.value)}
                placeholder="Search a city…"
                autocomplete="off"
              />
              <Show when={suggestions().length > 0}>
                <ul class="absolute inset-x-0 top-full z-20 mt-1 max-h-[240px] overflow-y-auto rounded-[10px] border border-line-strong bg-panel p-1 shadow-[var(--shadow)]">
                  <For each={suggestions()}>
                    {(c) => (
                      <li
                        class="flex cursor-pointer items-baseline justify-between gap-3 rounded-md px-[0.55rem] py-[0.42rem] text-[0.85rem] hover:bg-panel-2"
                        onMouseDown={() => selectCity(c)}
                      >
                        <span>{c.label}</span>
                        <span class="whitespace-nowrap text-[0.72rem] text-muted">{c.timezone}</span>
                      </li>
                    )}
                  </For>
                </ul>
              </Show>
            </label>

            <div class="flex gap-[0.7rem]">
              <label class="min-w-0 flex-1">
                <span class={FIELD_LABEL}>Date</span>
                <input class={INPUT} type="date" value={date()} onInput={(e) => setDate(e.currentTarget.value)} />
              </label>
              <label class="min-w-0 flex-1">
                <span class={FIELD_LABEL}>Time</span>
                <input
                  class={INPUT}
                  type="time"
                  step="1"
                  value={time()}
                  onInput={(e) => setTime(e.currentTarget.value)}
                />
              </label>
            </div>

            <label class="block">
              <span class={FIELD_LABEL}>Time zone</span>
              <input class={INPUT} type="text" value={timezone()} onInput={(e) => setTimezone(e.currentTarget.value)} />
            </label>

            <div class="flex flex-col gap-[0.6rem]">
              <label class="block">
                <span class={FIELD_LABEL}>Latitude</span>
                <DmsInput value={latitude()} axis="lat" onChange={setLatitude} />
              </label>
              <label class="block">
                <span class={FIELD_LABEL}>Longitude</span>
                <DmsInput value={longitude()} axis="lon" onChange={setLongitude} />
              </label>
            </div>

            <Show when={error()}>
              <p class="text-[0.84rem] text-error">{error()}</p>
            </Show>

            <div class="mt-[0.4rem] flex justify-end gap-[0.65rem]">
              <button type="button" class={BTN_SECONDARY} onClick={() => setSheetOpen(false)}>
                Cancel
              </button>
              <button
                type="button"
                class={BTN_SECONDARY}
                onClick={async () => {
                  await saveCurrentChart();
                  castChart();
                }}
              >
                Save
              </button>
              <button type="submit" class={BTN_PRIMARY} disabled={loading()}>
                {loading() ? "Casting…" : sheetEditing() ? "Update chart" : "Cast chart"}
              </button>
            </div>
          </form>
        </div>
      </Show>

      {/* Right-click "when will lagna change sign" menu / result popover. */}
      <Show when={lagnaMenu()}>
        {(m) => (
          <>
            <div class="fixed inset-0 z-[90]" onClick={() => setLagnaMenu(null)} />
            <div
              class="fixed z-[95] w-[260px] max-w-[80vw] rounded-lg border border-line-strong bg-panel p-3 text-[0.82rem] shadow-[var(--shadow)]"
              style={{
                left: `${Math.min(m().x, window.innerWidth - 280)}px`,
                top: `${m().y}px`,
              }}
            >
              <Show when={!m().result}>
                <button
                  class="w-full rounded-md px-2 py-1 text-left font-semibold text-fg hover:bg-panel-2"
                  onClick={computeLagnaTransit}
                >
                  ⏱ When will the {m().base ? `${m().code} of ${m().base}` : m().code} lagna
                  change sign?
                </button>
              </Show>
              <Show when={m().result === "loading"}>
                <div class="px-2 py-1 text-muted">Computing…</div>
              </Show>
              <Show when={typeof m().result === "object"}>
                {(() => {
                  const r = m().result as LagnaTransit;
                  return (
                    <div class="flex flex-col gap-1.5">
                      <div class="font-semibold text-accent">
                        {r.currentSign} lagna · {r.varga}
                      </div>
                      <div class="text-muted">
                        Entered <b class="text-fg">{fmtMinutes(r.minutesBefore)}</b> ago
                        (from {r.prevSign})
                      </div>
                      <div class="text-muted">
                        → {r.nextSign} in <b class="text-fg">{fmtMinutes(r.minutesAfter)}</b>
                      </div>
                    </div>
                  );
                })()}
              </Show>
            </div>
          </>
        )}
      </Show>

      {/* Custom sub-divisional (mixed) chart modal. */}
      <Show when={mixedPanel() !== null}>
        <div class="fixed inset-0 z-[100] flex items-start justify-center bg-black/40 pt-[12vh]">
          <div class="flex w-[420px] max-w-[90vw] flex-col gap-[0.9rem] rounded-2xl border border-line-strong bg-panel p-6 shadow-[var(--shadow)]">
            <h2 class="mb-1 text-[1.15rem] font-semibold">Custom sub-divisional chart</h2>
            <p class="text-[0.82rem] text-muted">
              Generate one divisional chart from another — e.g. the D10 of the D9.
            </p>
            <label class="block">
              <span class={FIELD_LABEL}>Base chart</span>
              <select
                class={`w-full ${SELECT}`}
                onChange={(e) => setMixedBase(e.currentTarget.value)}
              >
                <For each={chart()?.vargas ?? []}>
                  {(o) => (
                    <option value={o.code} selected={o.code === mixedBase()}>
                      {o.code} · {o.name}
                    </option>
                  )}
                </For>
              </select>
            </label>
            <label class="block">
              <span class={FIELD_LABEL}>Sub-division to generate</span>
              <select
                class={`w-full ${SELECT}`}
                onChange={(e) => setMixedSub(e.currentTarget.value)}
              >
                <For each={chart()?.vargas ?? []}>
                  {(o) => (
                    <option value={o.code} selected={o.code === mixedSub()}>
                      {o.code} · {o.name}
                    </option>
                  )}
                </For>
              </select>
            </label>
            <p class="text-[0.8rem] font-semibold text-accent">
              {mixedSub()} of {mixedBase()}
            </p>
            <div class="mt-[0.4rem] flex justify-end gap-[0.65rem]">
              <button type="button" class={BTN_SECONDARY} onClick={() => setMixedPanel(null)}>
                Cancel
              </button>
              <button type="button" class={BTN_PRIMARY} onClick={generateMixed}>
                Generate
              </button>
            </div>
          </div>
        </div>
      </Show>

      {/* Open-chart picker. */}
      <Show when={pickerOpen()}>
        <div class="fixed inset-0 z-[100] flex items-start justify-center bg-black/40 pt-[12vh]">
          <div class="flex w-[420px] max-w-[90vw] flex-col gap-[0.9rem] rounded-2xl border border-line-strong bg-panel p-6 shadow-[var(--shadow)]">
            <h2 class="mb-1 text-[1.15rem] font-semibold">Open chart</h2>
            <Show
              when={savedCharts().length > 0}
              fallback={
                <p class="my-[0.4rem] text-[0.88rem] text-muted">
                  No saved charts yet. Use File → Save Chart.
                </p>
              }
            >
              <ul class="max-h-[50vh] overflow-y-auto">
                <For each={savedCharts()}>
                  {(c) => (
                    <li class="flex items-stretch gap-[0.35rem]">
                      <button
                        class="flex flex-1 cursor-pointer flex-col gap-[0.15rem] rounded-lg border border-transparent px-[0.6rem] py-2 text-left text-fg hover:border-line hover:bg-panel-2"
                        onClick={() => openSavedChart(c)}
                      >
                        <span class="text-[0.9rem] font-semibold">{c.name}</span>
                        <span class="text-[0.78rem] text-muted tabular-nums">
                          {c.place} · {c.date} {c.time}
                        </span>
                      </button>
                      <button
                        class="w-8 shrink-0 cursor-pointer rounded-lg border border-transparent bg-transparent text-[1.1rem] text-faint hover:bg-panel-2 hover:text-error"
                        title="Delete"
                        onClick={() => deleteSavedChart(c.id)}
                      >
                        ×
                      </button>
                    </li>
                  )}
                </For>
              </ul>
            </Show>
            <div class="mt-[0.4rem] flex justify-end gap-[0.65rem]">
              <button type="button" class={BTN_SECONDARY} onClick={() => setPickerOpen(false)}>
                Close
              </button>
            </div>
          </div>
        </div>
      </Show>
    </div>
  );
}

export default App;
