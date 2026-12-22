import { For, Show } from "solid-js";
import type { JSX } from "@solidjs/web";
import { TH_ROW } from "../lib/ui";
import { createFetched } from "../lib/fetched";
import { invoke } from "@tauri-apps/api/core";
import { useChart } from "../chart/ChartContext";
import { BalaChart } from "../components/BalaChart";
import { balaChartData, type BalaData, type BalaRow, type BalaView } from "../lib/shadbalaChart";

type Row = BalaRow;
type ShadbalaData = BalaData;
type View = BalaView;
type Display = "table" | "chart";
type Config = { view?: View; display?: Display };

/** Rows of the planet table: [field, label, bold?]. Sub-components are
 * indented under their group total, as in JHora's Shadbala view. */
const PLANET_ROWS: [string, string, boolean?][] = [
  ["uchcha", "Uchcha"],
  ["saptavargaja", "Saptavargaja"],
  ["ojayugma", "Ojayugma"],
  ["kendradi", "Kendradi"],
  ["drekkana", "Drekkana"],
  ["sthana", "Sthana bala", true],
  ["dig", "Dig bala", true],
  ["nathonnatha", "Nathonnatha"],
  ["paksha", "Paksha"],
  ["tribhaga", "Tribhaga"],
  ["abda", "Abda"],
  ["masa", "Masa"],
  ["vara", "Vara"],
  ["hora", "Hora"],
  ["ayana", "Ayana"],
  ["yuddha", "Yuddha"],
  ["kala", "Kala bala", true],
  ["cheshta", "Cheshta bala", true],
  ["naisargika", "Naisargika bala", true],
  ["drik", "Drik bala", true],
  ["total", "Total (virupas)", true],
  ["rupas", "Rupas", true],
  ["required", "Required rupas"],
  ["ratio", "Strength ratio %", true],
  ["ishta", "Ishta phala"],
  ["kashta", "Kashta phala"],
  ["uchchaRashmi", "Uchcha rashmi"],
  ["cheshtaRashmi", "Cheshta rashmi"],
  ["subhaRashmi", "Subha rashmi"],
  ["asubhaRashmi", "Asubha rashmi"],
  ["ishtaParasara", "Ishta (Parasara)"],
  ["kashtaParasara", "Kashta (Parasara)"],
];
const HOUSE_ROWS: [string, string, boolean?][] = [
  ["adhipati", "Bhavadhipati"],
  ["dig", "Bhava dig"],
  ["drishti", "Bhava drishti"],
  ["total", "Total (virupas)", true],
  ["rupas", "Rupas", true],
];
const VIMSOPAKA_ROWS: [string, string, boolean?][] = [
  ["shadvarga", "Shadvarga (6)"],
  ["saptavarga", "Saptavarga (7)"],
  ["dasavarga", "Dasavarga (10)"],
  ["shodasavarga", "Shodasavarga (16)", true],
];
const VAISESHIKAMSA_ROWS: [string, string, boolean?][] = [
  ["shadvarga", "Shadvarga (6)"],
  ["saptavarga", "Saptavarga (7)"],
  ["dasavarga", "Dasavarga (10)"],
  ["shodasavarga", "Shodasavarga (16)", true],
];
const ABBR: Record<string, string> = {
  Sun: "Su",
  Moon: "Mo",
  Mars: "Ma",
  Mercury: "Me",
  Jupiter: "Ju",
  Venus: "Ve",
  Saturn: "Sa",
  Rahu: "Ra",
  Ketu: "Ke",
};

