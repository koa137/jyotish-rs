import { createSignal, createEffect, createMemo, onCleanup, onSettled, untrack, Show, For } from "solid-js";
import type { JSX } from "@solidjs/web";
import { invoke } from "@tauri-apps/api/core";
import { createFetched } from "../lib/fetched";
import { nowInZone } from "../lib/nowInZone";
import { formatOffset } from "../lib/rectify";
import { birthPayload, castMoment, type BirthRecord, type CastSettings } from "../lib/chartTabs";
import type { BirthPayload, ChartResponse, TithiPravesha, Tajaka, TajakaOpts, TransitResponse } from "../lib/types";
import { SELECT } from "../lib/ui";
import { toast } from "../lib/toast";
import { ChartProvider, type ChartCtx } from "../chart/ChartContext";
import type { Dashboard, Workspace as WS } from "../workspace/layout";
import { Workspace } from "../workspace/Workspace";
import { ProgressionView } from "../misc/ProgressionView";
import { AnnualView, OfficeBearers, TajakaControls } from "./AnnualView";

/** The top-level content tabs. */
export type View = "chart" | "tithi" | "tajaka" | "misc" | "compare" | "ephemeris";
/** The workspace tabs whose card layouts are saved. */
export type LayoutTab = "chart" | "tithi" | "tajaka" | "misc";

/** An open chart. `seed` is a cast already made for `birth` (from the birth
 * sheet), which the session shows instead of casting again; a new seed object
 * replaces what the session shows. */
export type ChartTab = {
  id: string;
  birth: BirthRecord;
  seed?: { chart: ChartResponse; payload: BirthPayload; /** The settings epoch it was cast in. */ epoch: number };
};

/** What the app reads from, and does to, an open chart. */
export type SessionApi = {
  chart: () => ChartResponse | null;
  loading: () => boolean;
  offset: () => number;
  /** Set the rectification offset and re-cast (debounced). */
  nudge: (offset: number) => void;
  /** Fold the rectification offset into the birth record; returns the record. */
  applyRectification: () => BirthRecord;
};

/** The chart context's parts every open chart shares (display settings and
 * app-level actions); each session adds its own chart, birth and transits. */
export type SessionBase = Omit<
  ChartCtx,
  | "chart"
  | "castBirth"
  | "natalJd"
  | "place"
  | "birthSummary"
  | "transit"
  | "rectify"
  | "setError"
  | "annualDays"
  | "mudda"
>;

/** One open chart: its cast, rectification, transits and the Chart, Tithi
 * Pravesha, Tajaka and Progressions views. Every tab's session stays mounted
 * (hidden when not the active tab), so all of it is as it was left when the
 * tab is shown again. */
