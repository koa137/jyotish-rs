import { createSignal, createEffect, createResource, on, onMount, onCleanup, Show, For } from "solid-js";
import { nowInZone } from "./lib/nowInZone";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { VedicChart, type VedicChartProps } from "vedic-astrology-chart-solid";
import "vedic-astrology-chart-solid/styles";
import "./App.css";
import type { VargaChart, DashaSpan, BirthPayload, ChartResponse, City, Style, DashaScheme, DashaOpts, MixedSpec, TithiPravesha, ArudhaMode, DstWarning, TransitResponse } from "./lib/types";
import { dms } from "./lib/format";
import { installSmoothWheel } from "./lib/smoothWheel";
import { INPUT, SELECT, BTN_PRIMARY, BTN_SECONDARY, FIELD_LABEL, PANEL } from "./lib/ui";
import { parseRoddenRating, roddenLabel, type RoddenRating } from "./lib/rodden";
import { parseCivilDate } from "./lib/civilDate";
import { HOUSE_SYSTEMS } from "./lib/houses";
import { ChartProvider, type ChartCtx } from "./chart/ChartContext";
import { DashaNode } from "./components/DashaNode";
import { BirthSheet } from "./components/BirthSheet";
import { defaultDashboard, parseDashboard, type Dashboard, type Workspace as WS } from "./workspace/layout";
import { Workspace } from "./workspace/Workspace";
import { CompareView } from "./compare/CompareView";
import { EphemerisSearch } from "./EphemerisSearch";

type SavedChart = {
  id: string;
  name: string;
  place: string;
  date: string;
  time: string;
  timezone: string;
  latitude: number;
  longitude: number;
  /** User-defined category; null/undefined = Uncategorized. */
  category?: string | null;
  /** Rodden rating of the birth-time source; null/undefined = unrated. */
  roddenRating?: string | null;
};

const UNCATEGORIZED = "Uncategorized";

