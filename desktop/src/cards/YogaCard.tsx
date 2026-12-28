import { createMemo, For, Show } from "solid-js";
import type { JSX } from "@solidjs/web";
import { createFetched } from "../lib/fetched";
import { invoke } from "@tauri-apps/api/core";
import { useChart } from "../chart/ChartContext";

type YogaRow = {
  group: string;
  name: string;
  definition: string;
  result: string;
  planets: string[];
  /** "JHora", or "Raman 114" for a combination from Raman's book. */
  source: string;
  /** For a Raman yoga JHora also defines differently: JHora's name for it. */
  differsFrom: string | null;
  /** The charts searched that it holds in. */
  houses: ("rasi" | "chalit")[];
};

/** How houses and conjunctions are read. */
type YogaHouses = "rasi" | "chalit" | "both";

/** Each catalogue has its own look: JHora's rows plain with an outlined tag,
 * Raman's with an accent edge and a tinted tag. */
const isRaman = (y: YogaRow) => y.source.startsWith("Raman");

/** A yoga card's persisted state: the group and catalogue shown, the
 * divisional chart read, and how its houses are read. */
export type YogaCardConfig = { group?: string; source?: string; varga?: string; houses?: YogaHouses };

const HOUSES: { key: YogaHouses; label: string }[] = [
  { key: "both", label: "Rasi and bhava chalit" },
  { key: "rasi", label: "Rasi only" },
  { key: "chalit", label: "Bhava chalit only" },
];

/** Where a yoga holds, for its tag. */
const heldIn = (y: YogaRow) => y.houses.map((h) => (h === "rasi" ? "Rasi" : "Chalit")).join(" + ");

const SOURCES = [
  { key: "All", label: "All sources" },
  { key: "JHora", label: "Jagannatha Hora" },
  { key: "Raman", label: "Raman's 300" },
];

/** The yogas in a chart, from Jagannatha Hora's catalogue and from B.V.
 * Raman's *Three Hundred Important Combinations*, under their groups, each
 * with the planets forming it, its definition and its results. Any
 * divisional chart can be read in place of the rasi chart. */
export function YogaCard(p: { config: YogaCardConfig; onConfig: (c: YogaCardConfig) => void }): JSX.Element {
  const ctx = useChart();
  const varga = () => p.config.varga ?? "D1";
  const houses = () => p.config.houses ?? "both";
  const rows = createFetched(
    () => {
      const birth = ctx.castBirth();
      return birth ? { birth, varga: varga(), houses: houses() } : null;
    },
    ({ birth, varga, houses }) => invoke<YogaRow[]>("get_yogas", { birth, varga, houses }).catch(() => null),
  );
  const source = () => p.config.source ?? "All";
  const fromSource = createMemo(() =>
    (rows() ?? []).filter((r) => source() === "All" || r.source.split(" ")[0] === source()),
  );
  const groups = createMemo(() => [...new Set(fromSource().map((r) => r.group))]);
  const group = () => p.config.group ?? "All";
  // JHora yogas that Raman restates differently in this chart.
  const restated = createMemo(() => new Set((rows() ?? []).flatMap((r) => (r.differsFrom ? [r.differsFrom] : []))));
  const shown = createMemo(() => fromSource().filter((r) => group() === "All" || r.group === group()));
  const SELECT = "rounded border border-line bg-panel-2 px-1.5 py-0.5";
  return (
    <div class="flex h-full flex-col gap-2 text-[0.76rem]">
      <div class="flex flex-wrap items-center gap-2">
        <select
          class={SELECT}
          title="The chart the yogas are read in"
          onChange={(e) => p.onConfig({ ...p.config, varga: e.currentTarget.value })}
        >
          <For each={ctx.chart()?.vargas ?? [{ code: "D1", name: "Rasi" }]}>
            {(o) => (
              <option value={o.code} selected={o.code === varga()}>
                {o.code} · {o.name}
              </option>
            )}
          </For>
        </select>
        <select
          class={SELECT}
          title="How houses and conjunctions are read: by sign in the rasi, by bhava in the chalit. Dignity, lordship and aspects always go by sign."
          onChange={(e) => p.onConfig({ ...p.config, houses: e.currentTarget.value as YogaHouses })}
        >
          <For each={HOUSES}>
            {(o) => (
              <option value={o.key} selected={o.key === houses()}>
                {o.label}
              </option>
            )}
          </For>
        </select>
        <select class={SELECT} onChange={(e) => p.onConfig({ ...p.config, source: e.currentTarget.value })}>
          <For each={SOURCES}>
            {(o) => (
              <option value={o.key} selected={o.key === source()}>
                {o.label}
              </option>
            )}
          </For>
        </select>
        <select class={SELECT} onChange={(e) => p.onConfig({ ...p.config, group: e.currentTarget.value })}>
          <option value="All" selected={group() === "All"}>
            All groups
          </option>
          <For each={groups()}>
            {(g) => (
              <option value={g} selected={g === group()}>
                {g}
              </option>
            )}
          </For>
        </select>
        <Show when={rows()}>
          <span class="text-faint">
            {shown().length} yoga{shown().length === 1 ? "" : "s"}
          </span>
        </Show>
      </div>
      <Show when={rows()} fallback={<p class="text-faint">{rows.loading ? "Computing…" : "Unavailable."}</p>}>
        <div class="min-h-0 flex-1 overflow-auto">
          <For each={shown()} fallback={<p class="text-faint">None in this group.</p>}>
            {(y) => (
              <div
                class={[
                  "border-b border-line py-1.5 last:border-b-0",
                  { "border-l-2 border-l-accent pl-2": isRaman(y), "pl-2.5": !isRaman(y) },
                ]}
              >
                <div class="flex flex-wrap items-baseline gap-x-2">
                  <span class="font-semibold text-fg">{y.name}</span>
                  <span
                    class={
                      isRaman(y)
                        ? "rounded bg-accent-soft px-1 text-[0.66rem] font-semibold text-accent"
                        : "rounded border border-line-strong px-1 text-[0.66rem] text-muted"
                    }
                    title={isRaman(y) ? "B.V. Raman, Three Hundred Important Combinations" : "Jagannatha Hora"}
                  >
                    {isRaman(y) ? y.source.replace("Raman ", "Raman #") : "JHora"}
                  </span>
                  <span
                    class="rounded border border-line px-1 text-[0.66rem] text-muted"
                    title={`Holds in the ${y.houses.map((h) => (h === "rasi" ? "rasi chart" : "bhava chalit")).join(" and the ")}`}
                  >
                    {heldIn(y)}
                  </span>
                  <span class="text-[0.68rem] text-faint">{y.group}</span>
                  <Show when={y.planets.length}>
                    <span class="text-accent">{y.planets.join(", ")}</span>
                  </Show>
                </div>
                <div class="text-muted">
                  <Show when={y.differsFrom}>
                    {(j) => (
                      <span class="mr-1 font-semibold text-accent" title={`JHora's ${j()} is defined differently`}>
                        Raman's condition (differs from JHora's {j()}):
                      </span>
                    )}
                  </Show>
                  <Show when={!isRaman(y) && restated().has(y.name)}>
                    <span class="mr-1 font-semibold text-muted" title="Raman's version is listed separately">
                      JHora's condition:
                    </span>
                  </Show>
                  {y.definition}
                </div>
                <div class="text-fg">{y.result}</div>
              </div>
            )}
          </For>
        </div>
      </Show>
    </div>
  );
}
