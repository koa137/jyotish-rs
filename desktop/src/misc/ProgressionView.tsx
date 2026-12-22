import { createEffect, createMemo, createSignal, For, Show } from "solid-js";
import type { JSX } from "@solidjs/web";
import { invoke } from "@tauri-apps/api/core";
import type { BirthPayload, Progression } from "../lib/types";
import { COMPUTE_BTN, SELECT } from "../lib/ui";
import { nowInZone } from "../lib/nowInZone";
import { calendarOf, inCalendar } from "../lib/calendar";
import { ChartProvider, type ChartCtx } from "../chart/ChartContext";
import { Workspace } from "../workspace/Workspace";
import type { Dashboard, Workspace as WS } from "../workspace/layout";

type Kind = "solar" | "nakshatra" | "scd" | "bhrigu";
const SEED_BODIES = ["Moon", "Lagna", "Sun", "Mars", "Mercury", "Jupiter", "Venus", "Saturn"];
const SOLAR_VARGAS = [
  "D1",
  "D2",
  "D3",
  "D4",
  "D7",
  "D9",
  "D10",
  "D12",
  "D16",
  "D20",
  "D24",
  "D27",
  "D30",
  "D40",
  "D45",
  "D60",
];
const SEG = "rounded-md px-3 py-1 text-[0.8rem] font-semibold transition-colors";

/** The Progressions tab, after JHora (its Miscellany → Progressions): the natal chart progressed to a
 * chosen date, shown in the same card workspace as the Chart tab.
 * - Solar: the chart for when the Sun had moved 30°/D a year (D the chosen
 *   varga), so that varga's Sun advances one sign a year.
 * - Nakshatra dasa: the natal chart rotated so the seed body sits where the
 *   running dasha puts it (one nakshatra per mahadasha, equal sub-arcs below).
 * - Sudarsana Chakra: the natal chart rotated one sign per year of age.
 * - Bhrigu Pada: each planet advanced at its own cycle; lagna and nodes stay.
 */
