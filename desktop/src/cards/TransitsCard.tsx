import { For, Show, createResource, createSignal, type JSX } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import { INPUT } from "../lib/ui";
import { useChart } from "../chart/ChartContext";
import type { TransitResponse } from "../lib/types";

/** Local civil "now" as `{ date, time, offset }`, the offset as a fixed
 * ±HH:MM string the backend's `parse_zone` accepts — so the transit moment is
 * an unambiguous universal instant regardless of the natal chart's zone. */
function localNow(): { date: string; time: string; offset: string } {
  const d = new Date();
  const p = (n: number) => String(n).padStart(2, "0");
  const mins = -d.getTimezoneOffset(); // minutes east of UTC
  const sign = mins < 0 ? "-" : "+";
  const a = Math.abs(mins);
  return {
    date: `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`,
    time: `${p(d.getHours())}:${p(d.getMinutes())}`,
    offset: `${sign}${p(Math.floor(a / 60))}:${p(a % 60)}`,
  };
}

const ORDINAL = ["1st", "2nd", "3rd", "4th", "5th", "6th", "7th", "8th", "9th", "10th", "11th", "12th"];
const fmtDeg = (d: number) => `${Math.floor(d)}°${String(Math.floor((d % 1) * 60)).padStart(2, "0")}'`;

/** Gochara (transits) at a chosen moment: each graha's transit sign, its house
 * from the natal Moon (classical reference) and lagna, the favorable/vedha
 * verdict, and the natal ashtakavarga support of the transited sign. */
export function TransitsCard(): JSX.Element {
  const ctx = useChart();
  const init = localNow();
  const [date, setDate] = createSignal(init.date);
  const [time, setTime] = createSignal(init.time);
  const [offset, setOffset] = createSignal(init.offset);

  const now = () => {
    const n = localNow();
    setDate(n.date);
    setTime(n.time);
    setOffset(n.offset);
  };

  const [data] = createResource(
    () => {
      const b = ctx.castBirth();
      return b ? { b, date: date(), time: time(), offset: offset() } : null;
    },
    async ({ b, date, time, offset }) => {
      const [year, month, day] = date.split("-").map(Number);
      const [hour, minute] = time.split(":").map(Number);
      if (![year, month, day, hour, minute].every(Number.isFinite)) return null;
      return await invoke<TransitResponse>("transit_chart", {
        natal: b,
        at: { year, month, day, hour, minute, second: 0, timezone: offset },
      });
    },
  );

  return (
    <div class="flex h-full w-full flex-col overflow-auto">
      <div class="mb-2 flex flex-wrap items-center gap-2">
        <input class={`${INPUT} w-[9rem]`} type="date" value={date()} onInput={(e) => setDate(e.currentTarget.value)} />
        <input class={`${INPUT} w-[6rem]`} type="time" value={time()} onInput={(e) => setTime(e.currentTarget.value)} />
        <button
          class="rounded-md border border-line px-2 py-1 text-[0.78rem] text-fg hover:border-accent hover:text-accent"
          onClick={now}
        >
          Now
        </button>
        <Show when={data()}>
          {(d) => (
            <span class="text-[0.66rem] text-faint">
              from natal Moon in {d().natalMoonRashi} · Asc {d().natalLagnaRashi}
            </span>
          )}
        </Show>
      </div>
      <Show when={data()} fallback={<p class="p-2 text-[0.78rem] text-faint">Cast a chart to see transits.</p>}>
        {(d) => (
          <table class="w-full border-collapse text-[0.74rem]">
            <thead>
              <tr class="[&>th]:px-1.5 [&>th]:py-1 [&>th]:text-left [&>th]:font-semibold [&>th]:text-faint">
                <th>Graha</th>
                <th>Sign</th>
                <th class="text-right" title="House from the natal Moon">Moon</th>
                <th class="text-right" title="House from the natal lagna">Asc</th>
                <th>Gochara</th>
                <th class="text-right" title="Sarvashtakavarga bindus of the transited sign">SAV</th>
                <th class="text-right" title="This graha's own bindus in the transited sign">BAV</th>
              </tr>
            </thead>
            <tbody>
              <For each={d().rows}>
                {(r) => (
                  <tr class="[&>td]:border-t [&>td]:border-line [&>td]:px-1.5 [&>td]:py-1 hover:bg-panel-2">
                    <td class="font-semibold text-muted">
                      {r.graha}
                      <Show when={r.retrograde}><span class="text-accent"> ℞</span></Show>
                    </td>
                    <td class="whitespace-nowrap tabular-nums">{r.rashi} {fmtDeg(r.degreeInSign)}</td>
                    <td class="text-right tabular-nums text-muted">{ORDINAL[r.houseFromMoon - 1]}</td>
                    <td class="text-right tabular-nums text-muted">{ORDINAL[r.houseFromLagna - 1]}</td>
                    <td>
                      <span
                        classList={{
                          "text-emerald-500": r.favorable && !r.obstructed,
                          "text-faint": !r.favorable,
                          "line-through": r.obstructed,
                        }}
                      >
                        {r.favorable ? "favorable" : "unfavorable"}
                      </span>
                      <Show when={r.obstructed}>
                        <span class="text-faint"> vedha</span>
                      </Show>
                    </td>
                    <td class="text-right tabular-nums" classList={{ "font-semibold text-accent": r.sav >= 30, "text-faint": r.sav <= 22 }}>
                      {r.sav}
                    </td>
                    <td class="text-right tabular-nums" classList={{ "font-semibold": (r.bav ?? 0) >= 5, "text-faint": r.bav != null && r.bav <= 1 }}>
                      {r.bav ?? "—"}
                    </td>
                  </tr>
                )}
              </For>
            </tbody>
          </table>
        )}
      </Show>
    </div>
  );
}
