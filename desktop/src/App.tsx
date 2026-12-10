import { createSignal, createEffect, createMemo, flush, onSettled, Show, For } from "solid-js";
import type { JSX } from "@solidjs/web";
import { createFetched } from "./lib/fetched";
import { nowInZone } from "./lib/nowInZone";
import { parsePrashnaPlace, prashnaMoment, type PrashnaPlace } from "./lib/prashna";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import "vedic-astrology-chart-solid/styles";
import "./App.css";
import { shiftBirthTime, formatOffset } from "./lib/rectify";
import { nodeWire } from "./lib/node";
import { calendarOf, type Calendar } from "./lib/calendar";
import { throttle } from "./lib/throttle";
import { latestOnly } from "./lib/latest";
import type {
  VargaChart,
  BirthPayload,
  ChartResponse,
  City,
  Style,
  DashaScheme,
  TithiPravesha,
  Tajaka,
  TajakaOpts,
  AnnualChart,
  ArudhaMode,
  DstWarning,
  TransitResponse,
} from "./lib/types";
import { installSmoothWheel } from "./lib/smoothWheel";
import { INPUT, SELECT, BTN_PRIMARY, BTN_SECONDARY, COMPUTE_BTN } from "./lib/ui";
import { parseRoddenRating, roddenLabel, type RoddenRating } from "./lib/rodden";
import { ChartProvider, type ChartCtx } from "./chart/ChartContext";
import { BirthSheet } from "./components/BirthSheet";
import { SpecialPointsDialog } from "./components/SpecialPointsDialog";
import { MenuBar } from "./components/MenuBar";
import {
  clearRotations,
  defaultDashboard,
  defaultTpDashboard,
  defaultTajakaDashboard,
  defaultMiscDashboard,
  jhoraDashaPresets,
  parseDashboard,
  type Dashboard,
  type Workspace as WS,
} from "./workspace/layout";
import { Workspace } from "./workspace/Workspace";
import { WorkspaceMenu } from "./workspace/WorkspaceMenu";
import { toast, Toaster } from "./lib/toast";
import { checkForUpdates } from "./lib/updates";
import { CompareView } from "./compare/CompareView";
import { ProgressionView } from "./misc/ProgressionView";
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
  /** "Julian" when the date is written in the Julian calendar; else Gregorian. */
  calendar?: string | null;
};

const UNCATEGORIZED = "Uncategorized";

/** An annual-chart tab (Tithi Pravesha, Tajaka): a year bar that casts the
 * annual chart with the backend `command`, then the same card workspace as the Chart tab, fed
 * by a chart context for the annual moment. Every card — wheels, positions,
 * the dasha with its conditional-dasha checks, deities — reads the annual
 * chart, and the dashas consolidate into the annual year. */
/** The workspace tabs whose card layouts are saved. */
type LayoutTab = "chart" | "tithi" | "tajaka" | "misc";

function AnnualView<T extends AnnualChart>(props: {
  label: string;
  natal: ChartCtx;
  dashboard: Dashboard;
  /** Takes an update of the current dashboard (a signal setter). */
  onDashboard: (update: (d: Dashboard) => Dashboard) => void;
  paletteOpen: boolean;
  /** The backend command that casts the annual chart from `{ birth, year }`. */
  command: string;
  /** Further arguments to it (calculation options); a change recasts. */
  args?: () => Record<string, unknown>;
  /** Option controls shown in the year bar. */
  controls?: JSX.Element;
  /** The one-line description of the cast annual chart. */
  summary: (a: T) => JSX.Element;
  /** An optional second line under the year bar. */
  details?: (a: T) => JSX.Element;
  /** Completed years, when the chart supports Mudda-seeded dashas (Tajaka). */
  muddaYears?: (a: T) => number;
  /** Changes when another chart is opened or started; the tab then waits for Compute again. */
  chartKey: number;
}) {
  const [year, setYear] = createSignal(new Date().getFullYear());
  // Nothing is cast until Compute is pressed for the current chart; after
  // that the tab stays live for it. Casts are tagged with the chart they were
  // for, so a previous chart's result never shows.
  const [computedFor, setComputedFor] = createSignal<number | null>(null);
  const computed = () => computedFor() === props.chartKey;
  const [cast, setCast] = createSignal<{ key: number; a: T } | null>(null);
  const annual = () => {
    const c = cast();
    return computed() && c?.key === props.chartKey ? c.a : null;
  };
  const [loading, setLoading] = createSignal(false);

  const natalBirth = () => props.natal.castBirth();
  // A birth payload for the annual instant (same place/settings, new date).
  const annualBirth = createMemo<BirthPayload | null>(() => {
    const a = annual();
    const b = natalBirth();
    return a && b ? { ...b, ...a.parts } : null;
  });

  // A slower earlier cast (rapid rectification nudges) must not overwrite a
  // newer one when it resolves.
  let seq = 0;
  async function calculate(key: number, request: Record<string, unknown>) {
    const mine = ++seq;
    setLoading(true);
    try {
      const a = await invoke<T>(props.command, request);
      if (mine === seq) setCast({ key, a });
    } catch (err) {
      if (mine === seq) props.natal.setError(String(err));
    } finally {
      // A superseded request leaves the newer one's loading state alone.
      if (mine === seq) setLoading(false);
    }
  }
  const stepYear = (d: number) => setYear(year() + d);

  // Recast whenever the natal chart changes — a new chart, a rectification
  // nudge, or a varga-method / ayanamsa change (all re-cast, changing `birth`)
  // — or the year or an option changes. Tab switches change neither.
  createEffect(
    () => {
      const birth = natalBirth();
      return computed() && birth ? { key: props.chartKey, request: { birth, year: year(), ...props.args?.() } } : null;
    },
    (req) => {
      if (req) void calculate(req.key, req.request);
    },
  );

  const ctx: ChartCtx = {
    ...props.natal,
    chart: () => annual()?.chart ?? null,
    castBirth: annualBirth,
    annualDays: () => annual()?.yearLengthDays ?? null,
    mudda: () => {
      const a = annual();
      const natal = natalBirth();
      return a && natal && props.muddaYears ? { natal, years: props.muddaYears(a) } : null;
    },
    birthSummary: () => {
      const a = annual();
      return a ? `${props.label} ${a.year} · ${a.moment}` : props.natal.birthSummary();
    },
  };

  const activeWs = () => props.dashboard.workspaces.find((w) => w.id === props.dashboard.active)!;
  const updateWs = (ws: WS) =>
    props.onDashboard((d) => ({ ...d, workspaces: d.workspaces.map((w) => (w.id === ws.id ? ws : w)) }));

  const STEP = "rounded-md px-2 py-1 text-[0.85rem] text-muted hover:bg-panel-2 hover:text-fg disabled:opacity-40";

  return (
    <div class="flex flex-col gap-3">
      {/* Year bar: step or type a year; the annual chart recasts on change. */}
      <div class="flex flex-wrap items-center gap-x-4 gap-y-2">
        <div class="flex items-center gap-0.5 rounded-lg bg-panel-2 p-0.5">
          <button class={STEP} title="Previous year" disabled={loading()} onClick={() => stepYear(-1)}>
            ◀
          </button>
          <input
            class="w-[4.5rem] rounded-md border border-line bg-panel px-2 py-1 text-center text-[0.88rem] font-semibold tabular-nums text-fg"
            type="number"
            value={year()}
            onChange={(e) => {
              const y = Number(e.currentTarget.value);
              if (Number.isFinite(y)) setYear(y);
            }}
          />
          <button class={STEP} title="Next year" disabled={loading()} onClick={() => stepYear(1)}>
            ▶
          </button>
        </div>
        {props.controls}
        <Show
          when={annual()}
          fallback={
            <Show
              when={computed()}
              fallback={
                <button class={COMPUTE_BTN} onClick={() => setComputedFor(props.chartKey)}>
                  Compute
                </button>
              }
            >
              <span class="text-[0.82rem] text-faint">{loading() ? "Casting…" : "No annual chart yet."}</span>
            </Show>
          }
        >
          {(a) => <p class={["text-[0.82rem] text-muted", { "opacity-60": loading() }]}>{props.summary(a())}</p>}
        </Show>
      </div>
      <Show when={props.details && annual()}>
        {(a) => <div class={{ "opacity-60": loading() }}>{props.details!(a())}</div>}
      </Show>

      <Show when={annual()}>
        <ChartProvider value={ctx}>
          <Workspace
            workspace={activeWs()}
            onChange={updateWs}
            paletteOpen={props.paletteOpen}
            lookup={(id) => props.dashboard.workspaces.find((w) => w.id === id)}
          />
        </ChartProvider>
      </Show>
    </div>
  );
}

