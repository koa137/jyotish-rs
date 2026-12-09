import { Show } from "solid-js";
import type { JSX } from "@solidjs/web";
import { invoke } from "@tauri-apps/api/core";
import { useChart } from "../chart/ChartContext";
import { createFetched } from "../lib/fetched";
import { fmtLongitude } from "../lib/node";
import { fmtSignDegree } from "../lib/chartLabels";

type NodeSpan = { mean: number; trueNode: number };

/** Rectify Rahu/Ketu between the mean node and the true node: the slider
 * switches the node to Custom and every chart re-casts as it moves. */
export function NodeCard(): JSX.Element {
  const ctx = useChart();
  const span = createFetched(
    () => ctx.castBirth(),
    (birth) => invoke<NodeSpan>("node_span", { birth }),
  );
  // Where the current cast put a node, as the D1 shows it.
  const at = (graha: string) => {
    const c = ctx.chart();
    const g = c && ctx.vargaByCode(c, "D1")?.grahas.find((r) => r.graha === graha);
    return g ? `${g.rashi} ${fmtSignDegree(g.degreeInSign)}` : "—";
  };

  return (
    <Show when={ctx.nodeCtl && ctx.chart()} fallback={<p class="text-[0.8rem] text-faint">Unavailable here.</p>}>
      {(() => {
        const n = ctx.nodeCtl!;
        const custom = () => n.node() === "Custom";
        return (
          <div class="flex h-full flex-col justify-center gap-1.5 px-1">
            <div class="flex items-center gap-2 text-[0.75rem] font-semibold">
              <span class="text-muted">Mean</span>
              <input
                type="range"
                min="0"
                max="1000"
                step="1"
                class="flex-1 accent-[var(--color-accent)]"
                value={custom() ? n.blend() : n.node() === "True" ? 1000 : 0}
                onInput={(e) => n.setBlend(Number(e.currentTarget.value))}
              />
              <span class="text-muted">True</span>
              <span class={["w-12 text-right tabular-nums", { "text-accent": custom(), "text-faint": !custom() }]}>
                {custom() ? `${(n.blend() / 10).toFixed(1)}%` : n.node()}
              </span>
            </div>
            <p class="text-center text-[0.82rem] tabular-nums text-fg">
              Rahu <b>{at("Rahu")}</b> · Ketu <b>{at("Ketu")}</b>
            </p>
            <Show when={span()}>
              {(s) => (
                <p class="text-center text-[0.72rem] tabular-nums text-faint">
                  Mean {fmtLongitude(s().mean)} · True {fmtLongitude(s().trueNode)}
                </p>
              )}
            </Show>
          </div>
        );
      })()}
    </Show>
  );
}
