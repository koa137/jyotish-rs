import { createSignal, createEffect, flush, onSettled, Show, For } from "solid-js";
import { createFetched } from "./lib/fetched";
import { nowInZone } from "./lib/nowInZone";
import { parsePrashnaPlace, prashnaMoment, type PrashnaPlace } from "./lib/prashna";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { appThemeOf, chartThemeFor, chartThemeOf, isDarkTheme, type AppTheme } from "./lib/theme";
import "vedic-astrology-chart-solid/styles";
import "./App.css";
import { nodeWire } from "./lib/node";
import { calendarOf, type Calendar } from "./lib/calendar";
import { throttle } from "./lib/throttle";
import { latestOnly } from "./lib/latest";
import type {
  VargaChart,
  ChartResponse,
  City,
  Style,
  DashaScheme,
  TajakaOpts,
  ArudhaMode,
  DstWarning,
} from "./lib/types";
import { installSmoothWheel } from "./lib/smoothWheel";
import { INPUT, SELECT, BTN_PRIMARY, BTN_SECONDARY } from "./lib/ui";
import { parseRoddenRating, roddenLabel, type RoddenRating } from "./lib/rodden";
import {
  birthPayload,
  castMoment,
  closeTab,
  parseOpenCharts,
  sexOf,
  tabTitle,
  type BirthRecord,
  type CastSettings,
  type Sex,
} from "./lib/chartTabs";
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
} from "./workspace/layout";
import { WorkspaceMenu } from "./workspace/WorkspaceMenu";
import { toast, Toaster } from "./lib/toast";
import { checkForUpdates } from "./lib/updates";
import { CompareView } from "./compare/CompareView";
import { EphemerisSearch } from "./EphemerisSearch";
import {
  ChartSession,
  type ChartTab,
  type LayoutTab,
  type SessionApi,
  type SessionBase,
  type View,
} from "./session/ChartSession";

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
  /** "Male" or "Female"; null/undefined = not recorded. */
  sex?: string | null;
};

const UNCATEGORIZED = "Uncategorized";

