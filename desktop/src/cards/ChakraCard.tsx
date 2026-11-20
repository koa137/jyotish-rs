import { createResource, createSignal, For, Show, type JSX } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import { useChart } from "../chart/ChartContext";

type Cell = { row: number; col: number; kind: string; label: string };
type Body = { graha: string; row: number; col: number; retrograde: boolean };
type Chakras = {
  sbc: Cell[];
  sbcNatal: Body[];
  sbcTransit: Body[];
  kota: Cell[];
  kotaNatal: Body[];
  kotaTransit: Body[];
  kotaRegions: string[];
  kotaSwami: string;
  kotaPala: string;
  janmaNakshatra: string;
};
type View = "sbc" | "kota";

const ABBR: Record<string, string> = {
  Sun: "Su", Moon: "Mo", Mars: "Ma", Mercury: "Me", Jupiter: "Ju", Venus: "Ve", Saturn: "Sa", Rahu: "Ra", Ketu: "Ke",
};
/** Cell tint by what the cell holds (Sarvatobhadra) or Kota region. */
const TINT: Record<string, string> = {
  nakshatra: "bg-panel-2",
  vowel: "bg-accent/10",
  consonant: "bg-accent/5",
  rasi: "bg-panel-2",
  tithiVara: "bg-accent/15",
  region0: "bg-panel-2",
  region1: "bg-accent/10",
  region2: "bg-accent/20",
  region3: "bg-accent/30",
};

/** The Sarvatobhadra and Kota chakras on JHora's 9×9 grids (east on the
 * right), with the natal planets and today's transits in their nakshatras. */
export function ChakraCard(p: { config: { view?: View }; onConfig: (c: { view?: View }) => void }): JSX.Element {
  const ctx = useChart();
  const [data] = createResource(
    () => ctx.castBirth(),
    (birth) => invoke<Chakras>("get_chakras", { birth }).catch(() => null),
  );
  const [showTransit, setShowTransit] = createSignal(true);
  const view = () => p.config.view ?? "sbc";
  const cells = (d: Chakras) => (view() === "sbc" ? d.sbc : d.kota);
  const natal = (d: Chakras) => (view() === "sbc" ? d.sbcNatal : d.kotaNatal);
  const transit = (d: Chakras) => (view() === "sbc" ? d.sbcTransit : d.kotaTransit);
  const at = (list: Body[], r: number, c: number) => list.filter((b) => b.row === r && b.col === c);
  const tag = (b: Body) => `${ABBR[b.graha] ?? b.graha}${b.retrograde ? "℞" : ""}`;

  return (
    <div class="flex h-full flex-col gap-2 overflow-auto text-[0.7rem]">
      <div class="flex flex-wrap items-center gap-2">
        <div class="inline-flex rounded-lg border border-line bg-panel-2 p-[2px]">
          <For each={[["sbc", "Sarvatobhadra"], ["kota", "Kota"]] as const}>
            {([id, label]) => (
              <button
                class="rounded-md px-3 py-0.5 text-[0.76rem] font-semibold"
                classList={{ "bg-accent text-white": view() === id, "text-muted hover:text-fg": view() !== id }}
                onClick={() => p.onConfig({ ...p.config, view: id })}
              >
                {label}
              </button>
            )}
          </For>
        </div>
        <label class="flex items-center gap-1 text-muted">
          <input type="checkbox" checked={showTransit()} onChange={(e) => setShowTransit(e.currentTarget.checked)} />
          Today's transits
        </label>
      </div>
      <Show when={data()} fallback={<p class="text-faint">{data.loading ? "Computing…" : "Unavailable."}</p>}>
        {(d) => (
          <>
            <Show when={view() === "kota"}>
              <p class="text-muted">
                Janma: <span class="font-semibold text-fg">{d().janmaNakshatra}</span> · Kota Swami:{" "}
                <span class="font-semibold text-fg">{d().kotaSwami}</span> · Kota Pala:{" "}
                <span class="font-semibold text-fg">{d().kotaPala}</span>
              </p>
            </Show>
            <div class="grid aspect-square w-full max-w-[36rem] grid-cols-9 grid-rows-9 gap-px rounded border border-line bg-line">
              <For each={Array.from({ length: 81 }, (_, i) => i)}>
                {(i) => {
                  const r = Math.floor(i / 9);
                  const c = i % 9;
                  const cell = () => cells(d()).find((x) => x.row === r && x.col === c);
                  const regionName = () => {
                    const k = cell()?.kind ?? "";
                    return k.startsWith("region") ? d().kotaRegions[Number(k.slice(6))] : "";
                  };
                  return (
                    <div
                      class={`flex flex-col items-center justify-center overflow-hidden p-[2px] text-center leading-tight ${TINT[cell()?.kind ?? ""] ?? "bg-panel"}`}
                      title={[cell()?.label, regionName()].filter(Boolean).join(" — ")}
                    >
                      <span class="truncate text-[0.62rem] text-muted">{cell()?.label ?? ""}</span>
                      <span class="font-semibold text-fg">{at(natal(d()), r, c).map(tag).join(" ")}</span>
                      <Show when={showTransit()}>
                        <span class="text-accent">{at(transit(d()), r, c).map(tag).join(" ")}</span>
                      </Show>
                    </div>
                  );
                }}
              </For>
            </div>
            <p class="text-faint">Natal planets in bold; today's transits in the accent colour. East is on the right.</p>
          </>
        )}
      </Show>
    </div>
  );
}