const STARTING_POINTS = [
  "Moon", "Lagna", "Sun", "Mars", "Mercury", "Jupiter", "Venus", "Saturn", "Rahu", "Ketu",
];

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
      class={`min-w-0 max-h-[620px] overflow-y-auto px-[1.1rem] pt-[1.1rem] pb-5 ${PANEL}`}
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
  vargaMethodAbbr: (code: string) => string;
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
            {/* One flowing grid for every panel, sized in ~460px tracks. A
                laptop gets 3 across (charts) then the table + dasha below; a
                21:9 monitor fits the whole set on one row instead of
                stretching three charts across 3400px. */}
            <div class="grid grid-cols-[repeat(auto-fill,minmax(440px,1fr))] items-start gap-5">
              <For each={panelVargas()}>
                {(code, i) => {
                  const mixed = () => panelMixed()[i()];
                  const v = () => mixed()?.chart ?? vargaByCode(code);
                  const selectValue = () => (mixed() ? "__mixed__" : code);
                  return (
                    <Show when={v()}>
                      {(vc) => (
                        <div class={`flex min-w-0 flex-col items-center p-[0.9rem] ${PANEL}`}>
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
                                title={`${props.vargaMethodLabel(code)} (change in View → Varga Methods)`}
                              >
                                {props.vargaMethodAbbr(code)}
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
              {/* The positions table needs room for six columns, so it takes
                  two tracks once the window is wide enough to have two. */}
              <section class={`min-w-0 overflow-x-auto p-[1.1rem] lg:[grid-column:span_2] ${PANEL}`}>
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
  const [houseSystem, setHouseSystem] = createSignal("whole");
  const [houseCusps, setHouseCusps] = createSignal<number[] | null>(null);
  const [houseError, setHouseError] = createSignal<string | null>(null);
  const [ayanamsa, setAyanamsa] = createSignal("Lahiri");
  const [node, setNode] = createSignal("Mean");
  // Jaimini chara-karaka scheme: 7 or 8 karakas (default 8).
  const [karakaScheme, setKarakaScheme] = createSignal(8);
  // Bhava arudha display method: sign-level counting vs degree-precise (PVR).
  const [arudhaMode, setArudhaMode] = createSignal<ArudhaMode>("degree");
  // Chart text size multiplier (drives the --vedic-font-scale CSS variable).
  const [fontScale, setFontScale] = createSignal(1);
  // Per-varga calculation method (varga code → method number); default 1.
  const [vargaMethods, setVargaMethods] = createSignal<Record<string, number>>({});
  // varga code → { method number → label }, from list_varga_methods.
  const [vargaMethodNames, setVargaMethodNames] = createSignal<
    Record<string, Record<number, string>>
  >({});
  // varga code → { method number → short badge code }, from list_varga_methods.
  const [vargaMethodAbbrs, setVargaMethodAbbrs] = createSignal<
    Record<string, Record<number, string>>
  >({});
  // A varga shows a method badge only when a non-default (≠ 1) method is active.
  const vargaMethodCustom = (code: string) => (vargaMethods()[code] ?? 1) !== 1;
  const vargaMethodLabel = (code: string) =>
    vargaMethodNames()[code]?.[vargaMethods()[code] ?? 1] ?? "";
  // The short badge code for the active method (full name lives in the tooltip).
  const vargaMethodAbbr = (code: string) =>
    vargaMethodAbbrs()[code]?.[vargaMethods()[code] ?? 1] ?? "";
  // Available dasha schemes (name + condition + default seed) and the nakshatra
  // list for the seed dropdown; the DashaPanel component owns per-chart state.
  const [dashaList, setDashaList] = createSignal<DashaScheme[]>([]);
  const [nakshatras, setNakshatras] = createSignal<string[]>([]);
  // The exact birth payload used for the current chart — reused for dasha
  // drill-down so sub-periods are computed against the same moment.
  const [castBirth, setCastBirth] = createSignal<BirthPayload | null>(null);

  // Chart-tab workspace canvas: a set of draggable cards per workspace.
  const [dashboard, setDashboard] = createSignal<Dashboard>(defaultDashboard());
  const [paletteOpen, setPaletteOpen] = createSignal(false);
  const activeWs = () => dashboard().workspaces.find((w) => w.id === dashboard().active)!;
  const updateWs = (ws: WS) =>
    setDashboard({
      ...dashboard(),
      workspaces: dashboard().workspaces.map((w) => (w.id === ws.id ? ws : w)),
    });

  // Scale all chart label fonts by setting the CSS variable the chart
  // component reads (custom properties inherit, so this covers every chart).
  createEffect(() => {
    document.documentElement.style.setProperty("--vedic-font-scale", String(fontScale()));
  });

  // Persist layout/card edits without requiring an explicit save action.
  let loaded = false;
  let saveTimer: number | undefined;
  createEffect(() => {
    dashboard(); houseSystem(); // track changes
    if (!loaded) return; // don't persist until the startup load has applied
    clearTimeout(saveTimer);
    saveTimer = setTimeout(() => saveSettings(), 400) as unknown as number;
  });

  const [sheetOpen, setSheetOpen] = createSignal(false);
  // Whether the birth sheet is editing the current chart (vs. creating a new one).
  const [sheetEditing, setSheetEditing] = createSignal(false);
  // Live DST-ambiguity check for the birth sheet: re-runs as the date/time/zone
  // fields change. Null for reliable zones/eras and unparsable partial input.
  const [dstWarning] = createResource(
    () => (sheetOpen() ? { tz: timezone(), d: date(), t: time() } : null),
    async ({ tz, d, t }) => {
      const parsed = parseCivilDate(d);
      if (!parsed) return null;
      const { year, month, day } = parsed;
      if (year <= 0) return null;
      const [hour, minute, second = 0] = t.split(":").map(Number);
      if (![year, month, day, hour, minute].every(Number.isFinite)) return null;
      return await invoke<DstWarning | null>("check_dst_warning", {
        timezone: tz, year, month, day, hour, minute, second: second || 0,
      });
    },
  );
  function editBirth() {
    setSheetEditing(true);
    setSheetOpen(true);
  }
  const [pickerOpen, setPickerOpen] = createSignal(false);
  const [savedCharts, setSavedCharts] = createSignal<SavedChart[]>([]);
  const [categories, setCategories] = createSignal<string[]>([]);
  const [category, setCategory] = createSignal<string | null>(null);
  const [roddenRating, setRoddenRating] = createSignal<RoddenRating | null>(null);
  const [chartSearch, setChartSearch] = createSignal("");
  const [newCategory, setNewCategory] = createSignal("");
  // The category being renamed inline (and its draft name).
  const [editingCat, setEditingCat] = createSignal<string | null>(null);
  const [editCatName, setEditCatName] = createSignal("");
  // A pending destructive action, held until the user confirms.
  const [confirmAction, setConfirmAction] = createSignal<{
    message: string;
    onConfirm: () => void;
  } | null>(null);
  const askConfirm = (message: string, onConfirm: () => void) =>
    setConfirmAction({ message, onConfirm });
  const [currentChartId, setCurrentChartId] = createSignal<string | null>(null);
  const [suggestions, setSuggestions] = createSignal<City[]>([]);
  const [chart, setChart] = createSignal<ChartResponse | null>(null);
  const [tab, setTab] = createSignal<"chart" | "tithi" | "compare" | "ephemeris">("chart");
  const [error, setError] = createSignal<string | null>(null);
  const [loading, setLoading] = createSignal(false);

  let searchTimer: ReturnType<typeof setTimeout> | undefined;

  const vargaByCode = (c: ChartResponse, code: string): VargaChart | undefined =>
    c.vargas.find((v) => v.code === code);

  const changeArudhaMode = (m: ArudhaMode) => {
    setArudhaMode(m);
    saveSettings();
  };
  // --- Transit (gochara) state, shared by the Transit table + chart cards. ---
  const [tPlace, setTPlace] = createSignal("");
  const [tLat, setTLat] = createSignal(0);
  const [tLon, setTLon] = createSignal(0);
  const [tZone, setTZone] = createSignal("+00:00");
  const [tDate, setTDate] = createSignal("");
  const [tTime, setTTime] = createSignal("");
  const transitNow = () => {
    const n = nowInZone(tZone());
    setTDate(n.date);
    setTTime(n.time);
  };
  // Default the transit place/moment to the natal chart's, refreshed to "now"
  // whenever a (new) chart is cast.
  createEffect(
    on(castBirth, (b) => {
      if (!b) return;
      setTPlace(place());
      setTLat(b.latitude);
      setTLon(b.longitude);
      setTZone(b.timezone);
      transitNow();
    }),
  );
  const [transitData] = createResource(
    () => {
      const b = castBirth();
      return b ? { b, date: tDate(), time: tTime(), zone: tZone(), lat: tLat(), lon: tLon() } : null;
    },
    async ({ b, date, time, zone, lat, lon }) => {
      const [year, month, day] = date.split("-").map(Number);
      const [hour, minute] = time.split(":").map(Number);
      if (![year, month, day, hour, minute].every(Number.isFinite)) return undefined;
      return await invoke<TransitResponse>("transit_chart", {
        natal: b,
        at: { year, month, day, hour, minute, second: 0, timezone: zone, latitude: lat, longitude: lon },
      });
    },
  );

  let houseRequest = 0;
  createEffect(() => {
    const birth = castBirth(), system = houseSystem();
    const id = ++houseRequest;
    setHouseCusps(null); setHouseError(null);
    if (!birth || system === "whole") return;
    invoke<{ cusps: number[] }>("natal_house_cusps", { birth, system }).then((h) => {
      if (id === houseRequest) setHouseCusps(h.cusps);
    }).catch((e) => { if (id === houseRequest) setHouseError(String(e)); });
  });

  const chartCtx: ChartCtx = {
    chart, castBirth, place, style, houseSystem, setHouseSystem, houseCusps, houseError, arudhaMode, setArudhaMode: changeArudhaMode,
    vargaMethods, nakshatras, dashaList,
    vargaByCode, vargaMethodCustom, vargaMethodLabel, vargaMethodAbbr, setError, editBirth,
    birthSummary: () => birthSummary(),
    transit: {
      place: tPlace, setPlace: setTPlace,
      lat: tLat, lon: tLon, zone: tZone,
      setLocation: (lat, lon, zone) => { setTLat(lat); setTLon(lon); setTZone(zone); },
      date: tDate, setDate: setTDate,
      time: tTime, setTime: setTTime,
      now: transitNow,
      data: transitData,
    },
  };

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
    const parsed = parseCivilDate(date());
    if (!parsed) {
      setError("Enter a valid proleptic Gregorian date as YYYY-MM-DD; 0000 is 1 BCE.");
      return false;
    }
    const { year, month, day } = parsed;
    const [hour, minute, second = 0] = time().split(":").map(Number);
    // Validate before hitting the backend, so bad/partial input gives a clear
    // message instead of a cryptic ephemeris error.
    const fields = [year, month, day, hour, minute, second, latitude(), longitude()];
    if (!fields.every((n) => Number.isFinite(n))) {
      setError("Please enter a valid date, time, and coordinates.");
      return false;
    }
    if (year <= 0 && !/^[+-]\d{1,2}(?::\d{2})?$/.test(timezone().trim())) {
      setError("For BCE dates, enter an explicit fixed UTC offset, such as +00:00 or +05:30.");
      return false;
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
        karaka_scheme: karakaScheme(),
      };
      const result = await invoke<ChartResponse>("cast_chart", { birth });
      setChart(result);
      setCastBirth(birth);
      // A stale per-card `lagna` rotation from a previous chart would rotate
      // the newly cast chart to a meaningless longitude — clear it everywhere.
      setDashboard((d) => ({
        ...d,
        workspaces: d.workspaces.map((ws) => ({
          ...ws,
          cards: ws.cards.map((c) =>
            c.type === "chart" && (c.config as { lagna?: number | null }).lagna != null
              ? { ...c, config: { ...c.config, lagna: null } }
              : c),
        })),
      }));
      setSheetOpen(false);
      return true;
    } catch (err) {
      setError(String(err));
      return false;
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
          arudhaMode: arudhaMode(),
          fontScale: fontScale(),
          karakaScheme: karakaScheme(),
          houseSystem: houseSystem(),
          workspaces: dashboard(),
        },
      });
    } catch {
      /* best-effort */
    }
  }

  function newChart() {
    setCurrentChartId(null);
    setName("");
    setCategory(null);
    setRoddenRating(null);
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
    const cat = category();
    const record: SavedChart = {
      id,
      name: name().trim() || place(),
      place: place(),
      date: date(),
      time: time(),
      timezone: timezone(),
      latitude: latitude(),
      longitude: longitude(),
      category: cat,
      roddenRating: roddenRating(),
    };
    try {
      // Register a brand-new category (e.g. typed on the birth sheet) so it
      // shows up as its own group and survives.
      if (cat && !categories().includes(cat)) {
        setCategories(
          await invoke<string[]>("save_categories", { categories: [...categories(), cat] }),
        );
      }
      setSavedCharts(await invoke<SavedChart[]>("save_chart", { chart: record }));
    } catch (err) {
      setError(String(err));
    }
  }

  async function openPicker() {
    try {
      const [charts, cats] = await Promise.all([
        invoke<SavedChart[]>("list_charts"),
        invoke<string[]>("list_categories"),
      ]);
      setSavedCharts(charts);
      setCategories(cats);
    } catch {
      setSavedCharts([]);
      setCategories([]);
    }
    setChartSearch("");
    setNewCategory("");
    setPickerOpen(true);
  }

  async function moveChartToCategory(chart: SavedChart, category: string | null) {
    try {
      setSavedCharts(
        await invoke<SavedChart[]>("save_chart", { chart: { ...chart, category } }),
      );
    } catch (err) {
      setError(String(err));
    }
  }

  async function addCategory() {
    const cat = newCategory().trim();
    if (!cat || categories().includes(cat)) {
      setNewCategory("");
      return;
    }
    try {
      setCategories(await invoke<string[]>("save_categories", { categories: [...categories(), cat] }));
      setNewCategory("");
    } catch (err) {
      setError(String(err));
    }
  }

  async function deleteCategory(cat: string) {
    try {
      setCategories(
        await invoke<string[]>("save_categories", {
          categories: categories().filter((c) => c !== cat),
        }),
      );
      // The backend resets affected charts to Uncategorized; refresh the list.
      setSavedCharts(await invoke<SavedChart[]>("list_charts"));
    } catch (err) {
      setError(String(err));
    }
  }

  async function renameCategory(oldName: string, next: string) {
    const nn = next.trim();
    setEditingCat(null);
    if (!nn || nn === oldName) return;
    try {
      setCategories(await invoke<string[]>("rename_category", { old: oldName, new: nn }));
      setSavedCharts(await invoke<SavedChart[]>("list_charts"));
    } catch (err) {
      setError(String(err));
    }
  }

  // Charts matching the search box (by name or place); empty query matches all.
  const chartMatches = (c: SavedChart) => {
    const q = chartSearch().trim().toLowerCase();
    return !q || c.name.toLowerCase().includes(q) || c.place.toLowerCase().includes(q);
  };
  const chartsInCategory = (cat: string | null) =>
    savedCharts().filter((c) => (c.category ?? null) === cat && chartMatches(c));

  function openSavedChart(c: SavedChart) {
    setName(c.name);
    setPlace(c.place);
    setDate(c.date);
    setTime(c.time);
    setTimezone(c.timezone);
    setLatitude(c.latitude);
    setLongitude(c.longitude);
    setCategory(c.category ?? null);
    setRoddenRating(parseRoddenRating(c.roddenRating));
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
    // Animate discrete mouse-wheel scrolling (WKWebView jumps otherwise).
    onCleanup(installSmoothWheel());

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
    listen<string>("menu-font-scale", (e) => {
      // Payload is the scale, e.g. "1.2". Only the display changes — no re-cast.
      setFontScale(Number(e.payload) || 1);
      saveSettings();
    });
    listen<string>("menu-karaka-scheme", (e) => {
      // Payload is "7" or "8"; the karakas are computed backend-side, so re-cast.
      setKarakaScheme(Number(e.payload) || 8);
      saveSettings();
      if (chart()) castChart();
    });

    // Available dasha systems (with their applicability conditions + base seed)
    // and the nakshatra list for the seed picker.
    try {
      setDashaList(await invoke<DashaScheme[]>("list_dashas"));
      setNakshatras(await invoke<string[]>("list_nakshatras"));
      setCategories(await invoke<string[]>("list_categories"));
      // Per-varga method labels (varga code → { number → label }).
      const vm = await invoke<{ varga: string; methods: [number, string, string][] }[]>(
        "list_varga_methods",
      );
      const names: Record<string, Record<number, string>> = {};
      const abbrs: Record<string, Record<number, string>> = {};
      for (const v of vm) {
        names[v.varga] = Object.fromEntries(v.methods.map(([n, label]) => [n, label]));
        abbrs[v.varga] = Object.fromEntries(v.methods.map(([n, , abbr]) => [n, abbr]));
      }
      setVargaMethodNames(names);
      setVargaMethodAbbrs(abbrs);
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
        arudhaMode?: string;
        fontScale?: number;
        karakaScheme?: number;
        houseSystem?: string;
        workspaces?: unknown;
      }>("load_settings");
      if (s.style === "north" || s.style === "south") setStyle(s.style);
      if (s.ayanamsa) setAyanamsa(s.ayanamsa);
      if (s.node) setNode(s.node);
      if (HOUSE_SYSTEMS.some(([id]) => id === s.houseSystem)) setHouseSystem(s.houseSystem!);
      if (s.vargaMethods) setVargaMethods(s.vargaMethods);
      if (s.arudhaMode === "sign" || s.arudhaMode === "degree") setArudhaMode(s.arudhaMode);
      if (typeof s.fontScale === "number" && s.fontScale > 0) setFontScale(s.fontScale);
      if (s.karakaScheme === 7 || s.karakaScheme === 8) setKarakaScheme(s.karakaScheme);
      setDashboard(parseDashboard(s.workspaces));
    } catch {
      /* defaults */
    } finally {
      loaded = true;
    }
    castChart();
  });

  const birthSummary = () =>
    `${name() ? name() + " · " : ""}${place()} · ${date()} ${time()} · ${timezone()}`;

  return (
    <ChartProvider value={chartCtx}>
    <div class="min-h-screen">
      <Show
        when={chart() || tab() === "ephemeris"}
        fallback={
          <div class="flex h-screen flex-col items-center justify-center gap-4 text-faint">
            <p>{loading() ? "Casting…" : "No chart yet."}</p>
            <div class="flex gap-2">
              <button class={BTN_PRIMARY} onClick={newChart}>New chart</button>
              <button class={BTN_SECONDARY} onClick={() => setTab("ephemeris")}>Ephemeris search</button>
            </div>
            <Show when={error()}>
              <p class="text-[0.84rem] text-error">{error()}</p>
            </Show>
          </div>
        }
      >
        {(_chart) => (
          <div class="flex flex-col gap-5 p-5">
            {/* Top-level content tabs. */}
            <div class="flex gap-1 overflow-x-auto border-b border-line">
              <For each={[["chart", "Chart"], ["tithi", "Tithi Pravesha"], ["compare", "Compare"], ["ephemeris", "Ephemeris"]] as const}>
                {([id, label]) => (
                  <button
                    class="-mb-px shrink-0 whitespace-nowrap border-b-2 px-4 py-2 text-[0.88rem] font-semibold"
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
              <div class="ml-auto flex items-center gap-1">
                {/* Workspace (layout) switcher — sub-navigation of the Chart tab,
                    grouped with the actions that operate on the current layout. */}
                <Show when={tab() === "chart"}>
                  <div class="mr-1 flex items-center gap-0.5 self-center rounded-lg bg-panel-2 p-0.5">
                    <For each={dashboard().workspaces}>
                      {(w) => (
                        <button
                          class="rounded-md px-2.5 py-1 text-[0.8rem] font-medium transition-colors"
                          classList={{
                            "bg-accent text-white shadow-[var(--shadow)]": dashboard().active === w.id,
                            "text-muted hover:text-fg": dashboard().active !== w.id,
                          }}
                          onClick={() => setDashboard({ ...dashboard(), active: w.id })}
                        >
                          {w.name}
                        </button>
                      )}
                    </For>
                  </div>
                </Show>
                <Show when={tab() === "chart"}>
                  <button
                    class="-mb-px border-b-2 border-transparent px-3 py-2 text-[0.88rem] text-muted hover:text-fg"
                    title="Edit birth data"
                    onClick={() => editBirth()}
                  >
                    ✎
                  </button>
                  <button
                    class="-mb-px border-b-2 border-transparent px-3 py-2 text-[0.88rem] text-muted hover:text-fg"
                    title="Reset this layout"
                    onClick={() => {
                      const def = defaultDashboard().workspaces.find((w) => w.id === dashboard().active)!;
                      updateWs(def);
                    }}
                  >
                    ⟲
                  </button>
                </Show>
                <Show when={tab() === "chart"}>
                  <button
                    class="-mb-px border-b-2 border-transparent px-3 py-2 text-[0.88rem] text-muted hover:text-fg"
                    classList={{ "text-accent": paletteOpen() }}
                    title="Add cards"
                    onClick={() => setPaletteOpen(!paletteOpen())}
                  >
                    🧰
                  </button>
                </Show>
              </div>
            </div>

            {/* Both tabs stay mounted (hidden, not unmounted) so their state
                — computed TP charts, panel selections — persists across switches. */}
            <div classList={{ hidden: tab() !== "chart" }}>
              <Show when={chart()} fallback={<p class="p-6 text-faint">No chart yet — File → New.</p>}>
                <Workspace workspace={activeWs()} onChange={updateWs} paletteOpen={paletteOpen()} />
              </Show>
            </div>

            <div classList={{ hidden: tab() !== "tithi" }}>
              <TithiPraveshaView
                birth={castBirth()}
                style={style()}
                dashaList={dashaList()}
                nakshatras={nakshatras()}
                vargaMethodCustom={vargaMethodCustom}
                vargaMethodLabel={vargaMethodLabel}
                vargaMethodAbbr={vargaMethodAbbr}
                onError={setError}
              />
            </div>

            <div classList={{ hidden: tab() !== "compare" }}>
              <CompareView
                categories={categories()}
                settings={() => ({ ayanamsa: ayanamsa(), node: node(), varga_methods: vargaMethods(), house_system: houseSystem() })}
                houseSystem={houseSystem}
              />
            </div>

            <div classList={{ hidden: tab() !== "ephemeris" }}>
              <EphemerisSearch ayanamsa={ayanamsa()} node={node()} nakshatras={nakshatras()} vargaMethods={vargaMethods()} vargaMethodLabel={vargaMethodLabel} />
            </div>
          </div>
        )}
      </Show>

      {/* Birth-data sheet. */}
      <Show when={sheetOpen()}>
        <BirthSheet
          editing={sheetEditing}
          name={name}
          setName={setName}
          category={category}
          setCategory={setCategory}
          categories={categories}
          roddenRating={roddenRating}
          setRoddenRating={setRoddenRating}
          place={place}
          onPlaceInput={onPlaceInput}
          suggestions={suggestions}
          selectCity={selectCity}
          date={date}
          setDate={setDate}
          time={time}
          setTime={setTime}
          timezone={timezone}
          setTimezone={setTimezone}
          dstWarning={() => dstWarning() ?? null}
          latitude={latitude}
          setLatitude={setLatitude}
          longitude={longitude}
          setLongitude={setLongitude}
          loading={loading}
          error={error}
          onCast={castChart}
          onSaveAndCast={async () => {
            if (await castChart()) await saveCurrentChart();
          }}
          onCancel={() => setSheetOpen(false)}
        />
      </Show>

      {/* Open-chart picker — searchable, grouped by category. */}
      <Show when={pickerOpen()}>
        <div class="fixed inset-0 z-[100] flex items-start justify-center bg-black/40 pt-[10vh]">
          <div class="flex max-h-[80vh] w-[460px] max-w-[92vw] flex-col gap-[0.8rem] rounded-2xl border border-line-strong bg-panel p-6 shadow-[var(--shadow)]">
            <h2 class="text-[1.15rem] font-semibold">Open chart</h2>
            <input
              type="search"
              class={INPUT}
              placeholder="Search by name or place…"
              value={chartSearch()}
              onInput={(e) => setChartSearch(e.currentTarget.value)}
            />
            <Show
              when={savedCharts().length > 0}
              fallback={
                <p class="my-[0.4rem] text-[0.88rem] text-muted">
                  No saved charts yet. Use File → Save Chart.
                </p>
              }
            >
              <div class="flex flex-col gap-2 overflow-x-hidden overflow-y-auto pr-1">
                {/* Every user category, then the implicit Uncategorized bucket. */}
                <For each={[...categories().map((c) => c as string | null), null]}>
                  {(cat) => (
                    <Show when={chartsInCategory(cat).length > 0 || (cat !== null && !chartSearch().trim())}>
                      <details open class="rounded-lg border border-line bg-panel-2">
                        <summary class="flex cursor-pointer items-center justify-between gap-2 px-2.5 py-1.5 text-[0.78rem] font-semibold text-muted select-none">
                          <Show
                            when={cat !== null && editingCat() === cat}
                            fallback={
                              <span>
                                {cat ?? UNCATEGORIZED}
                                <span class="ml-1.5 text-faint">{chartsInCategory(cat).length}</span>
                              </span>
                            }
                          >
                            <input
                              class={`${INPUT} h-7 flex-1 py-0`}
                              value={editCatName()}
                              onClick={(e) => e.preventDefault()}
                              onInput={(e) => setEditCatName(e.currentTarget.value)}
                              onKeyDown={(e) => {
                                if (e.key === "Enter") {
                                  e.preventDefault();
                                  renameCategory(cat as string, editCatName());
                                } else if (e.key === "Escape") {
                                  e.preventDefault();
                                  setEditingCat(null);
                                }
                              }}
                            />
                          </Show>
                          <Show when={cat !== null}>
                            <span class="flex shrink-0 items-center gap-1">
                              <Show
                                when={editingCat() === cat}
                                fallback={
                                  <>
                                    <button
                                      class="px-1 text-faint hover:text-accent"
                                      title="Rename category"
                                      onClick={(e) => {
                                        e.preventDefault();
                                        setEditCatName(cat as string);
                                        setEditingCat(cat as string);
                                      }}
                                    >
                                      ✎
                                    </button>
                                    <button
                                      class="px-1 text-faint hover:text-error"
                                      title="Delete category (charts move to Uncategorized)"
                                      onClick={(e) => {
                                        e.preventDefault();
                                        askConfirm(
                                          `Delete category "${cat}"? Its charts move to Uncategorized.`,
                                          () => deleteCategory(cat as string),
                                        );
                                      }}
                                    >
                                      ✕
                                    </button>
                                  </>
                                }
                              >
                                <button
                                  class="px-1 text-faint hover:text-accent"
                                  title="Save name"
                                  onClick={(e) => {
                                    e.preventDefault();
                                    renameCategory(cat as string, editCatName());
                                  }}
                                >
                                  ✓
                                </button>
                                <button
                                  class="px-1 text-faint hover:text-error"
                                  title="Cancel"
                                  onClick={(e) => {
                                    e.preventDefault();
                                    setEditingCat(null);
                                  }}
                                >
                                  ✕
                                </button>
                              </Show>
                            </span>
                          </Show>
                        </summary>
                        <ul class="flex flex-col gap-[0.2rem] p-1.5 pt-0">
                          <For
                            each={chartsInCategory(cat)}
                            fallback={<li class="px-2 py-1 text-[0.76rem] text-faint">Empty</li>}
                          >
                            {(c) => (
                              <li class="flex items-center gap-[0.35rem]">
                                <button
                                  class="flex min-w-0 flex-1 cursor-pointer flex-col gap-[0.1rem] rounded-lg border border-transparent px-[0.6rem] py-1.5 text-left text-fg hover:border-line hover:bg-panel"
                                  onClick={() => openSavedChart(c)}
                                >
                                  <span class="flex w-full items-baseline gap-[0.35rem]">
                                    <span class="min-w-0 truncate text-[0.88rem] font-semibold">{c.name}</span>
                                    <Show when={parseRoddenRating(c.roddenRating)}>
                                      {(r) => (
                                        <span
                                          class="shrink-0 rounded border border-line px-[0.25rem] text-[0.64rem] font-semibold text-faint"
                                          title={`Rodden ${r()} — ${roddenLabel(r())}`}
                                        >
                                          {r()}
                                        </span>
                                      )}
                                    </Show>
                                  </span>
                                  <span class="w-full truncate text-[0.76rem] text-muted tabular-nums">
                                    {c.place} · {c.date} {c.time}
                                  </span>
                                </button>
                                <select
                                  class={`${SELECT} max-w-[7.5rem] shrink-0`}
                                  title="Move to category"
                                  value={c.category ?? ""}
                                  onChange={(e) =>
                                    moveChartToCategory(c, e.currentTarget.value || null)
                                  }
                                >
                                  <option value="">{UNCATEGORIZED}</option>
                                  <For each={categories()}>
                                    {(cn) => <option value={cn}>{cn}</option>}
                                  </For>
                                </select>
                                <button
                                  class="w-7 shrink-0 cursor-pointer rounded-lg border border-transparent bg-transparent text-[1.1rem] text-faint hover:bg-panel hover:text-error"
                                  title="Delete chart"
                                  onClick={() =>
                                    askConfirm(`Delete chart "${c.name}"?`, () =>
                                      deleteSavedChart(c.id),
                                    )
                                  }
                                >
                                  ×
                                </button>
                              </li>
                            )}
                          </For>
                        </ul>
                      </details>
                    </Show>
                  )}
                </For>
              </div>
            </Show>
            {/* Create a new category. */}
            <form
              class="flex gap-[0.5rem]"
              onSubmit={(e) => {
                e.preventDefault();
                addCategory();
              }}
            >
              <input
                class={`flex-1 ${INPUT}`}
                placeholder="New category…"
                value={newCategory()}
                onInput={(e) => setNewCategory(e.currentTarget.value)}
              />
              <button type="submit" class={BTN_SECONDARY} disabled={!newCategory().trim()}>
                Add
              </button>
            </form>
            <div class="mt-[0.2rem] flex justify-end gap-[0.65rem]">
              <button type="button" class={BTN_SECONDARY} onClick={() => setPickerOpen(false)}>
                Close
              </button>
            </div>
          </div>
        </div>
      </Show>

      {/* Confirmation modal for destructive actions (delete chart/category). */}
      <Show when={confirmAction()}>
        {(c) => (
          <div class="fixed inset-0 z-[110] flex items-start justify-center bg-black/40 pt-[20vh]">
            <div class="flex w-[360px] max-w-[90vw] flex-col gap-[1rem] rounded-2xl border border-line-strong bg-panel p-6 shadow-[var(--shadow)]">
              <p class="text-[0.92rem] text-fg">{c().message}</p>
              <div class="flex justify-end gap-[0.65rem]">
                <button type="button" class={BTN_SECONDARY} onClick={() => setConfirmAction(null)}>
                  Cancel
                </button>
                <button
                  type="button"
                  class={`${BTN_SECONDARY} !border-error !text-error`}
                  onClick={() => {
                    c().onConfirm();
                    setConfirmAction(null);
                  }}
                >
                  Delete
                </button>
              </div>
            </div>
          </div>
        )}
      </Show>
    </div>
    </ChartProvider>
  );
}

export default App;
