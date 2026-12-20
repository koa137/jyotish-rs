import { createMemo, For, Show } from "solid-js";
import type { JSX } from "@solidjs/web";
import { createFetched } from "../lib/fetched";
import { invoke } from "@tauri-apps/api/core";
import { useChart } from "../chart/ChartContext";

type YogaRow = { group: string; name: string; definition: string; result: string; planets: string[]; source: string };

/** A yoga card's persisted state: the group and catalogue shown, and the
 * divisional chart read. */
export type YogaCardConfig = { group?: string; source?: string; varga?: string };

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
  const rows = createFetched(
    () => {
      const birth = ctx.castBirth();
      return birth ? { birth, varga: varga() } : null;
    },
    ({ birth, varga }) => invoke<YogaRow[]>("get_yogas", { birth, varga }).catch(() => null),
  );
  const source = () => p.config.source ?? "All";
  const fromSource = createMemo(() =>
    (rows() ?? []).filter((r) => source() === "All" || r.source.split(" ")[0] === source()),
  );
  const groups = createMemo(() => [...new Set(fromSource().map((r) => r.group))]);
  const group = () => p.config.group ?? "All";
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
              <div class="border-b border-line py-1.5 last:border-b-0">
                <div class="flex flex-wrap items-baseline gap-x-2">
                  <span class="font-semibold text-fg">{y.name}</span>
                  <span class="text-[0.68rem] text-faint">
                    {y.group} · {y.source === "JHora" ? "JHora" : y.source.replace("Raman ", "Raman #")}
                  </span>
                  <Show when={y.planets.length}>
                    <span class="text-accent">{y.planets.join(", ")}</span>
                  </Show>
                </div>
                <div class="text-muted">{y.definition}</div>
                <div class="text-fg">{y.result}</div>
              </div>
            )}
          </For>
        </div>
      </Show>
    </div>
  );
}
