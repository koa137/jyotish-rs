import { For, Show } from "solid-js";
import type { JSX } from "@solidjs/web";
import { TH_ROW } from "../lib/ui";
import { createFetched } from "../lib/fetched";
import { invoke } from "@tauri-apps/api/core";
import { useChart } from "../chart/ChartContext";

type DetailRow = {
  body: string;
  longitude: number;
  speed: number | null;
  retrograde: boolean;
  combust: boolean;
  warWins: boolean;
  warLoses: boolean;
  pushkaraDistance: number;
  inPushkaraBhaga: boolean;
  inPushkaramsa: boolean;
  mrityuDistance: number;
  inMrityuBhaga: boolean;
  drekkanaNature: string;
  baladi: string;
  tara: string;
};

const TH = "px-1.5 text-left font-semibold whitespace-nowrap";
const TD = "px-1.5 py-[0.15rem] whitespace-nowrap";

/** Per-body details as in JHora's key-info panels: motion, combustion and
 * planetary war, Pushkara bhaga/navamsa, Mrityu bhaga, drekkana nature,
 * Baladi avastha and tara from the Moon. */
export function DetailsCard(): JSX.Element {
  const ctx = useChart();
  const rows = createFetched(
    () => ctx.castBirth(),
    (birth) => invoke<DetailRow[]>("graha_details", { birth }).catch(() => null),
  );
  const flag = (on: boolean, label: string, cls: string) =>
    on ? (
      <span class={`rounded px-1 text-[0.68rem] font-semibold ${cls}`}>{label}</span>
    ) : (
      <span class="text-faint">—</span>
    );
  return (
    <div class="h-full overflow-auto text-[0.76rem]">
      <Show when={rows()} fallback={<p class="text-faint">{rows.loading ? "Computing…" : "Unavailable."}</p>}>
        {(r) => (
          <table class="w-full tabular-nums">
            <thead>
              <tr class={`${TH_ROW} [&>th]:py-1.5`}>
                <th class={`${TH} sticky left-0 bg-panel`}>Body</th>
                <th class={TH} title="Degrees per day">
                  Speed
                </th>
                <th class={TH} title="Combust (JHora: Mars–Saturn within 6° of the Sun)">
                  Comb.
                </th>
                <th class={TH} title="Planetary war: within 1° of another graha — the one ahead wins">
                  War
                </th>
                <th class={TH} title="Distance from the Pushkara bhaga's centre; ● when within it">
                  Pushkara
                </th>
                <th class={TH} title="In a Pushkara navamsa">
                  P.amsa
                </th>
                <th class={TH} title="Distance from the Mrityu bhaga's centre; ● when within it">
                  Mrityu
                </th>
                <th class={TH}>Baladi</th>
                <th class={TH} title="Tara of its nakshatra from the Moon's">
                  Tara
                </th>
                <th class={TH}>Drekkana</th>
              </tr>
            </thead>
            <tbody>
              <For each={r()}>
                {(d) => (
                  <tr class="border-t border-line/50 text-fg">
                    <td class={`${TD} sticky left-0 bg-panel font-semibold`}>
                      {d.body}
                      {d.retrograde && d.body !== "Rahu" && d.body !== "Ketu" ? (
                        <span class="ml-1 text-[0.65rem] text-muted">R</span>
                      ) : null}
                    </td>
                    <td class={`${TD} text-muted`}>{d.speed === null ? "" : d.speed.toFixed(3)}</td>
                    <td class={TD}>{flag(d.combust, "C", "bg-error/15 text-error")}</td>
                    <td class={TD}>
                      {d.warWins || d.warLoses ? (
                        <span class="text-[0.7rem]">
                          {[d.warWins && "wins", d.warLoses && "loses"].filter(Boolean).join(" / ")}
                        </span>
                      ) : (
                        <span class="text-faint">—</span>
                      )}
                    </td>
                    <td class={[TD, { "font-semibold text-accent": d.inPushkaraBhaga }]}>
                      {d.pushkaraDistance.toFixed(2)}°{d.inPushkaraBhaga ? " ●" : ""}
                    </td>
                    <td class={TD}>{flag(d.inPushkaramsa, "yes", "bg-accent-soft text-accent")}</td>
                    <td class={[TD, { "font-semibold text-error": d.inMrityuBhaga }]}>
                      {d.mrityuDistance.toFixed(2)}°{d.inMrityuBhaga ? " ●" : ""}
                    </td>
                    <td class={`${TD} text-muted`}>{d.baladi}</td>
                    <td class={`${TD} text-muted`}>{d.tara}</td>
                    <td class={`${TD} text-muted`}>{d.drekkanaNature || "—"}</td>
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