export function ProgressionView(props: {
  natal: ChartCtx;
  dashboard: Dashboard;
  /** Takes an update of the current dashboard (a signal setter). */
  onDashboard: (update: (d: Dashboard) => Dashboard) => void;
  paletteOpen: boolean;
  /** Changes when another chart is opened or started; the tab then waits for Compute again. */
  chartKey: number;
}): JSX.Element {
  const natalBirth = () => props.natal.castBirth();
  const zone = createMemo(() => natalBirth()?.timezone ?? "+00:00");
  const [kind, setKind] = createSignal<Kind>("solar");
  // "Now" in the natal zone; editable, and reset when a chart in another zone is cast.
  // Dates here are in the chart's calendar (a Julian chart progresses to a
  // Julian date), so "now" is today written in that calendar.
  const cal = () => calendarOf(natalBirth()?.calendar);
  const today = () => inCalendar(nowInZone(zone()).date, cal());
  const [date, setDate] = createSignal(() => today());
  const [time, setTime] = createSignal(() => nowInZone(zone()).time);
  const [varga, setVarga] = createSignal("D1");
  const [dasha, setDasha] = createSignal("Vimshottari");
  const [seedBody, setSeedBody] = createSignal("Moon");
  // Nothing is progressed until Compute is pressed for the current chart;
  // after that the tab stays live for it. Results are tagged with the chart
  // they were for, so a previous chart's progression never shows.
  const [computedFor, setComputedFor] = createSignal<number | null>(null);
  const computed = () => computedFor() === props.chartKey;
  // Each result carries the kind and moment it was cast for, so while a new
  // request is in flight (or after one fails) the cards and summary describe
  // the chart actually shown, not the controls' new values.
  const [cast, setCast] = createSignal<{ key: number; p: Progression; kind: Kind; when: string } | null>(null);
  const shown = () => {
    const c = cast();
    return computed() && c?.key === props.chartKey ? c : null;
  };
  const prog = () => shown()?.p ?? null;
  const shownKind = () => shown()?.kind ?? kind();
  const [loading, setLoading] = createSignal(false);

  // A newer request supersedes a slower earlier one.
  let seq = 0;
  // The backend request, built where its reads are tracked.
  const request = () => {
    const birth = natalBirth();
    if (!computed() || !birth) return null;
    const [year, month, day] = date().split("-").map(Number);
    const [hour, minute, second = 0] = time().split(":").map(Number);
    if (![year, month, day, hour, minute].every(Number.isFinite)) return null;
    return {
      birth,
      at: {
        year,
        month,
        day,
        hour,
        minute,
        second,
        timezone: birth.timezone,
        latitude: birth.latitude,
        longitude: birth.longitude,
      },
      opts: { kind: kind(), varga: varga(), dasha: dasha(), seedBody: seedBody() },
      key: props.chartKey,
      when: `${date()} ${time()}`,
    };
  };
  async function calculate({ key, when, ...req }: NonNullable<ReturnType<typeof request>>) {
    const mine = ++seq;
    setLoading(true);
    try {
      const p = await invoke<Progression>("progressed_chart", req);
      if (mine === seq) setCast({ key, p, kind: req.opts.kind, when });
    } catch (err) {
      if (mine === seq) props.natal.setError(String(err));
    } finally {
      if (mine === seq) setLoading(false);
    }
  }
  createEffect(request, (req) => {
    if (req) void calculate(req);
  });

  // Solar progressions are real moments; a nakshatra progression is the natal
  // chart rotated, so cards that recompute from a birth use the natal one.
  const castBirth = createMemo<BirthPayload | null>(() => {
    const p = prog();
    const b = natalBirth();
    if (!p || !b) return null;
    return shownKind() === "solar" ? { ...b, ...p.parts } : b;
  });
  const ctx: ChartCtx = {
    ...props.natal,
    chart: () => prog()?.chart ?? null,
    castBirth,
    birthSummary: () => {
      const c = shown();
      return c ? `${c.p.label} · ${c.when}${cal() === "Julian" ? " (Julian)" : ""}` : props.natal.birthSummary();
    },
  };

  const activeWs = () => props.dashboard.workspaces.find((w) => w.id === props.dashboard.active)!;
  const updateWs = (ws: WS) =>
    props.onDashboard((d) => ({ ...d, workspaces: d.workspaces.map((w) => (w.id === ws.id ? ws : w)) }));
  const dashaNames = () => props.natal.dashaList().map((d) => d.name);

  return (
    <div class="flex flex-col gap-3">
      <div class="flex flex-wrap items-center gap-x-4 gap-y-2">
        <div class="inline-flex rounded-lg bg-panel-2 p-0.5">
          <For
            each={
              [
                ["solar", "Solar", "Solar progression: the chart for when the Sun had moved 30°/D a year"],
                [
                  "nakshatra",
                  "Nakshatra dasa",
                  "Nakshatra dasa progression: the natal chart rotated to where the running dasha puts the seed",
                ],
                [
                  "scd",
                  "Sudarsana Chakra",
                  "Sudarsana Chakra dasa progression: the natal chart rotated one sign per year",
                ],
                [
                  "bhrigu",
                  "Bhrigu Pada",
                  "Bhrigu Pada progression: each planet advanced at its own cycle (Sun 19, Moon 45, Mars 14, Mercury 46, Jupiter 83, Venus 27, Saturn 30 years); lagna and nodes stay natal",
                ],
              ] as const
            }
          >
            {([id, label, title]) => (
              <button
                title={title}
                class={[SEG, { "bg-accent text-on-accent": kind() === id, "text-muted hover:text-fg": kind() !== id }]}
                onClick={() => setKind(id)}
              >
                {label}
              </button>
            )}
          </For>
        </div>
        <div class="flex items-center gap-1.5">
          <span class="text-[0.72rem] text-faint">Progress to</span>
          <input
            class={SELECT}
            type={cal() === "Julian" ? "text" : "date"}
            placeholder="YYYY-MM-DD"
            value={date()}
            onChange={(e) => setDate(e.currentTarget.value)}
          />
          <input class={SELECT} type="time" step="1" value={time()} onChange={(e) => setTime(e.currentTarget.value)} />
          <button
            class="rounded-md px-2 py-1 text-[0.78rem] text-muted hover:bg-panel-2 hover:text-fg"
            onClick={() => {
              const n = nowInZone(zone());
              setDate(inCalendar(n.date, cal()));
              setTime(n.time);
            }}
          >
            Now
          </button>
        </div>
        <Show when={kind() === "solar" || kind() === "nakshatra"}>
          <Show
            when={kind() === "solar"}
            fallback={
              <div class="flex items-center gap-1.5">
                <select
                  class={SELECT}
                  title="Dasha whose running periods move the seed"
                  onChange={(e) => setDasha(e.currentTarget.value)}
                >
                  <For each={dashaNames()}>
                    {(n) => (
                      <option value={n} selected={n === dasha()}>
                        {n}
                      </option>
                    )}
                  </For>
                </select>
                <select class={SELECT} title="Seed body" onChange={(e) => setSeedBody(e.currentTarget.value)}>
                  <For each={SEED_BODIES}>
                    {(b) => (
                      <option value={b} selected={b === seedBody()}>
                        {b === "Moon" ? "Moon (seed)" : b}
                      </option>
                    )}
                  </For>
                </select>
              </div>
            }
          >
            <select
              class={SELECT}
              title="The varga whose Sun moves one sign a year"
              onChange={(e) => setVarga(e.currentTarget.value)}
            >
              <For each={SOLAR_VARGAS}>
                {(v) => (
                  <option value={v} selected={v === varga()}>
                    1 sign/yr in {v}
                  </option>
                )}
              </For>
            </select>
          </Show>
        </Show>
      </div>

      <Show
        when={prog()}
        fallback={
          <Show
            when={computed()}
            fallback={
              <div>
                <button class={COMPUTE_BTN} onClick={() => setComputedFor(props.chartKey)}>
                  Compute
                </button>
              </div>
            }
          >
            <p class="text-[0.82rem] text-faint">{loading() ? "Progressing…" : "No progression yet."}</p>
          </Show>
        }
      >
        {(p) => (
          <p class={["text-[0.82rem] text-muted", { "opacity-60": loading() }]}>
            <b class="text-fg">{p().label}</b> · age <b class="text-fg">{p().ageYears.toFixed(2)}</b> yrs ·{" "}
            {shownKind() === "solar" ? (
              <>
                Sun moved <b class="text-fg">{p().arc.toFixed(2)}°</b> · chart for <b class="text-fg">{p().moment}</b>
                {cal() === "Julian" ? " (Julian)" : ""}
              </>
            ) : shownKind() === "bhrigu" ? (
              <>planets advanced at their Bhrigu cycles · lagna and nodes natal</>
            ) : (
              <>
                natal chart rotated <b class="text-fg">{p().arc.toFixed(2)}°</b>
              </>
            )}
          </p>
        )}
      </Show>

      <Show when={prog()}>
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
