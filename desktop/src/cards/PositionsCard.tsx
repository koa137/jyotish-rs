import { Show, For } from "solid-js";
import type { JSX } from "@solidjs/web";
import { SELECT, TH_ROW } from "../lib/ui";
import { dms } from "../lib/format";
import { useChart } from "../chart/ChartContext";

/** Full names for the chara-karaka abbreviations, for the cell tooltip. */
const KARAKA_NAMES: Record<string, string> = {
  AK: "Atmakaraka",
  AmK: "Amatyakaraka",
  BK: "Bhratrikaraka",
  MK: "Matrikaraka",
  PiK: "Pitrikaraka",
  PK: "Putrakaraka",
  GK: "Gnatikaraka",
  DK: "Darakaraka",
};

/** A positions card's persisted state: the chosen divisional chart (varga). */
export type PositionsCardConfig = {
  varga: string;
};

/** The positions card: a varga picker plus a table of the Lagna and each
 * graha's rashi, degree, nakshatra, pada, and retrograde status — all
 * computed for the shared chart. Driven by a per-card `config` object
 * (persisted) and the shared `ChartContext`. */
export function PositionsCard(p: {
  config: PositionsCardConfig;
  onConfig: (c: PositionsCardConfig) => void;
}): JSX.Element {
  const ctx = useChart();

  return (
    <div class="flex h-full w-full flex-col overflow-auto">
      <Show when={ctx.chart() && ctx.vargaByCode(ctx.chart()!, p.config.varga)}>
        {(v) => (
          <>
            <div class="mb-[0.9rem] flex items-center gap-4">
              <select class={SELECT} onChange={(e) => p.onConfig({ ...p.config, varga: e.currentTarget.value })}>
                <For each={ctx.chart()?.vargas ?? []}>
                  {(o) => (
                    <option value={o.code} selected={o.code === p.config.varga}>
                      {o.code} · {o.name}
                    </option>
                  )}
                </For>
              </select>
            </div>
            <table class="w-full border-collapse text-[0.9rem]">
              <thead>
                <tr class={`${TH_ROW} [&>th]:px-[0.8rem] [&>th]:py-2 [&>th]:text-left`}>
                  <th>Graha</th>
                  <th>Rashi</th>
                  <th>Degree</th>
                  <th>Nakshatra</th>
                  <th>Pada</th>
                  <th></th>
                  <th>Karaka</th>
                </tr>
              </thead>
              <tbody>
                <tr class="hover:bg-panel-2 [&>td]:border-b [&>td]:border-line [&>td]:px-[0.8rem] [&>td]:py-2">
                  <td class="font-semibold text-accent">Lagna</td>
                  <td>{v().lagna.rashi}</td>
                  <td class="text-left tabular-nums">{dms(v().lagna.degreeInSign)}</td>
                  <td>{v().lagna.nakshatra}</td>
                  <td class="text-left tabular-nums">{v().lagna.pada}</td>
                  <td></td>
                  <td></td>
                </tr>
                <For each={v().grahas} keyed={(g) => g.graha}>
                  {(g) => (
                    <tr class="hover:bg-panel-2 [&>td]:border-b [&>td]:border-line [&>td]:px-[0.8rem] [&>td]:py-2">
                      <td class="font-semibold">{g().graha}</td>
                      <td>{g().rashi}</td>
                      <td class="text-left tabular-nums">{dms(g().degreeInSign)}</td>
                      <td>{g().nakshatra}</td>
                      <td class="text-left tabular-nums">{g().pada}</td>
                      <td class="text-center text-accent">{g().retrograde ? "℞" : ""}</td>
                      <td class="font-semibold text-accent" title={g().karaka ? KARAKA_NAMES[g().karaka!] : ""}>
                        {g().karaka ?? ""}
                      </td>
                    </tr>
                  )}
                </For>
                <Show when={ctx.outerPlanets()}>
                  <For each={v().outer} keyed={(o) => o.name}>
                    {(o) => (
                      <tr class="hover:bg-panel-2 [&>td]:border-b [&>td]:border-line [&>td]:px-[0.8rem] [&>td]:py-2">
                        <td class="font-semibold text-muted">{o().name}</td>
                        <td>{o().rashi}</td>
                        <td class="text-left tabular-nums">{dms(o().degreeInSign)}</td>
                        <td>{o().nakshatra}</td>
                        <td class="text-left tabular-nums">{o().pada}</td>
                        <td class="text-center text-accent">{o().isRetrograde ? "℞" : ""}</td>
                        <td></td>
                      </tr>
                    )}
                  </For>
                </Show>
                <Show when={v().badhaka}>
                  {(b) => (
                    <>
                      <tr>
                        <td
                          colspan="7"
                          class="border-b border-line px-[0.8rem] pt-4 pb-2 text-[0.7rem] font-semibold uppercase tracking-[0.04em] text-faint"
                        >
                          Badhaka
                        </td>
                      </tr>
                      <tr class="hover:bg-panel-2 [&>td]:border-b [&>td]:border-line [&>td]:px-[0.8rem] [&>td]:py-2">
                        <td class="font-semibold text-muted">Sthana</td>
                        <td>{b().rashi}</td>
                        <td class="text-left tabular-nums">{b().house}th house</td>
                        <td colspan="4">
                          Badhakesh: <span class="font-semibold text-accent">{b().badhakesh}</span>
                        </td>
                      </tr>
                    </>
                  )}
                </Show>
                <Show when={v().specialPoints?.length}>
                  <tr>
                    <td
                      colspan="7"
                      class="border-b border-line px-[0.8rem] pt-4 pb-2 text-[0.7rem] font-semibold uppercase tracking-[0.04em] text-faint"
                    >
                      Upagrahas, Special Lagnas & Sahamas
                    </td>
                  </tr>
                  <For each={v().specialPoints} keyed={(sp) => sp.name}>
                    {(sp) => (
                      <tr class="hover:bg-panel-2 [&>td]:border-b [&>td]:border-line [&>td]:px-[0.8rem] [&>td]:py-2">
                        <td class="font-semibold text-muted">{sp().name}</td>
                        <td>{sp().rashi}</td>
                        <td class="text-left tabular-nums">{dms(sp().degreeInSign)}</td>
                        <td>{sp().nakshatra}</td>
                        <td class="text-left tabular-nums">{sp().pada}</td>
                        <td></td>
                        <td></td>
                      </tr>
                    )}
                  </For>
                </Show>
                <Show when={v().arudhas?.length}>
                  <tr>
                    <td
                      colspan="7"
                      class="border-b border-line px-[0.8rem] pt-4 pb-2 text-[0.7rem] font-semibold uppercase tracking-[0.04em] text-faint"
                    >
                      Arudha Padas
                    </td>
                  </tr>
                  <For each={v().arudhas} keyed={(a) => a.name}>
                    {(a) => (
                      <tr class="hover:bg-panel-2 [&>td]:border-b [&>td]:border-line [&>td]:px-[0.8rem] [&>td]:py-2">
                        <td class="font-semibold text-muted">{a().name}</td>
                        <Show
                          when={ctx.arudhaMode() === "degree"}
                          fallback={
                            <>
                              <td>{ctx.arudhaMode() === "rao" ? a().raoRashi : a().signRashi}</td>
                              <td class="text-faint" colspan="4">
                                &mdash;
                              </td>
                            </>
                          }
                        >
                          <td>{a().rashi}</td>
                          <td class="text-left tabular-nums">{dms(a().degreeInSign)}</td>
                          <td>{a().nakshatra}</td>
                          <td class="text-left tabular-nums">{a().pada}</td>
                          <td></td>
                        </Show>
                        <td></td>
                      </tr>
                    )}
                  </For>
                </Show>
              </tbody>
            </table>
          </>
        )}
      </Show>
    </div>
  );
}