function App() {
  // The birth sheet's fields: a draft of a new chart, or of the open chart
  // being edited, until it is cast.
  const [name, setName] = createSignal("");
  const [place, setPlace] = createSignal("New Delhi, Delhi, India");
  // The app opens on a chart of this moment in New Delhi.
  const opening = nowInZone("Asia/Kolkata");
  const [date, setDate] = createSignal(opening.date);
  const [time, setTime] = createSignal(`${opening.time}:00`);
  const [timezone, setTimezone] = createSignal("Asia/Kolkata");
  // The calendar the birth date is written in (Julian for historical charts).
  const [calendar, setCalendar] = createSignal<Calendar>("Gregorian");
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
  // Whole-app colours (View → Theme): "system" follows the OS light/dark
  // setting; the others are keyed on a data attribute in App.css, and set the
  // window's title bar to match.
  const [appTheme, setAppTheme] = createSignal<AppTheme>("system");
  createEffect(appTheme, (t) => {
    if (t === "system") delete document.documentElement.dataset.theme;
    else document.documentElement.dataset.theme = t;
    const dark = isDarkTheme(t);
    getCurrentWindow()
      .setTheme(dark === null ? null : dark ? "dark" : "light")
      .catch(() => {});
  });
  // Chart colours (View → Chart Theme): "match" follows the app theme; the
  // palette is applied through a data attribute App.css keys the chart themes
  // on ("light" keeps the chart component's own colours).
  const [chartTheme, setChartTheme] = createSignal("match");
  createEffect(
    () => chartThemeFor(chartTheme(), appTheme()),
    (t) => {
      if (t === "light") delete document.documentElement.dataset.chartTheme;
      else document.documentElement.dataset.chartTheme = t;
    },
  );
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

  // Chart-tab workspace canvas: a set of draggable cards per workspace.
  const [dashboard, setDashboard] = createSignal<Dashboard>(defaultDashboard());
  const [paletteOpen, setPaletteOpen] = createSignal(false);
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
  /** Open the birth sheet on the active chart (its rectification folded in). */
  function editBirth() {
    const t = activeTab();
    if (!t) return newChart();
    loadDraft(active()?.applyRectification() ?? t.birth);
    setSheetTarget(t.id);
    setSheetEditing(true);
    setSheetCityPicked(false);
    setSheetError(null);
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
  const [sex, setSex] = createSignal<Sex | null>(null);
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
  // The saved chart the sheet's draft is, or null while unsaved.
  const [draftChartId, setDraftChartId] = createSignal<string | null>(null);
  const draft = (): BirthRecord => ({
    name: name(),
    place: place(),
    date: date(),
    time: time(),
    timezone: timezone(),
    calendar: calendar(),
    latitude: latitude(),
    longitude: longitude(),
    category: category(),
    roddenRating: roddenRating(),
    sex: sex(),
    chartId: draftChartId(),
  });
  const loadDraft = (b: BirthRecord) => {
    setName(b.name);
    setPlace(b.place);
    setDate(b.date);
    setTime(b.time);
    setTimezone(b.timezone);
    setCalendar(b.calendar);
    setLatitude(b.latitude);
    setLongitude(b.longitude);
    setCategory(b.category);
    setRoddenRating(b.roddenRating);
    setSex(b.sex);
    setDraftChartId(b.chartId);
  };
  const [suggestions, setSuggestions] = createSignal<City[]>([]);
  const [tab, setTab] = createSignal<View>("chart");
  // The tabs that show a card workspace (and its tab-bar tools).
  const workspaceTab = () => tab() === "chart" || tab() === "tithi" || tab() === "tajaka" || tab() === "misc";
  // Casting from the birth sheet: its progress and error show in the sheet.
  const [sheetLoading, setSheetLoading] = createSignal(false);
  const [sheetError, setSheetError] = createSignal<string | null>(null);
  // The tab the sheet is editing (when `sheetEditing`).
  const [sheetTarget, setSheetTarget] = createSignal<string | null>(null);
  let sheetSeq = 0;
  /** Close the birth sheet; a cast still in flight from it is dropped. */
  const closeSheet = () => {
    ++sheetSeq;
    setSheetLoading(false);
    setSheetOpen(false);
  };

  // --- Open charts, one tab each. ---
  const [tabs, setTabs] = createSignal<ChartTab[]>([]);
  const [activeId, setActiveId] = createSignal<string | null>(null);
  // Each open chart's session, by tab id (registered as it mounts).
  const [sessions, setSessions] = createSignal<Record<string, SessionApi>>({});
  const activeTab = () => tabs().find((t) => t.id === activeId()) ?? null;
  const active = () => {
    const id = activeId();
    return id ? (sessions()[id] ?? null) : null;
  };
  const chart = () => active()?.chart() ?? null;
  // Bumped when a calculation setting changes, so the open charts re-cast.
  const [epoch, setEpoch] = createSignal(0);
  /** Re-cast every open chart for changed settings. A per-card rotation is a
   * longitude in the old frame, so it is cleared, except for the node slider. */
  const recastAll = (opts: { keepRotations?: boolean } = {}) => {
    if (!opts.keepRotations) clearAllRotations();
    setEpoch((e) => e + 1);
  };
  const castSettings = (): CastSettings => ({
    ayanamsa: ayanamsa(),
    node: nodeWire(node(), nodeBlend()),
    varga_methods: vargaMethods(),
    karaka_scheme: karakaScheme(),
    calc: calcPrefs(),
  });
  const setTabBirth = (id: string, b: BirthRecord) =>
    setTabs((ts) => ts.map((t) => (t.id === id ? { ...t, birth: b } : t)));
  // A per-card chart rotation is a longitude of the chart it was made on, and
  // the layouts are shared by every tab: clear them when another chart shows.
  const clearAllRotations = () => {
    setDashboard(clearRotations);
    setTpDashboard(clearRotations);
    setTajakaDashboard(clearRotations);
    setMiscDashboard(clearRotations);
  };
  function activate(id: string | null) {
    if (id === activeId()) return;
    clearAllRotations();
    setActiveId(id);
  }
  function openTab(birth: BirthRecord, seed?: ChartTab["seed"]) {
    const id = newId();
    setTabs((ts) => [...ts, { id, birth, seed }]);
    activate(id);
  }
  function closeChart(id: string) {
    const next = closeTab(tabs(), activeId(), id);
    setTabs(next.tabs);
    setSessions(({ [id]: _closed, ...rest }) => rest);
    activate(next.active);
  }

  // Persist the Tajaka options and the open charts as they change (not the layouts).
  let loaded = false;
  let saveTimer: number | undefined;
  createEffect(
    () => [tajakaOpts(), tabs().map((t) => t.birth), activeId()],
    () => {
      if (!loaded) return; // don't persist until the startup load has applied
      clearTimeout(saveTimer);
      saveTimer = setTimeout(() => saveSettings(), 400) as unknown as number;
    },
  );

  let searchTimer: ReturnType<typeof setTimeout> | undefined;

  const vargaByCode = (c: ChartResponse, code: string): VargaChart | undefined => c.vargas.find((v) => v.code === code);

  const changeArudhaMode = (m: ArudhaMode) => {
    setArudhaMode(m);
    flush();
    saveSettings();
  };

  // The chart context's shared parts; each open chart adds its own.
  const sessionBase: SessionBase = {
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
    nodeCtl: { node, blend: nodeBlend, setBlend: (p) => setBlend(p) },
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

  // The rectified-node slider: switches the node to Custom (ticking the menu),
  // then saves and re-casts throughout the drag (throttled, with a final cast
  // for where it stops), so Rahu/Ketu move as the slider moves.
  const recastNode = throttle(() => {
    saveSettings();
    recastAll({ keepRotations: true });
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
    const a = active();
    if (!a) return;
    e.preventDefault();
    a.nudge(a.offset() + d);
  };

  // The live layout of a workspace tab, and its setter.
  const layoutOf = (k: LayoutTab): [() => Dashboard, (u: (d: Dashboard) => Dashboard) => void] =>
    k === "tithi"
      ? [tpDashboard, setTpDashboard]
      : k === "tajaka"
        ? [tajakaDashboard, setTajakaDashboard]
        : k === "misc"
          ? [miscDashboard, setMiscDashboard]
          : [dashboard, setDashboard];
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

  /** Cast the birth sheet's draft: into a new tab, or into the active tab
   * when editing it. The sheet stays open, showing the error, if it fails. */
  async function castFromSheet() {
    setSheetError(null);
    const birth = draft();
    const payload = birthPayload(birth, 0, castSettings());
    if ("error" in payload) {
      setSheetError(payload.error);
      return;
    }
    const mine = ++sheetSeq;
    const target = sheetEditing() ? sheetTarget() : null;
    const at = epoch();
    setSheetLoading(true);
    try {
      const result = await invoke<ChartResponse>("cast_chart", { birth: payload });
      if (mine !== sheetSeq) return;
      const seed = { chart: result, payload, epoch: at };
      // The tab being edited; a new tab if it has since been closed.
      if (target && tabs().some((t) => t.id === target)) {
        setTabs((ts) => ts.map((t) => (t.id === target ? { ...t, birth, seed } : t)));
        clearAllRotations();
        activate(target);
      } else openTab(birth, seed);
      setSheetOpen(false);
    } catch (err) {
      if (mine === sheetSeq) setSheetError(String(err));
    } finally {
      if (mine === sheetSeq) setSheetLoading(false);
    }
  }

  async function saveSettings() {
    // Before the startup load has applied, a save would write defaults (and no open charts).
    if (!loaded) return;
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
          theme: appTheme(),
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
          openCharts: tabs().map((t) => t.birth),
          activeChart: Math.max(
            0,
            tabs().findIndex((t) => t.id === activeId()),
          ),
        },
      });
    } catch {
      /* best-effort */
    }
  }

  /** Open the birth sheet for a new chart, starting from the active chart's
   * place and moment. */
  function newChart() {
    const t = activeTab();
    if (t) loadDraft({ ...t.birth, ...castMoment(t.birth, active()?.offset() ?? 0) });
    setName("");
    setCategory(null);
    setRoddenRating(null);
    setDraftChartId(null);
    setSheetEditing(false);
    setSheetTarget(null);
    setSheetCityPicked(false);
    setSheetError(null);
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

  /** Save a birth record to the chart library; returns it with its id. */
  async function saveRecord(b: BirthRecord): Promise<BirthRecord | null> {
    const id = b.chartId ?? newId();
    const cat = b.category;
    const record: SavedChart = {
      id,
      name: b.name.trim() || b.place,
      place: b.place,
      date: b.date,
      time: b.time,
      timezone: b.timezone,
      latitude: b.latitude,
      longitude: b.longitude,
      category: cat,
      roddenRating: b.roddenRating,
      calendar: b.calendar === "Julian" ? "Julian" : null,
      sex: b.sex,
    };
    try {
      // Register a brand-new category (e.g. typed on the birth sheet) so it
      // shows up as its own group and survives.
      if (cat && !categories().includes(cat)) {
        setCategories(await saveCategories([...categories(), cat]));
      }
      setSavedCharts(await invoke<SavedChart[]>("save_chart", { chart: record }));
      toast(`Saved “${record.name}”`, { kind: "success" });
      return { ...b, chartId: id };
    } catch (err) {
      toast(`Couldn't save the chart: ${err}`, { kind: "error" });
      return null;
    }
  }

  /** File → Save: the sheet's draft while it is open, else the active chart. */
  async function saveCurrentChart() {
    if (sheetOpen()) {
      const saved = await saveRecord(draft());
      if (saved) setDraftChartId(saved.chartId);
      return saved;
    }
    const t = activeTab();
    if (!t) return null;
    const saved = await saveRecord(t.birth);
    const now = tabs().find((x) => x.id === t.id);
    if (saved && now) setTabBirth(t.id, { ...now.birth, chartId: saved.chartId });
    return saved;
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
      toast(String(err), { kind: "error" });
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
      toast(String(err), { kind: "error" });
    }
  }

  async function deleteCategory(cat: string) {
    try {
      setCategories(await saveCategories(categories().filter((c) => c !== cat)));
      // The backend resets affected charts to Uncategorized; refresh the list.
      setSavedCharts(await invoke<SavedChart[]>("list_charts"));
    } catch (err) {
      toast(String(err), { kind: "error" });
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
      toast(String(err), { kind: "error" });
    }
  }

  // Charts matching the search box (by name or place); empty query matches all.
  const chartMatches = (c: SavedChart) => {
    const q = chartSearch().trim().toLowerCase();
    return !q || c.name.toLowerCase().includes(q) || c.place.toLowerCase().includes(q);
  };
  const chartsInCategory = (cat: string | null) =>
    savedCharts().filter((c) => (c.category ?? null) === cat && chartMatches(c));

  /** Open a saved chart in a new tab, or show its tab if it is already open. */
  function openSavedChart(c: SavedChart) {
    setPickerOpen(false);
    closeSheet();
    const open = tabs().find((t) => t.birth.chartId === c.id);
    if (open) return activate(open.id);
    openTab({
      name: c.name,
      place: c.place,
      date: c.date,
      time: c.time,
      timezone: c.timezone,
      calendar: calendarOf(c.calendar),
      latitude: c.latitude,
      longitude: c.longitude,
      category: c.category ?? null,
      roddenRating: parseRoddenRating(c.roddenRating),
      sex: sexOf(c.sex),
      chartId: c.id,
    });
  }

  async function deleteSavedChart(id: string) {
    try {
      setSavedCharts(await invoke<SavedChart[]>("delete_chart", { id }));
      // Its open tab, if any, becomes an unsaved chart.
      setTabs((ts) => ts.map((t) => (t.birth.chartId === id ? { ...t, birth: { ...t.birth, chartId: null } } : t)));
      if (draftChartId() === id) setDraftChartId(null);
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
      recastAll();
    });
    listen<string>("menu-node", (e) => {
      setNode(e.payload);
      flush(); // apply the setters before saving/re-casting reads them
      saveSettings();
      recastAll();
    });
    listen<string>("menu-varga-method", (e) => {
      // payload "code:num", e.g. "D9:3".
      const [code, num] = e.payload.split(":");
      setVargaMethods({ ...vargaMethods(), [code]: parseInt(num, 10) });
      flush(); // apply the setters before saving/re-casting reads them
      saveSettings();
      recastAll();
    });
    listen<boolean>("menu-outer-planets", (e) => {
      // Display only: the outer planets ride along in every chart response.
      setOuterPlanets(e.payload);
      flush(); // apply the setters before saving/re-casting reads them
      saveSettings();
    });
    listen<string>("menu-chart-theme", (e) => {
      setChartTheme(e.payload);
      flush();
      saveSettings();
    });
    // Picking a theme makes the charts match it again.
    listen<string>("menu-app-theme", (e) => {
      setAppTheme(appThemeOf(e.payload));
      setChartTheme("match");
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
      recastAll();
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
      recastAll();
    });
    listen<string>("menu-calc-pref", (e) => {
      // Payload "key:value" (e.g. "SunriseDefinition:2"); positions change, so re-cast.
      const [key, value] = e.payload.split(":");
      setCalcPrefs((p) => ({ ...p, [key]: Number(value) }));
      flush(); // apply the setters before saving/re-casting reads them
      saveSettings();
      recastAll();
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

    // Restore saved settings and the charts open last time (or open this
    // moment in New Delhi).
    let restored: BirthRecord[] = [];
    let restoredActive = 0;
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
        theme?: string;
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
        openCharts?: unknown;
        activeChart?: number;
      }>("load_settings");
      restored = parseOpenCharts(s.openCharts);
      restoredActive = typeof s.activeChart === "number" ? s.activeChart : 0;
      setPrashnaPlace(parsePrashnaPlace(s.prashnaPlace));
      if (s.style === "north" || s.style === "south" || s.style === "circle") setStyle(s.style);
      if (s.ayanamsa) setAyanamsa(s.ayanamsa);
      if (s.node) setNode(s.node);
      if (typeof s.nodeBlend === "number") setNodeBlend(s.nodeBlend);
      if (s.vargaMethods) setVargaMethods(s.vargaMethods);
      if (s.arudhaMode === "sign" || s.arudhaMode === "degree" || s.arudhaMode === "rao") setArudhaMode(s.arudhaMode);
      if (typeof s.fontScale === "number" && s.fontScale > 0) setFontScale(s.fontScale);
      setChartTheme(chartThemeOf(s.chartTheme));
      setAppTheme(appThemeOf(s.theme));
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
    }
    const opened = (restored.length ? restored : [draft()]).map((birth) => ({ id: newId(), birth }));
    setTabs(opened);
    setActiveId(opened[Math.min(Math.max(0, restoredActive), opened.length - 1)].id);
    flush();
    loaded = true;
  }

  // Casting anywhere the user is waiting on: the sheet or the shown chart.
  // The views show once a chart is open; Compare and Ephemeris need none.
  const showContent = () => tabs().length > 0 || !workspaceTab();
  const busy = () => sheetLoading() || (active()?.loading() ?? false);

  return (
    <>
      <div class="flex min-h-screen flex-col">
        <MenuBar />
        {/* Casting progress, across the top of the window. */}
        <div
          class={[
            "fixed inset-x-0 top-0 z-[150] h-[2px] overflow-hidden transition-opacity duration-300",
            { "opacity-0": !busy() },
          ]}
          aria-hidden="true"
        >
          <Show when={busy()}>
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
        {/* No chart open: the content is hidden, not unmounted, so Compare keeps its state. */}
        <Show when={!showContent()}>
          <div class="flex flex-1 flex-col items-center justify-center gap-4 text-faint">
            <p>{busy() ? "Casting…" : "No chart open."}</p>
            <div class="flex gap-2">
              <button class={BTN_PRIMARY} onClick={newChart}>
                New chart
              </button>
              <button class={BTN_SECONDARY} onClick={() => setTab("ephemeris")}>
                Ephemeris search
              </button>
            </div>
          </div>
        </Show>
        <div class={["flex flex-col gap-5 p-5", { hidden: !showContent() }]}>
          {/* Open charts, one tab each. Tabs shrink to fit rather than scroll:
              overflow-x-auto would also make the strip scroll vertically by the
              1px its tabs overlap the bottom line. */}
          <Show when={tabs().length > 0}>
            <div class="-mb-2 flex items-end gap-1 border-b border-line px-1" role="tablist" aria-label="Open charts">
              <For each={tabs()} keyed={(t) => t.id}>
                {(t) => (
                  <div
                    role="tab"
                    aria-selected={t().id === activeId() ? "true" : "false"}
                    class={[
                      // Browser-style tabs: the active one sits in front, joined
                      // to the strip's bottom line; the others are recessed.
                      "group -mb-px flex min-w-0 max-w-[15rem] cursor-pointer overflow-hidden items-center gap-2 rounded-t-[10px] border py-1.5 pl-3 pr-1.5 text-[0.85rem] font-medium",
                      {
                        "border-line border-b-panel bg-panel text-fg shadow-[0_-1px_6px_rgba(0,0,0,0.04)]":
                          t().id === activeId(),
                        "border-transparent text-muted hover:bg-panel-2 hover:text-fg": t().id !== activeId(),
                      },
                    ]}
                    title={`${tabTitle(t().birth)} · ${t().birth.place} · ${t().birth.date} ${t().birth.time}${t().birth.chartId ? "" : " · unsaved"}`}
                    onClick={() => activate(t().id)}
                    onAuxClick={(e) => {
                      // Middle-click closes, as in a browser.
                      if (e.button === 1) closeChart(t().id);
                    }}
                  >
                    {/* A small North Indian chart: the square with its diamond. */}
                    <svg
                      class={[
                        "h-3.5 w-3.5 shrink-0",
                        { "text-accent": t().id === activeId(), "text-faint": t().id !== activeId() },
                      ]}
                      viewBox="0 0 16 16"
                      fill="none"
                      stroke="currentColor"
                      stroke-width="1.4"
                      aria-hidden="true"
                    >
                      <rect x="1.5" y="1.5" width="13" height="13" rx="1.5" />
                      <path d="M8 1.5 14.5 8 8 14.5 1.5 8Z" />
                      <path d="M1.5 1.5l13 13M14.5 1.5l-13 13" stroke-width="0.9" opacity="0.6" />
                    </svg>
                    <span class={["truncate", { italic: !t().birth.chartId }]}>{tabTitle(t().birth)}</span>
                    <button
                      class="grid h-5 w-5 shrink-0 place-items-center rounded text-[0.95rem] leading-none text-faint hover:bg-line hover:text-fg"
                      title="Close chart"
                      aria-label={`Close ${tabTitle(t().birth)}`}
                      onClick={(e) => {
                        e.stopPropagation();
                        closeChart(t().id);
                      }}
                    >
                      ×
                    </button>
                  </div>
                )}
              </For>
              <button
                class="mb-1 ml-0.5 grid h-7 w-7 shrink-0 place-items-center self-center rounded-lg text-[1.1rem] text-muted hover:bg-panel-2 hover:text-fg"
                title="New chart"
                aria-label="New chart"
                onClick={newChart}
              >
                +
              </button>
            </div>
          </Show>
          {/* Top-level content tabs; the tools wrap in a narrow window. */}
          <div class="flex flex-wrap gap-1 border-b border-line">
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
                  <Show when={(id === "chart" || id === "tithi" || id === "tajaka" || id === "misc") && unsaved(id)}>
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
                  <button class={TOOL} title="Edit birth data" aria-label="Edit birth data" onClick={() => editBirth()}>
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

          {/* Every open chart stays mounted (hidden when not the active
                tab), so each is as it was left when its tab is shown again. */}
          <For each={tabs()} keyed={(t) => t.id}>
            {(t) => (
              <ChartSession
                tab={t}
                active={t().id === activeId()}
                view={tab()}
                epoch={epoch()}
                base={sessionBase}
                settings={castSettings}
                setBirth={(b) => setTabBirth(t().id, b)}
                register={(api) => setSessions((m) => ({ ...m, [t().id]: api }))}
                layout={(k) => layoutOf(k)[0]()}
                setLayout={(k, u) => layoutOf(k)[1](u)}
                paletteOpen={paletteOpen()}
                tajakaOpts={tajakaOpts()}
                setTajakaOpts={setTajakaOpts}
              />
            )}
          </For>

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
              place={
                chart() && activeTab()
                  ? { latitude: activeTab()!.birth.latitude, longitude: activeTab()!.birth.longitude }
                  : null
              }
            />
          </div>
        </div>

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
            sex={sex}
            setSex={setSex}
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
            loading={sheetLoading}
            error={sheetError}
            onCast={() => {
              rememberPrashnaPlace();
              void castFromSheet();
            }}
            prashnaPlace={() => prashnaTarget().place}
            onPrashna={fillPrashna}
            onSaveAndCast={async () => {
              rememberPrashnaPlace();
              const saved = await saveRecord(draft());
              if (saved) setDraftChartId(saved.chartId);
              flush();
              void castFromSheet();
            }}
            onCancel={closeSheet}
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
    </>
  );
}

export default App;
