import { createMemo, For, Show } from "solid-js";
import type { JSX } from "@solidjs/web";
import { createFetched } from "../lib/fetched";
import { invoke } from "@tauri-apps/api/core";
import { useChart } from "../chart/ChartContext";

type YogaRow = { group: string; name: string; definition: string; result: string; planets: string[] };

/** The yogas Jagannatha Hora finds in the rasi chart, under its groups,
 * each with the planets forming it, JHora's definition and its results. */
export function YogaCard(p: { config: { group?: string }; onConfig: (c: { group?: string }) => void }): JSX.Element {
  const ctx = useChart();
  const rows = createFetched(
    () => ctx.castBirth(),
    (birth) => invoke<YogaRow[]>("get_yogas", { birth }).catch(() => null),
  );
  const groups = createMemo(() => [...new Set((rows() ?? []).map((r) => r.group))]);
  const group = () => p.config.group ?? "All";
  const shown = createMemo(() => (rows() ?? []).filter((r) => group() === "All" || r.group === group()));
  return (
    <div class="flex h-full flex-col gap-2 text-[0.76rem]">
      <div class="flex flex-wrap items-center gap-2">
        <select
          class="rounded border border-line bg-panel-2 px-1.5 py-0.5"
          value={group()}
          onChange={(e) => p.onConfig({ ...p.config, group: e.currentTarget.value })}
        >
          <option value="All">All groups</option>
          <For each={groups()}>{(g) => <option value={g}>{g}</option>}</For>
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
                  <span class="text-[0.68rem] text-faint">{y.group}</span>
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