/** Shadbala (and Bhava bala) of the shared chart, computed as JHora does. */
export function ShadbalaCard(p: { config: Config; onConfig: (c: Config) => void }): JSX.Element {
  const ctx = useChart();
  const data = createFetched(
    () => ctx.castBirth(),
    (birth) => invoke<ShadbalaData>("get_shadbala", { birth }).catch(() => null),
  );
  const view = () => p.config.view ?? "planets";
  // The chart unless this card was switched to the table.
  const display = (): Display => (p.config.display === "table" ? "table" : "chart");
  const fmt = (v: number | string | boolean) => (typeof v === "number" ? v.toFixed(2) : String(v));
  const strongest = () => {
    const ps = data()?.planets ?? [];
    return ps.reduce<Row | null>((b, r) => (!b || (r.ratio as number) > (b.ratio as number) ? r : b), null)?.graha;
  };

  return (
    <div class="flex h-full flex-col gap-2 overflow-auto text-[0.78rem]">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <div class="inline-flex self-start rounded-lg border border-line bg-panel-2 p-[2px]">
          <For
            each={
              [
                ["planets", "Shadbala"],
                ["houses", "Bhava bala"],
                ["vimsopaka", "Vimsopaka"],
                ["vaiseshikamsa", "Vaiseshikamsa"],
              ] as const
            }
          >
            {([id, label]) => (
              <button
                class={[
                  "rounded-md px-3 py-0.5 text-[0.76rem] font-semibold",
                  { "bg-accent text-on-accent": view() === id, "text-muted hover:text-fg": view() !== id },
                ]}
                onClick={() => p.onConfig({ ...p.config, view: id })}
              >
                {label}
              </button>
            )}
          </For>
        </div>
        <div class="inline-flex rounded-lg border border-line bg-panel-2 p-[2px]">
          <For
            each={
              [
                ["table", "Table"],
                ["chart", "Chart"],
              ] as const
            }
          >
            {([id, label]) => (
              <button
                class={[
                  "rounded-md px-2.5 py-0.5 text-[0.76rem] font-semibold",
                  { "bg-panel text-fg shadow-sm": display() === id, "text-muted hover:text-fg": display() !== id },
                ]}
                onClick={() => p.onConfig({ ...p.config, display: id })}
              >
                {label}
              </button>
            )}
          </For>
        </div>
      </div>
      <Show
        when={data()}
        fallback={<p class="text-faint">{data.loading ? "Computing…" : "Unavailable for this chart."}</p>}
      >
        {(d) => (
          <Show when={display() === "table"} fallback={<BalaChart data={balaChartData(view(), d())} />}>
            {(() => {
              const cols = () =>
                ({
                  planets: d().planets,
                  houses: d().houses,
                  vimsopaka: d().vimsopaka,
                  vaiseshikamsa: d().vaiseshikamsa,
                })[view()];
              const rows = () =>
                ({
                  planets: PLANET_ROWS,
                  houses: HOUSE_ROWS,
                  vimsopaka: VIMSOPAKA_ROWS,
                  vaiseshikamsa: VAISESHIKAMSA_ROWS,
                })[view()];
              return (
                <table class="w-full tabular-nums">
                  <thead>
                    <tr class={`${TH_ROW} [&>th]:py-1.5`}>
                      <th class="sticky left-0 bg-panel pr-2 text-left font-semibold" />
                      <For each={cols()}>
                        {(c) => (
                          <th
                            class={[
                              "px-1 text-right font-semibold",
                              { "!text-accent": view() === "planets" && c.graha === strongest() },
                            ]}
                            title={
                              view() === "planets"
                                ? `${c.graha}${c.benefic ? " (benefic)" : " (malefic)"}`
                                : view() === "houses"
                                  ? `House ${c.house}`
                                  : String(c.graha)
                            }
                          >
                            {view() === "houses" ? String(c.house) : ABBR[c.graha as string]}
                          </th>
                        )}
                      </For>
                    </tr>
                  </thead>
                  <tbody>
                    <For each={rows()}>
                      {([key, label, bold]) => (
                        <tr
                          class={["border-t border-line/50", { "font-semibold text-fg": !!bold, "text-muted": !bold }]}
                        >
                          <td class={["sticky left-0 whitespace-nowrap bg-panel py-[0.15rem] pr-2", { "pl-3": !bold }]}>
                            {label}
                          </td>
                          <For each={cols()}>{(c) => <td class="px-1 text-right">{fmt(c[key])}</td>}</For>
                        </tr>
                      )}
                    </For>
                  </tbody>
                </table>
              );
            })()}
          </Show>
        )}
      </Show>
    </div>
  );
}