/** JHora's Tajaka calculation options, as compact selects in the year bar. */
function TajakaControls(p: { opts: TajakaOpts; onOpts: (o: TajakaOpts) => void }) {
  const pick = <K extends keyof TajakaOpts>(key: K, choices: [TajakaOpts[K], string][], title: string) => (
    <select
      class={SELECT}
      title={title}
      onChange={(e) => p.onOpts({ ...p.opts, [key]: e.currentTarget.value as TajakaOpts[K] })}
    >
      <For each={choices}>
        {([v, label]) => (
          <option value={v} selected={p.opts[key] === v}>
            {label}
          </option>
        )}
      </For>
    </select>
  );
  return (
    <div class="flex flex-wrap items-center gap-1.5">
      {pick(
        "solarYear",
        [
          ["tropical", "Tropical year · 365.24219 d"],
          ["sidereal", "Sidereal year · 365.25636 d"],
        ],
        "Which return starts the year: the Sun's tropical or sidereal longitude",
      )}
      {pick(
        "motion",
        [
          ["exact", "Exact solar motion"],
          ["mean", "Mean solar motion"],
        ],
        "Exact: the true Sun's return. Mean: birth plus whole mean years",
      )}
      {pick(
        "muntha",
        [
          ["varga", "Muntha per varga"],
          ["rasi", "Rasi Muntha in all vargas"],
        ],
        "Muntha from each varga chart's own lagna, or the rasi Muntha's sign in every varga",
      )}
    </div>
  );
}

/** The five Tajaka office-bearers (Pancha-adhikaris), the year lord chosen
 * from them, and the seven planets' Tajaka strengths. */
function OfficeBearers(p: { t: Tajaka }) {
  const ob = () => p.t.officeBearers;
  const items = (): [string, string, string][] => [
    ["Muntha lord", ob().munthaLord, `Lord of the Muntha (${p.t.muntha})`],
    ["Janma lagna lord", ob().janmaLagnaLord, "Lord of the natal lagna"],
    ["Varsha lagna lord", ob().varshaLagnaLord, "Lord of the annual lagna"],
    ["Tri-rasi lord", ob().triRasiLord, `Tri-rasi lord of the annual lagna (${ob().day ? "day" : "night"})`],
    [
      ob().day ? "Dina lord" : "Ratri lord",
      ob().dinaRatriLord,
      ob().day ? "Day chart: lord of the Sun's sign" : "Night chart: lord of the Moon's sign",
    ],
  ];
  return (
    <div class="flex flex-wrap items-center gap-1.5">
      <span class="mr-1 text-[0.72rem] font-semibold uppercase tracking-[0.04em] text-faint">
        Office-bearers · {ob().day ? "day" : "night"} chart
      </span>
      <For each={items()}>
        {([label, graha, title]) => (
          <span
            class={[
              "rounded-md px-2 py-1 text-[0.76rem]",
              {
                "bg-accent-soft text-accent ring-1 ring-accent": graha === p.t.yearLord,
                "bg-panel-2 text-muted": graha !== p.t.yearLord,
              },
            ]}
            title={graha === p.t.yearLord ? `${title} — year lord` : title}
          >
            {label} <b class={graha === p.t.yearLord ? "text-accent" : "text-fg"}>{graha}</b>
          </span>
        )}
      </For>
      <span
        class="ml-1 rounded-md bg-accent px-2 py-1 text-[0.76rem] font-semibold text-white"
        title="Year lord (Varsheshvara): the strongest office-bearer by Pancha Vargeeya Bala that aspects the annual lagna; if none aspects it, the strongest of all"
      >
        {p.t.month ? "Month lord" : "Year lord"} {p.t.yearLord}
      </span>
      <details class="w-full">
        <summary class="cursor-pointer text-[0.72rem] font-semibold text-faint select-none">Tajaka strengths</summary>
        <table class="mt-1.5 text-[0.78rem] tabular-nums">
          <thead class="text-[0.68rem] uppercase tracking-[0.04em] text-faint">
            <tr>
              <th class="pr-4 text-left font-semibold">Planet</th>
              <th class="pr-4 text-right font-semibold" title="House from the annual lagna">
                House
              </th>
              <th class="pr-4 text-right font-semibold" title="Pancha Vargeeya Bala (0–20)">
                Pancha-vargeeya
              </th>
              <th class="pr-4 text-left font-semibold">Class</th>
              <th class="pr-4 text-right font-semibold" title="Harsha Bala (0–20)">
                Harsha
              </th>
              <th class="text-left font-semibold" title="Tajaka aspect on the annual lagna">
                Aspects lagna
              </th>
            </tr>
          </thead>
          <tbody>
            <For each={p.t.strengths}>
              {(s) => (
                <tr
                  class={{ "font-semibold text-accent": s.graha === p.t.yearLord, "text-fg": s.graha !== p.t.yearLord }}
                >
                  <td class="pr-4">{s.graha}</td>
                  <td class="pr-4 text-right">{s.house}</td>
                  <td class="pr-4 text-right">{s.panchaVargeeya.toFixed(2)}</td>
                  <td class="pr-4 text-muted">{PVB_CLASS[s.panchaVargeeyaClass]}</td>
                  <td class="pr-4 text-right">
                    {s.harsha} <span class="text-muted">{HARSHA_CLASS[s.harsha / 5]}</span>
                  </td>
                  <td class="text-muted">{s.aspectsLagna ? "yes" : "—"}</td>
                </tr>
              )}
            </For>
          </tbody>
        </table>
      </details>
    </div>
  );
}

/** JHora's labels for the Pancha Vargeeya Bala classes. */
const PVB_CLASS = ["Weak", "Ordinary", "Powerful", "Very Strong", "Extraordinary"];
/** JHora's labels for Harsha Bala (0, 5, 10, 15, 20). */
const HARSHA_CLASS = ["Nil", "Little", "Average", "Full", "Excess"];

