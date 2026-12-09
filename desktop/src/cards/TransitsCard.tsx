import { For, Show, createSignal } from "solid-js";
import { latestOnly } from "../lib/latest";
import type { JSX } from "@solidjs/web";
import { invoke } from "@tauri-apps/api/core";
import { INPUT, TH_ROW } from "../lib/ui";
import { useChart } from "../chart/ChartContext";
import type { City } from "../lib/types";

const ORDINAL = ["1st", "2nd", "3rd", "4th", "5th", "6th", "7th", "8th", "9th", "10th", "11th", "12th"];
const fmtDeg = (d: number) => `${Math.floor(d)}°${String(Math.floor((d % 1) * 60)).padStart(2, "0")}'`;

/** The Transit table: the editor for the shared gochara state (place, date,
 * time) plus the per-graha table — house from the natal Moon and lagna, the
 * favorable/vedha verdict, and ashtakavarga support. The Transit chart card
 * renders the same shared state as a wheel. */
export function TransitsCard(): JSX.Element {
  const ctx = useChart();
  const t = ctx.transit;
  const [suggestions, setSuggestions] = createSignal<City[]>([]);

  let searchTimer: ReturnType<typeof setTimeout> | undefined;
  // Only the newest search's results show (a slow earlier one could otherwise
  // land last, or reappear after the field was cleared).
  const search = latestOnly();
  const onPlaceInput = (v: string) => {
    t.setPlace(v);
    clearTimeout(searchTimer);
    if (v.trim().length < 2) {
      search.cancel();
      return setSuggestions([]);
    }
    searchTimer = setTimeout(async () => {
      const isLatest = search();
      const found = await invoke<City[]>("search_cities", { query: v, limit: 8 }).catch(() => []);
      if (isLatest()) setSuggestions(found);
    }, 180);
  };
  const selectCity = (c: City) => {
    t.setPlace(c.label);
    t.setLocation(c.latitude, c.longitude, c.timezone);
    setSuggestions([]);
  };

  return (
    <div class="flex h-full w-full flex-col overflow-auto">
      <div class="relative mb-2">
        <input
          class={`${INPUT} w-full`}
          type="text"
          autocomplete="off"
          autocorrect="off"
          autocapitalize="off"
          spellcheck="false"
          value={t.place()}
          placeholder="Transit location (city)"
          onInput={(e) => onPlaceInput(e.currentTarget.value)}
        />
        <Show when={suggestions().length}>
          <div class="absolute z-10 mt-1 max-h-48 w-full overflow-auto rounded-md border border-line-strong bg-panel shadow-[var(--shadow)]">
            <For each={suggestions()}>
              {(c) => (
                <button
                  class="flex w-full items-center justify-between gap-2 px-2.5 py-1.5 text-left text-[0.78rem] hover:bg-panel-2"
                  onClick={() => selectCity(c)}
                >
                  <span class="truncate">{c.label}</span>
                  <span class="whitespace-nowrap text-[0.68rem] text-faint">{c.timezone}</span>
                </button>
              )}
            </For>
          </div>
        </Show>
      </div>
      <div class="mb-2 flex flex-wrap items-center gap-2">
        <input
          class={`${INPUT} w-[9rem]`}
          type="date"
          value={t.date()}
          onInput={(e) => t.setDate(e.currentTarget.value)}
        />
        <input
          class={`${INPUT} w-[6rem]`}
          type="time"
          value={t.time()}
          onInput={(e) => t.setTime(e.currentTarget.value)}
        />
        <button
          class="rounded-md border border-line px-2 py-1 text-[0.78rem] text-fg hover:border-accent hover:text-accent"
          onClick={t.now}
        >
          Now
        </button>
        <Show when={t.data()}>
          {(d) => (
            <span class="text-[0.66rem] text-faint">
              Transit Asc {d().transitLagnaRashi} {fmtDeg(d().transitLagnaDegree)} · from natal Moon in{" "}
              {d().natalMoonRashi}
            </span>
          )}
        </Show>
      </div>
      <Show when={t.data()} fallback={<p class="p-2 text-[0.78rem] text-faint">Cast a chart to see transits.</p>}>
        {(d) => (
          <table class="w-full border-collapse text-[0.74rem]">
            <thead>
              <tr class={`${TH_ROW} [&>th]:px-1.5 [&>th]:py-1.5 [&>th]:text-left`}>
                <th>Graha</th>
                <th>Sign</th>
                <th title="House from the natal Moon">Moon</th>
                <th title="House from the natal lagna">Asc</th>
                <th>Gochara</th>
                <th title="Sarvashtakavarga bindus of the transited sign">SAV</th>
                <th title="This graha's own bindus in the transited sign">BAV</th>
              </tr>
            </thead>
            <tbody>
              <For each={d().rows}>
                {(r) => (
                  <tr class="[&>td]:border-t [&>td]:border-line [&>td]:px-1.5 [&>td]:py-1 hover:bg-panel-2">
                    <td class="font-semibold text-muted">
                      {r.graha}
                      <Show when={r.retrograde}>
                        <span class="text-accent"> ℞</span>
                      </Show>
                    </td>
                    <td class="whitespace-nowrap tabular-nums">
                      {r.rashi} {fmtDeg(r.degreeInSign)}
                    </td>
                    <td class="tabular-nums text-muted">{ORDINAL[r.houseFromMoon - 1]}</td>
                    <td class="tabular-nums text-muted">{ORDINAL[r.houseFromLagna - 1]}</td>
                    <td>
                      <span
                        class={{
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
                    <td
                      class={["tabular-nums", { "font-semibold text-accent": r.sav >= 30, "text-faint": r.sav <= 22 }]}
                    >
                      {r.sav}
                    </td>
                    <td
                      class={[
                        "tabular-nums",
                        { "font-semibold": (r.bav ?? 0) >= 5, "text-faint": r.bav != null && r.bav <= 1 },
                      ]}
                    >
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
