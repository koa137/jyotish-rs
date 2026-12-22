import { For, Show } from "solid-js";
import type { JSX } from "@solidjs/web";
import { useChart } from "../chart/ChartContext";
import { formatOffset } from "../lib/rectify";

const STEPS = [300, 60, 10, 1];
const stepLabel = (s: number) => (s >= 60 ? `${s / 60}m` : `${s}s`);
const NUDGE =
  "rounded-md px-2 py-1 text-[0.78rem] font-semibold tabular-nums text-muted hover:bg-panel-2 hover:text-fg";

/** Birth-time rectification: nudge the cast time by seconds/minutes and watch
 * every card (and the Tithi Pravesha tab) re-cast. The offset is held apart
 * from the birth data until Apply writes it in. The shared offset lives in
 * the chart context; the `[ ]` / `{ }` keys are bound app-wide. */
export function RectifyCard(): JSX.Element {
  const ctx = useChart();
  return (
    <Show when={ctx.rectify} fallback={<p class="text-[0.8rem] text-faint">Unavailable here.</p>}>
      {(r) => {
        const nudge = (s: number) => r().setOffset(r().offset() + s);
        return (
          <div class="flex h-full flex-col justify-center gap-2">
            <div class="flex flex-wrap items-center justify-center gap-0.5">
              <For each={STEPS}>
                {(s) => (
                  <button class={NUDGE} title={`Earlier by ${stepLabel(s)}`} onClick={() => nudge(-s)}>
                    −{stepLabel(s)}
                  </button>
                )}
              </For>
              <div class="mx-1.5 flex min-w-[10.5rem] flex-col items-center leading-tight">
                <span class="text-[0.88rem] font-semibold tabular-nums text-fg">{r().castMoment()}</span>
                <span
                  class={[
                    "text-[0.7rem] font-semibold tabular-nums",
                    { "text-accent": r().offset() !== 0, "text-faint": r().offset() === 0 },
                  ]}
                >
                  {formatOffset(r().offset())}
                </span>
              </div>
              <For each={[...STEPS].reverse()}>
                {(s) => (
                  <button class={NUDGE} title={`Later by ${stepLabel(s)}`} onClick={() => nudge(s)}>
                    +{stepLabel(s)}
                  </button>
                )}
              </For>
            </div>
            <div class="flex flex-wrap items-center justify-center gap-x-3 gap-y-1">
              <span class="text-[0.7rem] text-faint">[ ] ±1s · {"{ }"} ±1m</span>
              <button
                class={`${NUDGE} disabled:opacity-40`}
                disabled={r().offset() === 0}
                title="Back to the recorded birth time"
                onClick={() => r().setOffset(0)}
              >
                ↺ Reset
              </button>
              <button
                class="rounded-md bg-accent px-2.5 py-1 text-[0.78rem] font-semibold text-on-accent disabled:opacity-40"
                disabled={r().offset() === 0}
                title="Write this time into the birth data (save the chart to keep it)"
                onClick={() => r().apply()}
              >
                Apply
              </button>
            </div>
          </div>
        );
      }}
    </Show>
  );
}