function App() {
  // Birth data.
  const [name, setName] = createSignal("");
  const [place, setPlace] = createSignal("New Delhi, Delhi, India");
  // The app opens on a chart of this moment in New Delhi.
  const opening = nowInZone("Asia/Kolkata");
  const [date, setDate] = createSignal(opening.date);
  const [time, setTime] = createSignal(`${opening.time}:00`);
  const [timezone, setTimezone] = createSignal("Asia/Kolkata");
  // The calendar the birth date is written in (Julian for historical charts).
  const [calendar, setCalendar] = createSignal<Calendar>("Gregorian");
  // Marks a date shown in the chart's Julian calendar (transits stay Gregorian).
  const julianTag = () => (calendar() === "Julian" ? " (Julian)" : "");
  const [latitude, setLatitude] = createSignal(28.6139);
  const [longitude, setLongitude] = createSignal(77.209);
  // Where Prashna charts are cast: the last place one was cast for.
  const [prashnaPlace, setPrashnaPlace] = createSignal<PrashnaPlace | null>(null);
  // A city picked in the New chart sheet since it opened: a Prashna uses it
  // instead of the remembered place.
  const [sheetCityPicked, setSheetCityPicked] = createSignal(false);

  // Display + navigation.
  const [style, setStyle] = createSignal<Style>("north");
  const [ayanamsa, setAyanamsa] = createSignal("Lahiri");
  const [node, setNode] = createSignal("Mean");
  // The rectified node's position, per-mille from mean (0) to true (1000);
  // used when `node` is "Custom". Kept when switching to Mean/True and back.
  const [nodeBlend, setNodeBlend] = createSignal(0);
  // Jaimini chara-karaka scheme: 7 or 8 karakas (default 8).
  const [karakaScheme, setKarakaScheme] = createSignal(8);
  // JHora calculation preferences chosen from the Calculation menu (key → value).
  const [calcPrefs, setCalcPrefs] = createSignal<Record<string, number>>({});
  // Bhava arudha display method: sign-level counting vs degree-precise (PVR).
  const [arudhaMode, setArudhaMode] = createSignal<ArudhaMode>("degree");
  // Chart text size multiplier (drives the --vedic-font-scale CSS variable).
  const [fontScale, setFontScale] = createSignal(1);
  // Chart colours (View → Chart Theme): applied through a data attribute that
  // App.css keys the themes on. "light" keeps the chart's own colours.
  const [chartTheme, setChartTheme] = createSignal("light");
  // View → Dasha Style (app-wide) and the list style's depth.
  const [dashaStyle, setDashaStyle] = createSignal<"tree" | "list">("tree");
  const [dashaListDepth, setDashaListDepth] = createSignal(3);
  createEffect(chartTheme, (t) => {
    if (t === "light") delete document.documentElement.dataset.chartTheme;
    else document.documentElement.dataset.chartTheme = t;
  });
  const [outerPlanets, setOuterPlanets] = createSignal(false);
  // Special lagnas / upagrahas drawn on every chart, and their picker.
  const [specialPoints, setSpecialPoints] = createSignal<string[]>([]);
  const [pointsOpen, setPointsOpen] = createSignal(false);
  // Chart labels (View menu): nakshatras instead of signs, chara karakas.
  const [chartNakshatras, setChartNakshatras] = createSignal(false);
  const [chartKarakas, setChartKarakas] = createSignal(false);
  // Planet glyphs instead of two-letter names (View menu).
  const [planetSymbols, setPlanetSymbols] = createSignal(false);
  // Per-varga calculation method (varga code → method number); default 1.
  const [vargaMethods, setVargaMethods] = createSignal<Record<string, number>>({});
  // varga code → { method number → label }, from list_varga_methods.
  const [vargaMethodNames, setVargaMethodNames] = createSignal<Record<string, Record<number, string>>>({});
  // varga code → { method number → short badge code }, from list_varga_methods.
  const [vargaMethodAbbrs, setVargaMethodAbbrs] = createSignal<Record<string, Record<number, string>>>({});
  // A varga shows a method badge only when a non-default (≠ 1) method is active.
  const vargaMethodCustom = (code: string) => (vargaMethods()[code] ?? 1) !== 1;
  const vargaMethodLabel = (code: string) => vargaMethodNames()[code]?.[vargaMethods()[code] ?? 1] ?? "";
  // The short badge code for the active method (full name lives in the tooltip).
  const vargaMethodAbbr = (code: string) => vargaMethodAbbrs()[code]?.[vargaMethods()[code] ?? 1] ?? "";
  // Available dasha schemes (name + condition + default seed) and the nakshatra
  // list for the seed dropdown; the DashaPanel component owns per-chart state.
  const [dashaList, setDashaList] = createSignal<DashaScheme[]>([]);
  const [nakshatras, setNakshatras] = createSignal<string[]>([]);
  // The exact birth payload used for the current chart — reused for dasha
  // drill-down so sub-periods are computed against the same moment.
  const [castBirth, setCastBirth] = createSignal<BirthPayload | null>(null);
  // Birth-time rectification: seconds added to the recorded time when casting,
  // held apart from the birth data until applied.
  const [rectOffset, setRectOffset] = createSignal(0);
  // The wall-clock date/time actually cast (recorded time + rectification).
  const castMoment = () => shiftBirthTime(date(), time(), rectOffset(), calendar()) ?? { date: date(), time: time() };

  // Chart-tab workspace canvas: a set of draggable cards per workspace.
  const [dashboard, setDashboard] = createSignal<Dashboard>(defaultDashboard());
  const [paletteOpen, setPaletteOpen] = createSignal(false);
  const activeWs = () => dashboard().workspaces.find((w) => w.id === dashboard().active)!;
  const updateWs = (ws: WS) =>
    setDashboard((d) => ({ ...d, workspaces: d.workspaces.map((w) => (w.id === ws.id ? ws : w)) }));
  // The Tithi Pravesha tab's own card layout (same cards, annual chart).
  const [tpDashboard, setTpDashboard] = createSignal<Dashboard>(defaultTpDashboard());
  // The Tajaka tab's card layout and its calculation options (JHora's
  // defaults: exact solar motion, tropical year, Muntha per varga).
  const [tajakaDashboard, setTajakaDashboard] = createSignal<Dashboard>(defaultTajakaDashboard());
  const [tajakaOpts, setTajakaOpts] = createSignal<TajakaOpts>({
    motion: "exact",
    solarYear: "tropical",
    muntha: "varga",
  });
  // The Progressions tab's card layout.
  const [miscDashboard, setMiscDashboard] = createSignal<Dashboard>(defaultMiscDashboard());
  // 0 = the annual chart; 1–11 = that year's monthly charts.
  const [tajakaMonth, setTajakaMonth] = createSignal(0);

  // Scale all chart label fonts by setting the CSS variable the chart
  // component reads (custom properties inherit, so this covers every chart).
  createEffect(fontScale, (s) => {
    document.documentElement.style.setProperty("--vedic-font-scale", String(s));
  });

  // Card layouts are saved explicitly (Save layout); these are the last saved
  // copies, per workspace tab, which settings.json holds and ⟲ returns to.
  const [savedLayouts, setSavedLayouts] = createSignal<Record<LayoutTab, Dashboard>>({
    chart: defaultDashboard(),
    tithi: defaultTpDashboard(),
    tajaka: defaultTajakaDashboard(),
    misc: defaultMiscDashboard(),
  });
  // Persist the Tajaka options as they change (not the layouts).
  let loaded = false;
  let saveTimer: number | undefined;
  createEffect(
    () => tajakaOpts(),
    () => {
      if (!loaded) return; // don't persist until the startup load has applied
      clearTimeout(saveTimer);
      saveTimer = setTimeout(() => saveSettings(), 400) as unknown as number;
    },
  );

  const [sheetOpen, setSheetOpen] = createSignal(false);
  // Whether the birth sheet is editing the current chart (vs. creating a new one).
  const [sheetEditing, setSheetEditing] = createSignal(false);
  // Live DST-ambiguity check for the birth sheet: re-runs as the date/time/zone
  // fields change. Null for reliable zones/eras and unparsable partial input.
  const dstWarning = createFetched(
    () => (sheetOpen() ? { tz: timezone(), d: date(), t: time(), cal: calendar() } : null),
    async ({ tz, d, t, cal }) => {
      const [year, month, day] = d.split("-").map(Number);
      const [hour, minute, second = 0] = t.split(":").map(Number);
      if (![year, month, day, hour, minute].every(Number.isFinite)) return null;
      return await invoke<DstWarning | null>("check_dst_warning", {
        timezone: tz,
        year,
        month,
        day,
        hour,
        minute,
        second: second || 0,
        calendar: cal,
      });
    },
  );
  function editBirth() {
    applyRectification();
    setSheetEditing(true);
    setSheetOpen(true);
  }
  const [pickerOpen, setPickerOpen] = createSignal(false);
  const [savedCharts, setSavedCharts] = createSignal<SavedChart[]>([]);
  const [categories, setCategories] = createSignal<string[]>([]);
  // Whether `categories` holds the real list. If loading it failed, saving a
  // list built from it would overwrite categories.json with a partial one (and
  // the backend then moves charts in the missing categories to Uncategorized).
  const [categoriesLoaded, setCategoriesLoaded] = createSignal(false);
  const loadCategories = async () => {
    try {
      setCategories(await invoke<string[]>("list_categories"));
      setCategoriesLoaded(true);
    } catch (err) {
      // A later failure (the file became unreadable) also blocks saves.
      setCategoriesLoaded(false);
      throw err;
    }
  };
  const saveCategories = async (list: string[]) => {
    if (!categoriesLoaded()) throw new Error("Your categories couldn't be loaded, so they can't be changed right now.");
    return invoke<string[]>("save_categories", { categories: list });
  };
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
  const askConfirm = (message: string, onConfirm: () => void) => setConfirmAction({ message, onConfirm });
  const [currentChartId, setCurrentChartId] = createSignal<string | null>(null);
  // Bumped when a chart is opened or a new one started: the Tithi Pravesha,
  // Tajaka and Progressions tabs then wait for Compute again.
  const [chartKey, setChartKey] = createSignal(0);
  const [suggestions, setSuggestions] = createSignal<City[]>([]);
  const [chart, setChart] = createSignal<ChartResponse | null>(null);
  const [tab, setTab] = createSignal<"chart" | "tithi" | "tajaka" | "misc" | "compare" | "ephemeris">("chart");
  // The tabs that show a card workspace (and its tab-bar tools).
  const workspaceTab = () => tab() === "chart" || tab() === "tithi" || tab() === "tajaka" || tab() === "misc";
  const [error, setError] = createSignal<string | null>(null);
  const [loading, setLoading] = createSignal(false);

  let searchTimer: ReturnType<typeof setTimeout> | undefined;

  const vargaByCode = (c: ChartResponse, code: string): VargaChart | undefined => c.vargas.find((v) => v.code === code);

  const changeArudhaMode = (m: ArudhaMode) => {
    setArudhaMode(m);
    flush();
    saveSettings();
  };
  // --- Transit (gochara) state, shared by the Transit table + chart cards. ---
  // Each field defaults to the natal chart's place and to "now" there, and is
  // reset to those whenever a (new) chart is cast. They are writable derived
  // signals, so the reset lands in the same flush as the chart, with no effect
  // relaying it a frame later. Keyed on place and day only, so nudging the
  // birth time (rectification) leaves the transit moment alone.
  const transitHome = createMemo(
    () => {
      const b = castBirth();
      if (!b) return null;
      const key = `${b.latitude},${b.longitude},${b.timezone},${b.year}-${b.month}-${b.day}`;
      return { key, place: place(), lat: b.latitude, lon: b.longitude, zone: b.timezone };
    },
    { equals: (a, b) => a?.key === b?.key },
  );
  // "Now" in the home zone, read once per reset so the date and time agree.
  const homeNow = createMemo(() => {
    const h = transitHome();
    return h ? nowInZone(h.zone) : null;
  });
  const [tPlace, setTPlace] = createSignal(() => transitHome()?.place ?? "");
  const [tLat, setTLat] = createSignal(() => transitHome()?.lat ?? 0);
  const [tLon, setTLon] = createSignal(() => transitHome()?.lon ?? 0);
  const [tZone, setTZone] = createSignal(() => transitHome()?.zone ?? "+00:00");
  const [tDate, setTDate] = createSignal(() => homeNow()?.date ?? "");
  const [tTime, setTTime] = createSignal(() => homeNow()?.time ?? "");
  const transitNow = () => {
    const n = nowInZone(tZone());
    setTDate(n.date);
    setTTime(n.time);
  };
  const transitData = createFetched(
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

  const chartCtx: ChartCtx = {
    chart,
    castBirth,
    natalJd: () => chart()?.jdUt ?? null,
    place,
    style,
    arudhaMode,
    outerPlanets,
    specialPoints,
    chartNakshatras,
    chartKarakas,
    planetSymbols,
    vargaMethods,
    calcPrefs,
    nakshatras,
    dashaList,
    vargaByCode,
    vargaMethodCustom,
    vargaMethodLabel,
    vargaMethodAbbr,
    editBirth,
    // A card's failure: the inline error only shows before a chart exists.
    setError: (e) => {
      setError(e);
      if (e) toast(e, { kind: "error" });
    },
    birthSummary: () => birthSummary(),
    nodeCtl: { node, blend: nodeBlend, setBlend: (p) => setBlend(p) },
    dashaView: {
      style: dashaStyle,
      depth: dashaListDepth,
      setDepth: (d) => {
        setDashaListDepth(d);
        flush();
        saveSettings();
      },
    },
    rectify: {
      offset: rectOffset,
      setOffset: (offset) => nudgeOffset(offset),
      castMoment: () => `${castMoment().date} ${castMoment().time}`,
      apply: () => applyRectification(),
    },
    transit: {
      place: tPlace,
      setPlace: setTPlace,
      lat: tLat,
      lon: tLon,
      zone: tZone,
      setLocation: (lat, lon, zone) => {
        setTLat(lat);
        setTLon(lon);
        setTZone(zone);
      },
      date: tDate,
      setDate: setTDate,
      time: tTime,
      setTime: setTTime,
      now: () => transitNow(),
      data: transitData,
    },
  };

  // Only the newest search's results show.
  const citySearch = latestOnly();
  function onPlaceInput(value: string) {
    setPlace(value);
    if (searchTimer) clearTimeout(searchTimer);
    if (value.trim().length < 2) {
      citySearch.cancel();
      setSuggestions([]);
      return;
    }
    searchTimer = setTimeout(async () => {
      const isLatest = citySearch();
      const found = await invoke<City[]>("search_cities", { query: value, limit: 8 }).catch(() => []);
      if (isLatest()) setSuggestions(found);
    }, 180);
  }

  function selectCity(c: City) {
    setPlace(c.label);
    setLatitude(c.latitude);
    setLongitude(c.longitude);
    setTimezone(c.timezone);
    setSuggestions([]);
    setSheetCityPicked(true);
  }

  /** Fold the rectification offset into the birth date/time fields (save the
   * chart to persist it). The cast moment is unchanged, so no re-cast. */
  function applyRectification() {
    if (!rectOffset()) return;
    const m = castMoment();
    setDate(m.date);
    setTime(m.time);
    setRectOffset(0);
    clearTimeout(rectTimer); // same moment — nothing to re-cast
  }
  // Nudge the rectification offset and re-cast, debounced so a burst of clicks
  // or key repeats casts once. Applying or opening a chart sets the offset
  // without this, as nothing needs re-casting.
  let rectTimer: number | undefined;
  const nudgeOffset = (offset: number) => {
    setRectOffset(offset);
    if (!chart()) return;
    clearTimeout(rectTimer);
    rectTimer = setTimeout(() => castChart({ rectify: true }), 120) as unknown as number;
  };

  // The rectified-node slider: switches the node to Custom (ticking the menu),
  // then saves and re-casts throughout the drag (throttled, with a final cast
  // for where it stops), so Rahu/Ketu move as the slider moves.
  const recastNode = throttle(() => {
    saveSettings();
    if (chart()) castChart({ rectify: true });
  }, 120);
  const setBlend = (permille: number) => {
    setNodeBlend(Math.min(1000, Math.max(0, Math.round(permille))));
    if (node() !== "Custom") {
      setNode("Custom");
      void invoke("check_node_menu", { node: "Custom" });
    }
    flush(); // apply the setters before the cast reads them
    recastNode();
  };

  // `[ ]` nudge the birth time ±1s, `{ }` ±1m — on the chart tabs, outside
  // text fields. Bound here once, not per rectify card: both tabs' cards stay
  // mounted, so a per-card binding would nudge twice.
  const onRectifyKey = (e: KeyboardEvent) => {
    if (!workspaceTab()) return;
    // Not with a modifier (Cmd+[ / Cmd+] are back/forward), and not behind an
    // open dialog, where it would re-cast while the birth data is being edited.
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    if (sheetOpen() || pickerOpen() || pointsOpen() || confirmAction()) return;
    const el = e.target as HTMLElement | null;
    if (el && (["INPUT", "TEXTAREA", "SELECT"].includes(el.tagName) || el.isContentEditable)) return;
    const d = ({ "[": -1, "]": 1, "{": -60, "}": 60 } as Record<string, number>)[e.key];
    if (d === undefined) return;
    e.preventDefault();
    nudgeOffset(rectOffset() + d);
  };

  // The dashboard the visible workspace tab shows, and its setter.
  const currentDash = (): [Dashboard, (d: Dashboard) => void] =>
    tab() === "tithi"
      ? [tpDashboard(), setTpDashboard]
      : tab() === "tajaka"
        ? [tajakaDashboard(), setTajakaDashboard]
        : tab() === "misc"
          ? [miscDashboard(), setMiscDashboard]
          : [dashboard(), setDashboard];
  // ⟲: reset the visible layout to its default, with an Undo.
  const [spinning, setSpinning] = createSignal(false);
  const TOOL = "grid h-8 w-8 place-items-center rounded-lg text-muted hover:bg-panel-2 hover:text-fg active:bg-line";
  // The visible workspace tab's key into the saved layouts.
  const layoutTab = (): LayoutTab =>
    tab() === "tithi" ? "tithi" : tab() === "tajaka" ? "tajaka" : tab() === "misc" ? "misc" : "chart";
  const liveLayout = (k: LayoutTab) =>
    k === "tithi" ? tpDashboard() : k === "tajaka" ? tajakaDashboard() : k === "misc" ? miscDashboard() : dashboard();
  // Unsaved: the workspaces differ from the last save (switching between
  // workspaces doesn't count).
  // Rotations are per chart and never saved, so they don't count as a change.
  const unsaved = (k: LayoutTab) =>
    JSON.stringify(clearRotations(liveLayout(k)).workspaces) !==
    JSON.stringify(clearRotations(savedLayouts()[k]).workspaces);
  function saveLayout() {
    const k = layoutTab();
    setSavedLayouts((sv) => ({ ...sv, [k]: clearRotations(liveLayout(k)) }));
    flush();
    void saveSettings();
    toast("Layout saved", { kind: "success" });
  }
  // ⟲: back to the last saved layout, with an Undo.
  function resetLayout() {
    if (!unsaved(layoutTab())) return;
    const [before, set] = currentDash();
    const saved = savedLayouts()[layoutTab()];
    // Stay on the current workspace if the save has it.
    set({ ...saved, active: saved.workspaces.some((w) => w.id === before.active) ? before.active : saved.active });
    setSpinning(false);
    requestAnimationFrame(() => setSpinning(true));
    setTimeout(() => setSpinning(false), 600);
    toast("Back to the saved layout", { action: { label: "Undo", run: () => set(before) } });
  }

  // Each cast takes a ticket; a slower earlier cast (rapid rectification
  // nudges) must not overwrite a newer one when it resolves.
  let castSeq = 0;
  /** `rectify`: a re-cast for a time nudge — keep per-card chart rotations. */
  async function castChart(opts: { rectify?: boolean } = {}) {
    setError(null);
    const m = castMoment();
    const [year, month, day] = m.date.split("-").map(Number);
    const [hour, minute, second = 0] = m.time.split(":").map(Number);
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
    // This cast's ticket: only the newest cast may show its result, error or
    // loading state.
    const mine = ++castSeq;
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
        calendar: calendar(),
        ayanamsa: ayanamsa(),
        node: nodeWire(node(), nodeBlend()),
        varga_methods: vargaMethods(),
        karaka_scheme: karakaScheme(),
        calc: calcPrefs(),
      };
      const result = await invoke<ChartResponse>("cast_chart", { birth });
      if (mine !== castSeq) return;
      setChart(result);
      setCastBirth(birth);
      if (opts.rectify) return;
      // A stale per-card `lagna` rotation from a previous chart would rotate
      // the newly cast chart to a meaningless longitude — clear it on every tab.
      setDashboard(clearRotations);
      setTpDashboard(clearRotations);
      setTajakaDashboard(clearRotations);
      setMiscDashboard(clearRotations);
      setSheetOpen(false);
    } catch (err) {
      // A superseded cast's failure is moot: a newer one is in flight or done.
      if (mine !== castSeq) return;
      setError(String(err));
      // The birth sheet shows its own errors; otherwise nothing on screen would.
      if (!sheetOpen()) toast(`Couldn't cast the chart: ${err}`, { kind: "error" });
    } finally {
      if (mine === castSeq) setLoading(false);
    }
  }

  async function saveSettings() {
    try {
      await invoke("save_settings", {
        settings: {
          style: style(),
          ayanamsa: ayanamsa(),
          node: node(),
          nodeBlend: nodeBlend(),
          prashnaPlace: prashnaPlace(),
          vargaMethods: vargaMethods(),
          arudhaMode: arudhaMode(),
          fontScale: fontScale(),
          chartTheme: chartTheme(),
          dashaStyle: dashaStyle(),
          dashaListDepth: dashaListDepth(),
          outerPlanets: outerPlanets(),
          specialPoints: specialPoints(),
          chartNakshatras: chartNakshatras(),
          chartKarakas: chartKarakas(),
          planetSymbols: planetSymbols(),
          karakaScheme: karakaScheme(),
          calcPrefs: calcPrefs(),
          workspaces: savedLayouts().chart,
          tpWorkspaces: savedLayouts().tithi,
          tajakaWorkspaces: savedLayouts().tajaka,
          tajakaOpts: tajakaOpts(),
          miscWorkspaces: savedLayouts().misc,
        },
      });
    } catch {
      /* best-effort */
    }
  }

  function newChart() {
    applyRectification();
    setCurrentChartId(null);
    setChartKey((k) => k + 1);
    setName("");
    setCategory(null);
    setRoddenRating(null);
    setSheetEditing(false);
    setSheetCityPicked(false);
    setSheetOpen(true);
  }

  /** The place a Prashna from the sheet would be cast for. */
  const prashnaTarget = (): PrashnaPlace =>
    (!sheetCityPicked() && prashnaPlace()) || {
      place: place(),
      latitude: latitude(),
      longitude: longitude(),
      timezone: timezone(),
    };
  /** Fill the sheet for a Prashna (horary) chart: this moment, at the Prashna
   * place. The user casts it (its place is remembered then). */
  function fillPrashna() {
    const p = prashnaTarget();
    const m = prashnaMoment(nowInZone(p.timezone));
    setPlace(p.place);
    setLatitude(p.latitude);
    setLongitude(p.longitude);
    setTimezone(p.timezone);
    setDate(m.date);
    setTime(m.time);
    setCalendar("Gregorian");
    setName(m.name);
    setCategory("Prashna");
    setRoddenRating(null);
  }
  /** Casting a Prashna-category chart from the sheet (say, after correcting its
   * place) makes its place the one later Prashnas use. */
  function rememberPrashnaPlace() {
    if (category() !== "Prashna") return;
    setPrashnaPlace({ place: place(), latitude: latitude(), longitude: longitude(), timezone: timezone() });
    saveSettings();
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
      calendar: calendar() === "Julian" ? "Julian" : null,
    };
    try {
      // Register a brand-new category (e.g. typed on the birth sheet) so it
      // shows up as its own group and survives.
      if (cat && !categories().includes(cat)) {
        setCategories(await saveCategories([...categories(), cat]));
      }
      setSavedCharts(await invoke<SavedChart[]>("save_chart", { chart: record }));
      toast(`Saved “${record.name}”`, { kind: "success" });
    } catch (err) {
      setError(String(err));
      toast(`Couldn't save the chart: ${err}`, { kind: "error" });
    }
  }

  async function openPicker() {
    // Loaded separately: one failing (an unreadable file) must not blank the
    // other, and a failure is shown rather than looking like an empty library.
    const [charts, cats] = await Promise.allSettled([invoke<SavedChart[]>("list_charts"), loadCategories()]);
    if (charts.status === "fulfilled") setSavedCharts(charts.value);
    for (const r of [charts, cats]) {
      if (r.status === "rejected") toast(String(r.reason), { kind: "error" });
    }
    setChartSearch("");
    setNewCategory("");
    setPickerOpen(true);
  }

  async function moveChartToCategory(chart: SavedChart, category: string | null) {
    try {
      setSavedCharts(await invoke<SavedChart[]>("save_chart", { chart: { ...chart, category } }));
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
      setCategories(await saveCategories([...categories(), cat]));
      setNewCategory("");
    } catch (err) {
      setError(String(err));
    }
  }

  async function deleteCategory(cat: string) {
    try {
      setCategories(await saveCategories(categories().filter((c) => c !== cat)));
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
    setCalendar(calendarOf(c.calendar));
    setLatitude(c.latitude);
    setLongitude(c.longitude);
    setCategory(c.category ?? null);
    setRoddenRating(parseRoddenRating(c.roddenRating));
    setCurrentChartId(c.id);
    setChartKey((k) => k + 1);
    setPickerOpen(false);
    setRectOffset(0);
    clearTimeout(rectTimer); // the full cast below covers it
    flush();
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

  onSettled(() => {
    // Animate discrete mouse-wheel scrolling (WKWebView jumps otherwise).
    const stopWheel = installSmoothWheel();
    window.addEventListener("keydown", onRectifyKey);
    void startup();
    return () => {
      stopWheel();
      window.removeEventListener("keydown", onRectifyKey);
    };
  });

  async function startup() {
    // Native menu-bar actions.
    listen("menu-new-chart", () => newChart());
    listen("menu-open-chart", () => openPicker());
    listen("menu-save-chart", () => saveCurrentChart());
    listen("menu-special-points", () => setPointsOpen(true));
    listen("menu-check-updates", () => void checkForUpdates());
    // A quiet check a few seconds after launch (not in development builds).
    if (!import.meta.env.DEV) setTimeout(() => void checkForUpdates(true), 4000);
    listen<boolean>("menu-label-nakshatras", (e) => {
      setChartNakshatras(e.payload);
      flush();
      saveSettings();
    });
    listen<boolean>("menu-label-karakas", (e) => {
      setChartKarakas(e.payload);
      flush();
      saveSettings();
    });
    listen<boolean>("menu-planet-symbols", (e) => {
      setPlanetSymbols(e.payload);
      flush();
      saveSettings();
    });
    listen<string>("menu-style", (e) => {
      setStyle(e.payload as Style);
      flush(); // apply the setters before saving/re-casting reads them
      saveSettings();
    });
    listen<string>("menu-ayanamsa", (e) => {
      setAyanamsa(e.payload);
      flush(); // apply the setters before saving/re-casting reads them
      saveSettings();
      if (chart()) castChart();
    });
    listen<string>("menu-node", (e) => {
      setNode(e.payload);
      flush(); // apply the setters before saving/re-casting reads them
      saveSettings();
      if (chart()) castChart();
    });
    listen<string>("menu-varga-method", (e) => {
      // payload "code:num", e.g. "D9:3".
      const [code, num] = e.payload.split(":");
      setVargaMethods({ ...vargaMethods(), [code]: parseInt(num, 10) });
      flush(); // apply the setters before saving/re-casting reads them
      saveSettings();
      if (chart()) castChart();
    });
    listen<boolean>("menu-outer-planets", (e) => {
      // Display only: the outer planets ride along in every chart response.
      setOuterPlanets(e.payload);
      flush(); // apply the setters before saving/re-casting reads them
      saveSettings();
    });
    listen<string>("menu-dasha-style", (e) => {
      setDashaStyle(e.payload === "list" ? "list" : "tree");
      flush();
      saveSettings();
    });
    listen<string>("menu-chart-theme", (e) => {
      setChartTheme(e.payload);
      flush();
      saveSettings();
    });
    listen<string>("menu-font-scale", (e) => {
      // Payload is the scale, e.g. "1.2". Only the display changes — no re-cast.
      setFontScale(Number(e.payload) || 1);
      flush(); // apply the setters before saving/re-casting reads them
      saveSettings();
    });
    listen<string>("menu-arudha-mode", (e) => {
      // Display only: every arudha method rides along in the chart response.
      if (e.payload === "sign" || e.payload === "degree" || e.payload === "rao") changeArudhaMode(e.payload);
    });
    listen<string>("menu-karaka-scheme", (e) => {
      // Payload is "7" or "8"; the karakas are computed backend-side, so re-cast.
      setKarakaScheme(Number(e.payload) || 8);
      flush(); // apply the setters before saving/re-casting reads them
      saveSettings();
      if (chart()) castChart();
    });
    listen<{
      calc: Record<string, number>;
      ayanamsa: string;
      node: string;
      karakaScheme: number;
      arudhaMode: string;
      vargaMethods: Record<string, number>;
      taraParasara: boolean;
    }>("menu-calc-preset", (e) => {
      // One of JHora's presets (default / author's recommended): apply it whole.
      const p = e.payload;
      setCalcPrefs(p.calc);
      setAyanamsa(p.ayanamsa);
      setNode(p.node);
      setKarakaScheme(p.karakaScheme);
      if (p.arudhaMode === "sign" || p.arudhaMode === "degree" || p.arudhaMode === "rao") setArudhaMode(p.arudhaMode);
      setVargaMethods(p.vargaMethods);
      // JHora's presets also reset the dasha options (on every dasha card).
      setDashboard(jhoraDashaPresets(dashboard(), p.taraParasara));
      setTpDashboard(jhoraDashaPresets(tpDashboard(), p.taraParasara));
      setTajakaDashboard(jhoraDashaPresets(tajakaDashboard(), p.taraParasara));
      setMiscDashboard(jhoraDashaPresets(miscDashboard(), p.taraParasara));
      // A calculation preset, so the saved layouts take it too.
      setSavedLayouts((sv) => ({
        chart: jhoraDashaPresets(sv.chart, p.taraParasara),
        tithi: jhoraDashaPresets(sv.tithi, p.taraParasara),
        tajaka: jhoraDashaPresets(sv.tajaka, p.taraParasara),
        misc: jhoraDashaPresets(sv.misc, p.taraParasara),
      }));
      flush(); // apply the setters before saving/re-casting reads them
      saveSettings();
      if (chart()) castChart();
    });
    listen<string>("menu-calc-pref", (e) => {
      // Payload "key:value" (e.g. "SunriseDefinition:2"); positions change, so re-cast.
      const [key, value] = e.payload.split(":");
      setCalcPrefs((p) => ({ ...p, [key]: Number(value) }));
      flush(); // apply the setters before saving/re-casting reads them
      saveSettings();
      if (chart()) castChart();
    });

    // Available dasha systems (with their applicability conditions + base seed)
    // and the nakshatra list for the seed picker.
    try {
      setDashaList(await invoke<DashaScheme[]>("list_dashas"));
      setNakshatras(await invoke<string[]>("list_nakshatras"));
      await loadCategories();
      // Per-varga method labels (varga code → { number → label }).
      const vm = await invoke<{ varga: string; methods: [number, string, string][] }[]>("list_varga_methods");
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
        nodeBlend?: number;
        vargaMethods?: Record<string, number>;
        arudhaMode?: string;
        fontScale?: number;
        chartTheme?: string;
        dashaStyle?: string;
        dashaListDepth?: number;
        outerPlanets?: boolean;
        specialPoints?: unknown;
        chartNakshatras?: boolean;
        chartKarakas?: boolean;
        planetSymbols?: boolean;
        karakaScheme?: number;
        calcPrefs?: Record<string, number>;
        workspaces?: unknown;
        tpWorkspaces?: unknown;
        tajakaWorkspaces?: unknown;
        tajakaOpts?: Partial<TajakaOpts>;
        miscWorkspaces?: unknown;
        prashnaPlace?: unknown;
      }>("load_settings");
      setPrashnaPlace(parsePrashnaPlace(s.prashnaPlace));
      if (s.style === "north" || s.style === "south" || s.style === "circle") setStyle(s.style);
      if (s.ayanamsa) setAyanamsa(s.ayanamsa);
      if (s.node) setNode(s.node);
      if (typeof s.nodeBlend === "number") setNodeBlend(s.nodeBlend);
      if (s.vargaMethods) setVargaMethods(s.vargaMethods);
      if (s.arudhaMode === "sign" || s.arudhaMode === "degree" || s.arudhaMode === "rao") setArudhaMode(s.arudhaMode);
      if (typeof s.fontScale === "number" && s.fontScale > 0) setFontScale(s.fontScale);
      if (["light", "dark", "midnight", "ink", "cosmic"].includes(s.chartTheme ?? "")) setChartTheme(s.chartTheme!);
      if (s.dashaStyle === "tree" || s.dashaStyle === "list") setDashaStyle(s.dashaStyle);
      if (typeof s.dashaListDepth === "number" && s.dashaListDepth >= 1 && s.dashaListDepth <= 6)
        setDashaListDepth(Math.round(s.dashaListDepth));
      setOuterPlanets(s.outerPlanets === true);
      setChartNakshatras(s.chartNakshatras === true);
      setChartKarakas(s.chartKarakas === true);
      setPlanetSymbols(s.planetSymbols === true);
      if (Array.isArray(s.specialPoints))
        setSpecialPoints(s.specialPoints.filter((n): n is string => typeof n === "string"));
      if ([2, 3, 7, 8].includes(s.karakaScheme ?? 0)) setKarakaScheme(s.karakaScheme!);
      if (s.calcPrefs && typeof s.calcPrefs === "object") setCalcPrefs(s.calcPrefs);
      setDashboard(parseDashboard(s.workspaces));
      setTpDashboard(parseDashboard(s.tpWorkspaces, defaultTpDashboard));
      setTajakaDashboard(parseDashboard(s.tajakaWorkspaces, defaultTajakaDashboard));
      setMiscDashboard(parseDashboard(s.miscWorkspaces, defaultMiscDashboard));
      setSavedLayouts({
        chart: parseDashboard(s.workspaces),
        tithi: parseDashboard(s.tpWorkspaces, defaultTpDashboard),
        tajaka: parseDashboard(s.tajakaWorkspaces, defaultTajakaDashboard),
        misc: parseDashboard(s.miscWorkspaces, defaultMiscDashboard),
      });
      const o = s.tajakaOpts ?? {};
      setTajakaOpts({
        motion: o.motion === "mean" ? "mean" : "exact",
        solarYear: o.solarYear === "sidereal" ? "sidereal" : "tropical",
        muntha: o.muntha === "rasi" ? "rasi" : "varga",
      });
    } catch {
      /* defaults */
    } finally {
      // Apply the restored settings before the save effect sees `loaded`.
      flush();
      loaded = true;
    }
    castChart();
  }

  const birthSummary = () => {
    const m = castMoment();
    const shift = rectOffset() ? ` (rectified ${formatOffset(rectOffset())})` : "";
    const cal = calendar() === "Julian" ? " (Julian)" : "";
    return `${name() ? name() + " · " : ""}${place()} · ${m.date}${cal} ${m.time}${shift} · ${timezone()}`;
  };

  return (
    <ChartProvider value={chartCtx}>
      <div class="flex min-h-screen flex-col">
        <MenuBar />
        {/* Casting progress, across the top of the window. */}
        <div
          class={[
            "fixed inset-x-0 top-0 z-[150] h-[2px] overflow-hidden transition-opacity duration-300",
            { "opacity-0": !loading() },
          ]}
          aria-hidden="true"
        >
          <Show when={loading()}>
            <div class="busy-bar relative h-full w-full" />
          </Show>
        </div>
        <Toaster />
        <Show when={pointsOpen()}>
          <SpecialPointsDialog
            chosen={specialPoints()}
            onChange={(points) => {
              setSpecialPoints(points);
              flush();
              saveSettings();
            }}
            onClose={() => setPointsOpen(false)}
          />
        </Show>
        <Show
          when={chart() || tab() === "ephemeris"}
          fallback={
            <div class="flex flex-1 flex-col items-center justify-center gap-4 text-faint">
              <p>{loading() ? "Casting…" : "No chart yet."}</p>
              <div class="flex gap-2">
                <button class={BTN_PRIMARY} onClick={newChart}>
                  New chart
                </button>
                <button class={BTN_SECONDARY} onClick={() => setTab("ephemeris")}>
                  Ephemeris search
                </button>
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
                <For
                  each={
                    [
                      ["chart", "Chart"],
                      ["tithi", "Tithi Pravesha"],
                      ["tajaka", "Tajaka"],
                      ["misc", "Progressions"],
                      ["compare", "Compare"],
                      ["ephemeris", "Ephemeris"],
                    ] as const
                  }
                >
                  {([id, label]) => (
                    <button
                      class={[
                        "-mb-px shrink-0 whitespace-nowrap border-b-2 px-4 py-2 text-[0.88rem] font-semibold",
                        {
                          "border-accent text-accent": tab() === id,
                          "border-transparent text-muted hover:text-fg": tab() !== id,
                        },
                      ]}
                      onClick={() => setTab(id)}
                    >
                      {label}
                      <Show
                        when={(id === "chart" || id === "tithi" || id === "tajaka" || id === "misc") && unsaved(id)}
                      >
                        <span
                          class="ml-1.5 inline-block h-1.5 w-1.5 -translate-y-0.5 rounded-full bg-accent align-middle"
                          title="Unsaved layout"
                        />
                      </Show>
                    </button>
                  )}
                </For>
                <div class="ml-auto flex items-center gap-1">
                  {/* Workspace (layout) switcher — sub-navigation of the Chart tab,
                    grouped with the actions that operate on the current layout. */}
                  <Show when={tab() === "chart"}>
                    <WorkspaceMenu dashboard={dashboard()} onChange={setDashboard} />
                  </Show>
                  <Show when={workspaceTab()}>
                    <div class="flex items-center gap-0.5 self-center">
                      <button
                        class={TOOL}
                        title="Edit birth data"
                        aria-label="Edit birth data"
                        onClick={() => editBirth()}
                      >
                        <svg
                          width="16"
                          height="16"
                          viewBox="0 0 24 24"
                          fill="none"
                          stroke="currentColor"
                          stroke-width="1.8"
                          stroke-linecap="round"
                          stroke-linejoin="round"
                          aria-hidden="true"
                        >
                          <path d="M4 20h4L18.5 9.5a2.8 2.8 0 00-4-4L4 16v4z" />
                          <path d="M13.5 6.5l4 4" />
                        </svg>
                      </button>
                      <button
                        class={[TOOL, "relative", { "!text-accent": unsaved(layoutTab()) }]}
                        title={unsaved(layoutTab()) ? "Save layout (unsaved changes)" : "Layout saved"}
                        aria-label="Save layout"
                        onClick={saveLayout}
                      >
                        <svg
                          width="16"
                          height="16"
                          viewBox="0 0 24 24"
                          fill="none"
                          stroke="currentColor"
                          stroke-width="1.8"
                          stroke-linecap="round"
                          stroke-linejoin="round"
                          aria-hidden="true"
                        >
                          <path d="M5 3h11l3 3v13a2 2 0 01-2 2H5a2 2 0 01-2-2V5a2 2 0 012-2z" />
                          <path d="M7 3v5h8V3M7 21v-7h10v7" />
                        </svg>
                        <Show when={unsaved(layoutTab())}>
                          <span class="absolute right-1 top-1 h-1.5 w-1.5 rounded-full bg-accent" />
                        </Show>
                      </button>
                      <button
                        class={[
                          TOOL,
                          "disabled:opacity-35 disabled:hover:bg-transparent disabled:hover:text-muted",
                          { "tool-spin": spinning() },
                        ]}
                        title={unsaved(layoutTab()) ? "Reset to the saved layout" : "No unsaved changes"}
                        aria-label="Reset to the saved layout"
                        disabled={!unsaved(layoutTab())}
                        onClick={resetLayout}
                      >
                        <svg
                          width="16"
                          height="16"
                          viewBox="0 0 24 24"
                          fill="none"
                          stroke="currentColor"
                          stroke-width="1.8"
                          stroke-linecap="round"
                          stroke-linejoin="round"
                          aria-hidden="true"
                        >
                          <path d="M3 12a9 9 0 109-9 9.7 9.7 0 00-6.7 2.8L3 8" />
                          <path d="M3 3v5h5" />
                        </svg>
                      </button>
                      <button
                        class={[TOOL, { "!bg-accent-soft !text-accent": paletteOpen() }]}
                        title={paletteOpen() ? "Close the card palette" : "Add cards"}
                        aria-label="Add cards"
                        aria-pressed={paletteOpen() ? "true" : "false"}
                        onClick={() => setPaletteOpen(!paletteOpen())}
                      >
                        <svg
                          width="16"
                          height="16"
                          viewBox="0 0 24 24"
                          fill="none"
                          stroke="currentColor"
                          stroke-width="1.8"
                          stroke-linecap="round"
                          stroke-linejoin="round"
                          aria-hidden="true"
                        >
                          <rect x="3" y="3" width="7" height="7" rx="1.5" />
                          <rect x="14" y="3" width="7" height="7" rx="1.5" />
                          <rect x="3" y="14" width="7" height="7" rx="1.5" />
                          <path d="M17.5 14v7M14 17.5h7" />
                        </svg>
                      </button>
                    </div>
                  </Show>
                </div>
              </div>

              {/* Both tabs stay mounted (hidden, not unmounted) so their state
                — computed TP charts, panel selections — persists across switches. */}
              <div class={{ hidden: tab() !== "chart" }}>
                <Show when={chart()} fallback={<p class="p-6 text-faint">No chart yet — File → New.</p>}>
                  <Workspace
                    workspace={activeWs()}
                    onChange={updateWs}
                    paletteOpen={paletteOpen()}
                    lookup={(id) => dashboard().workspaces.find((w) => w.id === id)}
                  />
                </Show>
              </div>

              <div class={{ hidden: tab() !== "tithi" }}>
                <AnnualView<TithiPravesha>
                  label="Tithi Pravesha"
                  natal={chartCtx}
                  dashboard={tpDashboard()}
                  onDashboard={setTpDashboard}
                  paletteOpen={paletteOpen()}
                  chartKey={chartKey()}
                  command="tithi_pravesha"
                  summary={(t) => (
                    <>
                      Entered <b class="text-fg">{t.moment}</b>
                      {julianTag()} · natal tithi <b class="text-fg">{t.natalTithi}</b> · year of{" "}
                      <b class="text-fg">{Math.round(t.yearLengthDays)} days</b>
                    </>
                  )}
                />
              </div>

              <div class={{ hidden: tab() !== "tajaka" }}>
                <AnnualView<Tajaka>
                  label="Tajaka"
                  natal={chartCtx}
                  dashboard={tajakaDashboard()}
                  onDashboard={setTajakaDashboard}
                  paletteOpen={paletteOpen()}
                  chartKey={chartKey()}
                  command="tajaka_chart"
                  args={() => ({ opts: tajakaOpts(), month: tajakaMonth() })}
                  controls={
                    <>
                      <select
                        class={`font-semibold ${SELECT}`}
                        title="The annual chart, or one of that year's monthly charts"
                        onChange={(e) => setTajakaMonth(Number(e.currentTarget.value))}
                      >
                        <For each={Array.from({ length: 12 }, (_, m) => m)}>
                          {(m) => (
                            <option value={m} selected={tajakaMonth() === m}>
                              {m === 0 ? "Annual chart" : `Month ${m + 1}`}
                            </option>
                          )}
                        </For>
                      </select>
                      <TajakaControls opts={tajakaOpts()} onOpts={setTajakaOpts} />
                    </>
                  }
                  summary={(t) => (
                    <>
                      Entered <b class="text-fg">{t.moment}</b>
                      {julianTag()} · year <b class="text-fg">{t.yearsCompleted + 1}</b> (age {t.yearsCompleted})
                      {t.month ? (
                        <>
                          {" "}
                          · month <b class="text-fg">{t.month + 1}</b>
                        </>
                      ) : null}{" "}
                      · Muntha <b class="text-fg">{t.muntha}</b> · {t.month ? "month" : "year"} of{" "}
                      <b class="text-fg">{t.yearLengthDays.toFixed(2)} days</b>
                    </>
                  )}
                  details={(t) => <OfficeBearers t={t} />}
                  muddaYears={(t) => t.yearsCompleted}
                />
              </div>

              <div class={{ hidden: tab() !== "misc" }}>
                <ProgressionView
                  natal={chartCtx}
                  dashboard={miscDashboard()}
                  onDashboard={setMiscDashboard}
                  paletteOpen={paletteOpen()}
                  chartKey={chartKey()}
                />
              </div>

              <div class={{ hidden: tab() !== "compare" }}>
                <CompareView
                  categories={categories()}
                  settings={() => ({
                    ayanamsa: ayanamsa(),
                    node: nodeWire(node(), nodeBlend()),
                    varga_methods: vargaMethods(),
                    calc: calcPrefs(),
                  })}
                />
              </div>

              <div class={{ hidden: tab() !== "ephemeris" }}>
                <EphemerisSearch
                  ayanamsa={ayanamsa()}
                  node={nodeWire(node(), nodeBlend())}
                  nakshatras={nakshatras()}
                  calc={calcPrefs()}
                  place={chart() ? { latitude: latitude(), longitude: longitude() } : null}
                />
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
            calendar={calendar}
            setCalendar={setCalendar}
            dstWarning={() => dstWarning() ?? null}
            latitude={latitude}
            setLatitude={setLatitude}
            longitude={longitude}
            setLongitude={setLongitude}
            loading={loading}
            error={error}
            onCast={() => {
              rememberPrashnaPlace();
              castChart();
            }}
            prashnaPlace={() => prashnaTarget().place}
            onPrashna={fillPrashna}
            onSaveAndCast={async () => {
              rememberPrashnaPlace();
              await saveCurrentChart();
              castChart();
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
                autocomplete="off"
                autocorrect="off"
                autocapitalize="off"
                spellcheck="false"
                value={chartSearch()}
                onInput={(e) => setChartSearch(e.currentTarget.value)}
              />
              <Show
                when={savedCharts().length > 0}
                fallback={
                  <p class="my-[0.4rem] text-[0.88rem] text-muted">No saved charts yet. Use File → Save Chart.</p>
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
                                autocomplete="off"
                                autocorrect="off"
                                autocapitalize="off"
                                spellcheck="false"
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
                                      {c.place} · {c.date}
                                      {c.calendar === "Julian" ? " (Julian)" : ""} {c.time}
                                    </span>
                                  </button>
                                  <select
                                    class={`${SELECT} max-w-[7.5rem] shrink-0`}
                                    title="Move to category"
                                    value={c.category ?? ""}
                                    onChange={(e) => moveChartToCategory(c, e.currentTarget.value || null)}
                                  >
                                    <option value="">{UNCATEGORIZED}</option>
                                    <For each={categories()}>{(cn) => <option value={cn}>{cn}</option>}</For>
                                  </select>
                                  <button
                                    class="w-7 shrink-0 cursor-pointer rounded-lg border border-transparent bg-transparent text-[1.1rem] text-faint hover:bg-panel hover:text-error"
                                    title="Delete chart"
                                    onClick={() =>
                                      askConfirm(`Delete chart "${c.name}"?`, () => deleteSavedChart(c.id))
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
                  autocomplete="off"
                  autocorrect="off"
                  autocapitalize="off"
                  spellcheck="false"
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
