import { createSignal, createEffect, createMemo, Show, For } from "solid-js";
import type { JSX } from "@solidjs/web";
import { invoke } from "@tauri-apps/api/core";
import type { BirthPayload, AnnualChart, Tajaka, TajakaOpts } from "../lib/types";
import { SELECT, COMPUTE_BTN } from "../lib/ui";
import { ChartProvider, type ChartCtx } from "../chart/ChartContext";
import type { Dashboard, Workspace as WS } from "../workspace/layout";
import { Workspace } from "../workspace/Workspace";

/** An annual-chart tab (Tithi Pravesha, Tajaka): a year bar that casts the
 * annual chart with the backend `command`, then the same card workspace as the Chart tab, fed
 * by a chart context for the annual moment. Every card — wheels, positions,
 * the dasha with its conditional-dasha checks, deities — reads the annual
 * chart, and the dashas consolidate into the annual year. */
export function AnnualView<T extends AnnualChart>(props: {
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
export function TajakaControls(p: { opts: TajakaOpts; onOpts: (o: TajakaOpts) => void }) {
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
export function OfficeBearers(p: { t: Tajaka }) {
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
        class="ml-1 rounded-md bg-accent px-2 py-1 text-[0.76rem] font-semibold text-on-accent"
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
