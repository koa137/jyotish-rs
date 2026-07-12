import { For, Show, type JSX } from "solid-js";
import { SELECT } from "../lib/ui";
import { useChart } from "../chart/ChartContext";
import type { Dignity } from "../lib/types";

/** Aspecting grahas (rows) and the graha columns, in engine order. */
const PLANETS = ["Su", "Mo", "Ma", "Me", "Ju", "Ve", "Sa", "Ra", "Ke"];
const HOUSES = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12"];

/** Colour class for a dignity state, sharing the friendship palette. */
const DIGNITY_CLASS: Record<string, string> = {
  exalted: "text-emerald-500 font-bold",
  moolatrikona: "text-sky-500 font-bold",
  own: "text-sky-500",
  best_friend: "text-emerald-500 font-bold italic",
  friend: "text-emerald-500",
  neutral: "",
  enemy: "text-rose-500",
  worst_enemy: "text-rose-500 font-bold italic",
  debilitated: "text-rose-500 font-bold",
};
/** A superscript glyph for the special states (colour carries the friend/enemy grades). */
const DIGNITY_GLYPH: Record<string, string> = {
  exalted: "↑",
  debilitated: "↓",
  moolatrikona: "△",
  own: "⌂",
};

/** A planet abbreviation coloured/annotated by its dignity in this varga. */
function PlanetLabel(p: { code: string; dignity?: Dignity }): JSX.Element {
  const state = () => p.dignity?.state ?? "neutral";
  return (
    <span class={DIGNITY_CLASS[state()] ?? ""}>
      {p.code}
      <Show when={DIGNITY_GLYPH[state()]}>
        <sup class="ml-0.5 text-[0.7em]">{DIGNITY_GLYPH[state()]}</sup>
      </Show>
      <Show when={p.dignity?.combust}>
        <sup class="ml-0.5 text-[0.7em] text-amber-500">⊙</sup>
      </Show>
    </span>
  );
}

/** The aspects card's persisted state: the chosen divisional chart (varga). */
export type AspectsCardConfig = {
  varga: string;
};

/** The graha drishti (aspect-strength) table: each aspecting graha's strength
 * (%) on every graha and house, for the chosen divisional chart. */
export function AspectsCard(p: {
  config: AspectsCardConfig;
  onConfig: (c: AspectsCardConfig) => void;
}): JSX.Element {
  const ctx = useChart();
  const cols = [...PLANETS, ...HOUSES];

  return (
    <div class="flex h-full w-full flex-col overflow-auto">
      <Show when={ctx.chart() && ctx.vargaByCode(ctx.chart()!, p.config.varga)}>
        {(v) => (
          <>
            <div class="mb-2 flex items-center gap-3">
              <select
                class={SELECT}
                onChange={(e) => p.onConfig({ ...p.config, varga: e.currentTarget.value })}
              >
                <For each={ctx.chart()?.vargas ?? []}>
                  {(o) => (
                    <option value={o.code} selected={o.code === p.config.varga}>
                      {o.code} · {o.name}
                    </option>
                  )}
                </For>
              </select>
              <span class="text-[0.66rem] text-faint">rows aspect columns · aspect strength %</span>
            </div>
            <table class="border-collapse text-[0.72rem] tabular-nums">
              <thead>
                <tr class="[&>th]:px-1.5 [&>th]:py-1 [&>th]:font-semibold [&>th]:text-faint">
                  <th class="sticky left-0 z-10 bg-panel [will-change:transform]" />
                  <For each={cols}>
                    {(c, i) => (
                      <th
                        class="text-center"
                        classList={{ "border-l border-line-strong": i() === 9 }}
                      >
                        <Show when={i() < 9} fallback={c}>
                          <PlanetLabel code={c} dignity={v().dignities?.[i()]} />
                        </Show>
                      </th>
                    )}
                  </For>
                </tr>
              </thead>
              <tbody>
                <For each={v().aspects ?? []}>
                  {(row, ri) => (
                    <tr class="[&>td]:px-1.5 [&>td]:py-0.5 [&>td]:border-t [&>td]:border-line hover:bg-panel-2">
                      <td class="sticky left-0 z-10 bg-panel font-semibold text-muted [will-change:transform]">
                        <PlanetLabel code={PLANETS[ri()]} dignity={v().dignities?.[ri()]} />
                      </td>
                      <For each={row}>
                        {(val, ci) => {
                          // Diagonal = a planet on itself: nothing to show.
                          const blank = () => ci() === ri() && ci() < 9;
                          // Friendship of the aspecting graha to this cell's
                          // target (planet, or the lord of the house column).
                          const rel = () => v().aspectRel?.[ri()]?.[ci()] ?? 2;
                          const colored = () => val !== 0 && !blank();
                          return (
                            <td
                              class="text-center"
                              classList={{
                                "border-l border-line-strong": ci() === 9,
                                "text-faint": val === 0 && !blank(),
                                "text-sky-500": colored() && rel() === 5,
                                "text-emerald-500": colored() && (rel() === 3 || rel() === 4),
                                "text-rose-500": colored() && (rel() === 0 || rel() === 1),
                                "font-bold italic": colored() && (rel() === 0 || rel() === 4),
                              }}
                            >
                              {blank() ? "" : val}
                            </td>
                          );
                        }}
                      </For>
                    </tr>
                  )}
                </For>
              </tbody>
            </table>
            <div class="mt-2 flex flex-wrap gap-x-3 gap-y-1 text-[0.6rem] text-faint">
              <span class="text-sky-500">■ own</span>
              <span class="font-bold italic text-emerald-500">■ best friend</span>
              <span class="text-emerald-500">■ friend</span>
              <span>■ neutral</span>
              <span class="text-rose-500">■ enemy</span>
              <span class="font-bold italic text-rose-500">■ worst enemy</span>
            </div>
            <div class="mt-1 flex flex-wrap gap-x-3 gap-y-1 text-[0.6rem] text-faint">
              <span>dignity: ↑ exalted</span>
              <span>↓ debilitated</span>
              <span>△ moolatrikona</span>
              <span>⌂ own</span>
              <span class="text-amber-500">⊙ combust</span>
            </div>
          </>
        )}
      </Show>
    </div>
  );
}
