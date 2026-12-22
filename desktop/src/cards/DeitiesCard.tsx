import { For, Show } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import type { JSX } from "@solidjs/web";
import { SELECT, TH_ROW } from "../lib/ui";
import { useChart } from "../chart/ChartContext";
import { createFetched } from "../lib/fetched";
import type { Deity, DeityOptions } from "../lib/types";

/** Bodies to show, in engine order, with their D1-chart key and label. */
const BODIES: { key: string; label: string }[] = [
  { key: "Ascendant", label: "Asc" },
  { key: "Sun", label: "Sun" },
  { key: "Moon", label: "Moon" },
  { key: "Mars", label: "Mars" },
  { key: "Mercury", label: "Mercury" },
  { key: "Jupiter", label: "Jupiter" },
  { key: "Venus", label: "Venus" },
  { key: "Saturn", label: "Saturn" },
  { key: "Rahu", label: "Rahu" },
  { key: "Ketu", label: "Ketu" },
];

const RASHIS = ["Ari", "Tau", "Gem", "Can", "Leo", "Vir", "Lib", "Sco", "Sag", "Cap", "Aqu", "Pis"];
const fmtPos = (lon: number): string => {
  const l = ((lon % 360) + 360) % 360;
  const s = Math.floor(l / 30);
  const d = l - s * 30;
  const deg = Math.floor(d);
  const min = Math.floor((d - deg) * 60);
  return `${RASHIS[s]} ${deg}°${String(min).padStart(2, "0")}'`;
};

/** The deities card's persisted state: which varga's deities to show. */
export type DeitiesCardConfig = { varga: string };

/** Presiding deities (BPHS) of a chosen Parasari varga, per planet — derived
 * from each body's D1 longitude. */
export function DeitiesCard(p: { config: DeitiesCardConfig; onConfig: (c: DeitiesCardConfig) => void }): JSX.Element {
  const ctx = useChart();
  const d1 = () => (ctx.chart() ? ctx.vargaByCode(ctx.chart()!, "D1") : undefined);
  const options = createFetched(
    () => true,
    () => invoke<DeityOptions>("deity_options"),
  );
  const vargas = () => options()?.vargas ?? [];
  const vargaName = () => vargas().find((v) => v.code === p.config.varga)?.name ?? "";

  // Each body's D1 longitude (ascendant included), skipping any the chart
  // lacks, with its presiding deity from the engine.
  const deities = createFetched(
    () => {
      const chart = d1();
      if (!chart) return null;
      const bodies = BODIES.flatMap((b) => {
        const lon = b.key === "Ascendant" ? chart.ascendant : chart.planets[b.key]?.position;
        return lon == null ? [] : [{ ...b, lon }];
      });
      return { bodies, varga: p.config.varga };
    },
    async ({ bodies, varga }) => {
      const found = await invoke<(Deity | null)[]>("deities_for", { varga, longitudes: bodies.map((b) => b.lon) });
      return bodies.flatMap((b, i) => {
        const deity = found[i];
        return deity ? [{ ...b, deity }] : [];
      });
    },
  );
  const rows = () => deities() ?? [];

  return (
    <div class="flex h-full w-full flex-col overflow-auto">
      <Show when={d1()}>
        <div class="mb-2 flex items-center gap-3">
          <select class={SELECT} onChange={(e) => p.onConfig({ ...p.config, varga: e.currentTarget.value })}>
            <For each={vargas()}>
              {(v) => (
                <option value={v.code} selected={v.code === p.config.varga}>
                  {v.code} · {v.name}
                </option>
              )}
            </For>
          </select>
          <span class="text-[0.66rem] text-faint">{vargaName()} presiding deities</span>
        </div>
        <table class="w-full border-collapse text-[0.74rem]">
          <thead>
            <tr class={`${TH_ROW} [&>th]:px-1.5 [&>th]:py-1.5 [&>th]:text-left`}>
              <th>Body</th>
              <th>D1</th>
              <th>Deity</th>
              <th>Signification</th>
            </tr>
          </thead>
          <tbody>
            <For each={rows()}>
              {(r) => (
                <tr class="align-top [&>td]:border-t [&>td]:border-line [&>td]:px-1.5 [&>td]:py-1 hover:bg-panel-2">
                  <td class="font-semibold text-muted">{r.label}</td>
                  <td class="whitespace-nowrap tabular-nums text-muted">{fmtPos(r.lon)}</td>
                  <td class="whitespace-nowrap font-semibold">
                    {r.deity.name}
                    <Show when={r.deity.meta}>
                      <span class="block text-[0.66rem] font-normal text-faint">{r.deity.meta}</span>
                    </Show>
                  </td>
                  <td class="text-muted">{r.deity.description}</td>
                </tr>
              )}
            </For>
          </tbody>
        </table>
      </Show>
    </div>
  );
}