export function ChartSession(props: {
  tab: () => ChartTab;
  active: boolean;
  view: View;
  /** Bumped when a calculation setting changes: the chart re-casts (the
   * active tab at once, the others when next shown). */
  epoch: number;
  base: SessionBase;
  settings: () => CastSettings;
  setBirth: (b: BirthRecord) => void;
  /** Called once the session has mounted; the app drops it when the tab closes. */
  register: (api: SessionApi) => void;
  layout: (k: LayoutTab) => Dashboard;
  setLayout: (k: LayoutTab, update: (d: Dashboard) => Dashboard) => void;
  paletteOpen: boolean;
  tajakaOpts: TajakaOpts;
  setTajakaOpts: (o: TajakaOpts) => void;
}): JSX.Element {
  const birth = () => props.tab().birth;
  const [chart, setChart] = createSignal<ChartResponse | null>(null);
  // The exact payload of the shown chart — reused for dasha drill-down etc.
  const [castBirth, setCastBirth] = createSignal<BirthPayload | null>(null);
  const [loading, setLoading] = createSignal(false);
  const [error, setError] = createSignal<string | null>(null);
  // Birth-time rectification: seconds added to the recorded time when casting.
  const [offset, setOffset] = createSignal(0);
  // 0 = the Tajaka annual chart; 1–11 = that year's monthly charts.
  const [tajakaMonth, setTajakaMonth] = createSignal(0);

  // Each cast takes a ticket; a slower earlier cast (rapid rectification
  // nudges) must not overwrite a newer one when it resolves.
  let seq = 0;
  async function cast() {
    const p = birthPayload(birth(), offset(), props.settings());
    const mine = ++seq;
    if ("error" in p) {
      setError(p.error);
      setLoading(false);
      return;
    }
    setLoading(true);
    try {
      const result = await invoke<ChartResponse>("cast_chart", { birth: p });
      if (mine !== seq) return;
      setChart(result);
      setCastBirth(p);
      setError(null);
    } catch (err) {
      if (mine !== seq) return;
      setError(String(err));
      toast(`Couldn't cast the chart: ${err}`, { kind: "error" });
    } finally {
      if (mine === seq) setLoading(false);
    }
  }

  // Show a seed when one arrives; otherwise cast when the settings have
  // changed since the last cast, but only while this tab is showing.
  let lastSeed: ChartTab["seed"];
  let castAt = -1;
  createEffect(
    () => ({ seed: props.tab().seed, epoch: props.epoch, active: props.active }),
    ({ seed, epoch, active }) => {
      if (seed && seed !== lastSeed) {
        lastSeed = seed;
        castAt = seed.epoch;
        ++seq; // a cast in flight is for the old data
        clearTimeout(rectTimer);
        setChart(seed.chart);
        setCastBirth(seed.payload);
        setOffset(0);
        setError(null);
        setLoading(false);
      }
      // A seed cast before a settings change re-casts at once.
      if (active && castAt !== epoch) {
        castAt = epoch;
        // The cast reads the birth data and settings as they are now; only
        // the epoch and the tab showing are what this effect re-runs on.
        untrack(() => void cast());
      }
    },
  );

  let rectTimer: number | undefined;
  onCleanup(() => clearTimeout(rectTimer));
  const nudge = (next: number) => {
    setOffset(next);
    if (!chart()) return;
    clearTimeout(rectTimer);
    rectTimer = setTimeout(() => void cast(), 120) as unknown as number;
  };
  /** The cast moment is unchanged, so nothing re-casts. */
  const applyRectification = (): BirthRecord => {
    const b = birth();
    if (!offset()) return b;
    const m = castMoment(b, offset());
    const next = { ...b, date: m.date, time: m.time };
    props.setBirth(next);
    setOffset(0);
    clearTimeout(rectTimer);
    return next;
  };
  // Registered once mounted: a component body may not write app state.
  onSettled(() => {
    props.register({ chart, loading, offset, nudge, applyRectification });
  });

  const julianTag = () => (birth().calendar === "Julian" ? " (Julian)" : "");
  const birthSummary = () => {
    const b = birth();
    const m = castMoment(b, offset());
    const shift = offset() ? ` (rectified ${formatOffset(offset())})` : "";
    return `${b.name ? b.name + " · " : ""}${b.place} · ${m.date}${julianTag()} ${m.time}${shift} · ${b.timezone}`;
  };

  // --- Transit (gochara) state, shared by the Transit table + chart cards. ---
  // Each field defaults to the natal chart's place and to "now" there, and is
  // reset to those whenever the chart's place or day changes. They are
  // writable derived signals, so the reset lands in the same flush as the
  // chart. Nudging the birth time (rectification) leaves the transit alone.
  const transitHome = createMemo(
    () => {
      const b = castBirth();
      if (!b) return null;
      const key = `${b.latitude},${b.longitude},${b.timezone},${b.year}-${b.month}-${b.day}`;
      return { key, place: birth().place, lat: b.latitude, lon: b.longitude, zone: b.timezone };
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

  const ctx: ChartCtx = {
    ...props.base,
    chart,
    castBirth,
    natalJd: () => chart()?.jdUt ?? null,
    place: () => birth().place,
    setError: (e) => {
      if (e) toast(e, { kind: "error" });
    },
    birthSummary,
    rectify: {
      offset,
      setOffset: nudge,
      castMoment: () => {
        const m = castMoment(birth(), offset());
        return `${m.date} ${m.time}`;
      },
      apply: () => void applyRectification(),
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
      now: () => {
        const n = nowInZone(tZone());
        setTDate(n.date);
        setTTime(n.time);
      },
      data: transitData,
    },
  };

  const chartDash = () => props.layout("chart");
  const activeWs = () => chartDash().workspaces.find((w) => w.id === chartDash().active)!;
  const updateWs = (ws: WS) =>
    props.setLayout("chart", (d) => ({ ...d, workspaces: d.workspaces.map((w) => (w.id === ws.id ? ws : w)) }));

  return (
    <ChartProvider value={ctx}>
      <div class={{ hidden: !props.active }}>
        {/* Every view stays mounted (hidden, not unmounted) so its state —
          computed annual charts, panel selections — persists across switches. */}
        <div class={{ hidden: props.view !== "chart" }}>
          <Show
            when={chart()}
            fallback={<p class="p-6 text-faint">{loading() ? "Casting…" : (error() ?? "No chart yet.")}</p>}
          >
            <Workspace
              workspace={activeWs()}
              onChange={updateWs}
              paletteOpen={props.paletteOpen}
              lookup={(id) => chartDash().workspaces.find((w) => w.id === id)}
            />
          </Show>
        </div>

        <div class={{ hidden: props.view !== "tithi" }}>
          <AnnualView<TithiPravesha>
            label="Tithi Pravesha"
            natal={ctx}
            dashboard={props.layout("tithi")}
            onDashboard={(u) => props.setLayout("tithi", u)}
            paletteOpen={props.paletteOpen}
            chartKey={0}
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

        <div class={{ hidden: props.view !== "tajaka" }}>
          <AnnualView<Tajaka>
            label="Tajaka"
            natal={ctx}
            dashboard={props.layout("tajaka")}
            onDashboard={(u) => props.setLayout("tajaka", u)}
            paletteOpen={props.paletteOpen}
            chartKey={0}
            command="tajaka_chart"
            args={() => ({ opts: props.tajakaOpts, month: tajakaMonth() })}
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
                <TajakaControls opts={props.tajakaOpts} onOpts={props.setTajakaOpts} />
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

        <div class={{ hidden: props.view !== "misc" }}>
          <ProgressionView
            natal={ctx}
            dashboard={props.layout("misc")}
            onDashboard={(u) => props.setLayout("misc", u)}
            paletteOpen={props.paletteOpen}
            chartKey={0}
          />
        </div>
      </div>
    </ChartProvider>
  );
}
