import { Show, type JSX } from "solid-js";
import { useChart } from "../chart/ChartContext";

const pad = (n: number) => String(n).padStart(2, "0");

/** The birth card: a summary of the cast birth moment (date, time, timezone,
 * coordinates) plus an "Edit" trigger, and the sidereal ayanamsa/ephemeris
 * line. Takes no per-card settings.
 *
 * Note: unlike App's old `birthSummary()`, this can't show the chart's name
 * or searched place string (e.g. "New Delhi, Delhi, India") — `ChartCtx`
 * only exposes the cast `BirthPayload` (numeric date/time/coordinates), not
 * those entry-form-only strings. The summary below is derived entirely from
 * `castBirth()` instead. */
export function BirthCard(p: { config: Record<string, never> }): JSX.Element {
  void p;
  const ctx = useChart();

  const summary = () => {
    const b = ctx.castBirth();
    if (!b) return "";
    const date = `${b.year}-${pad(b.month)}-${pad(b.day)}`;
    const time = `${pad(b.hour)}:${pad(b.minute)}:${pad(b.second)}`;
    const lat = `${Math.abs(b.latitude).toFixed(4)}°${b.latitude < 0 ? "S" : "N"}`;
    const lon = `${Math.abs(b.longitude).toFixed(4)}°${b.longitude < 0 ? "W" : "E"}`;
    return `${date} ${time} · ${b.timezone} · ${lat}, ${lon}`;
  };

  return (
    <Show when={ctx.chart()}>
      {(c) => (
        <div class="flex h-full w-full flex-col">
          <button
            class="group -mx-2 -mt-[0.35rem] mb-[0.9rem] flex w-full items-center justify-between gap-3 rounded-md border border-line px-2 py-[0.4rem] text-left text-[0.86rem] text-muted hover:border-accent hover:bg-panel-2 hover:text-fg"
            onClick={() => ctx.editBirth()}
            title="Edit birth data"
          >
            <span class="truncate">{summary()}</span>
            <span class="shrink-0 text-[0.72rem] font-semibold text-accent">✎ Edit</span>
          </button>
          <p class="text-[0.76rem] text-faint tabular-nums">
            Sidereal · {c().ayanamsaName} {c().ayanamsa.toFixed(4)}° · {c().ephemeris}
          </p>
        </div>
      )}
    </Show>
  );
}
