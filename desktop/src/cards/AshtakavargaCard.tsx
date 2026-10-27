import { For, Show, createSignal, type JSX } from "solid-js";
import { SELECT } from "../lib/ui";
import { useChart } from "../chart/ChartContext";

const SIGNS = ["Ari", "Tau", "Gem", "Can", "Leo", "Vir", "Lib", "Sco", "Sag", "Cap", "Aqu", "Pis"];
/** Row labels, aligned with the backend's BAV order (Sun..Saturn, then Lagna). */
const ROWS = ["Sun", "Moon", "Mars", "Merc", "Jup", "Ven", "Sat", "Asc"];
/** Planet keys into `VargaChart.planets`, aligned with ROWS (Asc handled apart). */
const KEYS = ["Sun", "Moon", "Mars", "Mercury", "Jupiter", "Venus", "Saturn"];

/** The ashtakavarga card's persisted state: which varga's table to show. */
export type AshtakavargaCardConfig = { varga: string };

/** Ashtakavarga bindu table for a chosen varga: one Bhinnashtakavarga row per
 * contributor (Sun..Saturn + Lagna) and the Sarvashtakavarga sum row. Each
 * row's occupied sign is tinted. */
export function AshtakavargaCard(p: {
  config: AshtakavargaCardConfig;
  onConfig: (c: AshtakavargaCardConfig) => void;
}): JSX.Element {
  const ctx = useChart();
  const [stage, setStage] = createSignal<"raw" | "trikona" | "ekadhipatya" | "pinda">("raw");
  const [pvr, setPvr] = createSignal(false);
  const varga = () => (ctx.chart() ? ctx.vargaByCode(ctx.chart()!, p.config.varga) : undefined);

  // The sign each row's body occupies in this varga, for the highlight.
  const occupiedSign = (row: number): number => {
    const v = varga();
    if (!v) return -1;
    const lon = row === 7 ? v.ascendant : v.planets[KEYS[row]]?.position;
    if (lon == null) return -1;
    return Math.floor((((lon % 360) + 360) % 360) / 30);
  };

  // Emphasis: many bindus read strong, 0–1 read weak; SAV highs/lows likewise.
  const bavClass = (b: number) => (b >= 5 ? "font-semibold" : b <= 1 ? "text-faint" : "");
  const savClass = (s: number) =>
    s >= 30 ? "font-semibold text-accent" : s <= 22 ? "text-faint" : "font-semibold";

  return (
    <div class="flex h-full w-full flex-col overflow-auto">
      <Show when={varga()}>
        {(v) => (
          <>
            <div class="mb-2 flex items-center gap-3">
              <select
                class={SELECT}
                onChange={(e) => p.onConfig({ ...p.config, varga: e.currentTarget.value })}
              >
                <For each={ctx.chart()!.vargas}>
                  {(vc) => (
                    <option value={vc.code} selected={vc.code === p.config.varga}>
                      {vc.code} · {vc.name}
                    </option>
                  )}
                </For>
              </select>
              <select class={SELECT} value={stage()} onChange={(e) => setStage(e.currentTarget.value as "raw" | "trikona" | "ekadhipatya" | "pinda")}>
                <option value="raw">Original BAV and SAV</option>
                <option value="trikona">Trikona reduction</option>
                <option value="ekadhipatya">Ekadhipatya reduction</option>
                <option value="pinda">Pindas</option>
              </select>
            </div>
            <Show when={stage() === "pinda"} fallback={
            <table class="w-full border-collapse text-center text-[0.74rem] tabular-nums">
              <thead>
                <tr class="[&>th]:px-1 [&>th]:py-1 [&>th]:font-semibold [&>th]:text-faint">
                  <th class="text-left">Body</th>
                  <For each={SIGNS}>{(s) => <th>{s}</th>}</For>
                </tr>
              </thead>
              <tbody>
                <For each={stage() === "raw" ? v().bav : stage() === "trikona" ? v().reductions.trikona : v().reductions.ekadhipatya}>
                  {(row, r) => (
                    <tr class="[&>td]:border-t [&>td]:border-line [&>td]:px-1 [&>td]:py-1 hover:bg-panel-2">
                      <td class="text-left font-semibold text-muted">{ROWS[r()]}</td>
                      <For each={row}>
                        {(b, s) => (
                          <td
                            class={bavClass(b)}
                            classList={{ "bg-accent-soft": s() === occupiedSign(r()) }}
                          >
                            {b}
                          </td>
                        )}
                      </For>
                    </tr>
                  )}
                </For>
                <Show when={stage() === "raw"}><tr class="[&>td]:border-t [&>td]:border-line-strong [&>td]:px-1 [&>td]:py-1">
                  <td class="text-left font-semibold">SAV</td>
                  <For each={v().sav}>{(s) => <td class={savClass(s)}>{s}</td>}</For>
                </tr></Show>
              </tbody>
            </table>
            }>
              <label class="mb-2 text-[0.72rem] text-muted">Rasi weight for Virgo: <select class={SELECT} value={pvr() ? "6" : "5"} onChange={(e) => setPvr(e.currentTarget.value === "6")}>
                <option value="5">5 (alternate)</option><option value="6">6 (PVR)</option>
              </select></label>
              <table class="w-full border-collapse text-center text-[0.74rem] tabular-nums">
                <thead><tr><th class="text-left">Body</th><th>Rasi pinda</th><th>Graha pinda</th><th>Shodhya pinda</th></tr></thead>
                <tbody><For each={ROWS.slice(0, 7)}>{(body, i) => <tr class="[&>td]:border-t [&>td]:border-line [&>td]:p-1">
                  <td class="text-left">{body}</td>
                  <td>{(pvr() ? v().reductions.rasiPindaPvr : v().reductions.rasiPinda)[i()]}</td>
                  <td>{v().reductions.grahaPinda[i()]}</td>
                  <td>{(pvr() ? v().reductions.sodhyaPindaPvr : v().reductions.sodhyaPinda)[i()]}</td>
                </tr>}</For></tbody>
              </table>
            </Show>
          </>
        )}
      </Show>
    </div>
  );
}
