import { For, Show } from "solid-js";
import type { JSX } from "@solidjs/web";
import { invoke } from "@tauri-apps/api/core";
import { SELECT, TH_ROW } from "../lib/ui";
import { createFetched } from "../lib/fetched";
import { useChart } from "../chart/ChartContext";
import {
  bodyAbbr,
  fmtArc,
  pushkaraSummary,
  type PushkaraKind,
  type PushkaraOccupant,
  type PushkaraSign,
} from "../lib/pushkara";

const TH = "px-1.5 py-1.5 text-left font-semibold whitespace-nowrap";
const TD = "px-1.5 py-[0.2rem] whitespace-nowrap align-top";

/** Each kind of Pushkara spot has its own look, the bhaga loudest: a solid
 * ◆ chip for the bhaga, an outlined ★ chip for a vargottama navamsa, and a
 * soft tint for any other Pushkara navamsa. */
const CHIP: Record<PushkaraKind, { cls: string; mark: string }> = {
  "Pushkara bhaga": {
    cls: "rounded-md bg-accent px-1.5 py-px text-[0.76rem] font-bold text-on-accent shadow",
    mark: "◆ ",
  },
  "Pushkara vargottama": {
    cls: "rounded-md border-2 border-accent px-1 text-[0.7rem] font-bold text-accent",
    mark: "★ ",
  },
  "Pushkara navamsa": { cls: "rounded bg-accent-soft px-1 text-[0.68rem] font-semibold text-accent", mark: "" },
};

/** The bodies in a spot, e.g. "◆ Ju 18°37′", styled by the spot's kind. */
function Occupants(p: { list: PushkaraOccupant[]; kind: PushkaraKind }): JSX.Element {
  return (
    <For each={p.list}>
      {(o) => (
        <span class={`ml-1.5 inline-block ${CHIP[p.kind].cls}`} title={`${o.body}: ${p.kind}`}>
          {CHIP[p.kind].mark}
          {bodyAbbr(o.body)} {fmtArc(o.degree)}
        </span>
      )}
    </For>
  );
}

/** A Pushkara card's persisted state: the divisional chart it reads. */
export type PushkaraCardConfig = { varga?: string };

/** Every sign's Pushkara bhaga and Pushkara navamsas. Spots no body occupies
 * are greyed out; occupied ones are highlighted with the bodies in them, and
 * navamsas that are also vargottama are tagged V. Bodies are placed by their
 * longitudes in the chosen divisional chart. */
export function PushkaraCard(p: {
  config: PushkaraCardConfig;
  onConfig: (c: PushkaraCardConfig) => void;
}): JSX.Element {
  const ctx = useChart();
  const varga = () => p.config.varga ?? "D1";
  const signs = createFetched(
    () => {
      const birth = ctx.castBirth();
      return birth ? { birth, varga: varga() } : null;
    },
    ({ birth, varga }) => invoke<PushkaraSign[]>("pushkara_table", { birth, varga }).catch(() => null),
  );
  const spot = (occupied: boolean) => (occupied ? "font-semibold text-fg" : "text-faint");
  return (
    <div class="h-full overflow-auto text-[0.76rem]">
      <select class={`${SELECT} mb-2`} onChange={(e) => p.onConfig({ ...p.config, varga: e.currentTarget.value })}>
        <For each={ctx.chart()?.vargas ?? [{ code: "D1", name: "Rasi" }]}>
          {(o) => (
            <option value={o.code} selected={o.code === varga()}>
              {o.code} · {o.name}
            </option>
          )}
        </For>
      </select>
      <Show when={signs()} fallback={<p class="text-faint">{signs.loading ? "Computing…" : "Unavailable."}</p>}>
        {(s) => (
          <>
            <p class="mb-1.5 text-muted">
              <Show
                when={pushkaraSummary(s()).length}
                fallback={<span class="text-faint">No body is in a Pushkara bhaga or navamsa.</span>}
              >
                <For each={pushkaraSummary(s())}>
                  {(b, i) => (
                    <>
                      {i() > 0 ? " · " : ""}
                      <span class="font-semibold text-fg">{b.body}</span>{" "}
                      <For each={b.kinds}>
                        {(k, j) => (
                          <>
                            {j() > 0 ? ", " : ""}
                            <span class={`inline-block ${CHIP[k].cls}`}>
                              {CHIP[k].mark}
                              {k}
                            </span>
                          </>
                        )}
                      </For>
                    </>
                  )}
                </For>
              </Show>
            </p>
            <table class="w-full tabular-nums">
              <thead>
                <tr class={TH_ROW}>
                  <th class={TH}>Sign</th>
                  <th class={TH} title="The Pushkara bhaga: degree n spans n−1° to n°">
                    Bhaga
                  </th>
                  <th class={TH} title="Pushkara navamsas within the sign, with the navamsa sign; V = vargottama">
                    Pushkara navamsas
                  </th>
                </tr>
              </thead>
              <tbody>
                <For each={s()}>
                  {(row) => (
                    <tr
                      class={[
                        "border-t border-line/50",
                        {
                          "bg-accent-soft shadow-[inset_4px_0_0_var(--color-accent)]": row.bhagaOccupants.length > 0,
                        },
                      ]}
                    >
                      <td class={`${TD} font-semibold text-fg`}>{row.sign}</td>
                      <td
                        class={`${TD} ${row.bhagaOccupants.length > 0 ? "text-[0.85rem] font-bold text-accent" : "text-faint"}`}
                      >
                        {row.bhagaDegree}°
                        <Occupants list={row.bhagaOccupants} kind="Pushkara bhaga" />
                      </td>
                      <td class={TD}>
                        <For each={row.amsas}>
                          {(a, i) => (
                            <span
                              class={
                                a.vargottama && a.occupants.length > 0
                                  ? "font-bold text-accent"
                                  : spot(a.occupants.length > 0)
                              }
                            >
                              {i() > 0 ? <span class="text-faint"> · </span> : null}
                              {fmtArc(a.start)}–{fmtArc(a.end)} {a.navamsaSign}
                              {a.vargottama ? (
                                <span
                                  class="ml-1 rounded border border-current px-0.5 text-[0.62rem] font-semibold"
                                  title="Vargottama: the navamsa is the sign itself"
                                >
                                  V
                                </span>
                              ) : null}
                              <Occupants
                                list={a.occupants}
                                kind={a.vargottama ? "Pushkara vargottama" : "Pushkara navamsa"}
                              />
                            </span>
                          )}
                        </For>
                      </td>
                    </tr>
                  )}
                </For>
              </tbody>
            </table>
          </>
        )}
      </Show>
    </div>
  );
}
