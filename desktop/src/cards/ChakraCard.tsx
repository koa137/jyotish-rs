import { createSignal, For, Show } from "solid-js";
import type { JSX } from "@solidjs/web";
import { createFetched } from "../lib/fetched";
import { invoke } from "@tauri-apps/api/core";
import { useChart } from "../chart/ChartContext";

type Cell = { row: number; col: number; kind: string; label: string };
type Body = { graha: string; row: number; col: number; retrograde: boolean };
type Label = { x: number; y: number; label: string };
type SlotBody = { graha: string; slot: number; retrograde: boolean };
type FigureChakra = {
  id: string;
  name: string;
  basis: string;
  segments: [number, number, number, number][];
  circles: [number, number, number, number][];
  slots: Label[];
  captions: Label[];
  natal: SlotBody[];
  transit: SlotBody[];
};
type Chakras = {
  figures: FigureChakra[];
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
type View = string;
const VIEWS: [string, string][] = [
  ["sbc", "Sarvatobhadra"],
  ["kota", "Kota"],
  ["kalachakra", "Kalachakra"],
  ["sudarsana", "Sudarsana"],
  ["shoola", "Shoola"],
  ["suryaKalanala", "Surya Kalanala"],
  ["chandraKalanala", "Chandra Kalanala"],
  ["tripataki", "Tripataki"],
];

const ABBR: Record<string, string> = {
  Lagna: "La",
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

/** A figure chakra drawn from JHora's line art: labels in 12-unit cells of a
 * 144-unit box, natal bodies (bold) and today's transits under each label. */
function FigureView(p: { f: FigureChakra; transit: boolean }): JSX.Element {
  const at = (list: SlotBody[], k: number) => list.filter((b) => b.slot === k);
  const tag = (b: SlotBody) => `${ABBR[b.graha] ?? b.graha}${b.retrograde ? "℞" : ""}`;
  // Sudarsana's labels sit on each ring's inner edge; its bodies go further
  // out along the sign's direction (ring radii 38.5 and 55.5 of 72).
  const RING_BODY_RADIUS = [26, 47, 64];
  const bodyPos = (k: number, line: number) => {
    const s = p.f.slots[k];
    const [cx, cy] = [s.x + 6, s.y + 6];
    if (p.f.id !== "sudarsana") return { x: cx, y: s.y + 9 + line * 5 };
    const a = Math.atan2(cy - 72, cx - 72);
    const r = RING_BODY_RADIUS[Math.floor(k / 12)];
    return { x: 72 + r * Math.cos(a), y: 71 + r * Math.sin(a) + line * 4.5 };
  };
  const anchor = (x: number) => (x < 40 ? "start" : x > 100 ? "end" : "middle");
  // Sign names shortened to three letters, nakshatras to five.
  const short = (s: string) => (p.f.id === "sudarsana" || p.f.id === "tripataki" ? s.slice(0, 3) : s.slice(0, 5));
  return (
    <svg
      viewBox="-14 -20 172 192"
      class="mx-auto block"
      // As large as the card allows, keeping the figure's 172:192 shape.
      style={{ width: "min(100cqw, calc(100cqh * 172 / 192))" }}
      role="img"
      aria-label={p.f.name}
    >
      <g class="stroke-line" stroke-width="0.8" fill="none">
        <For each={p.f.circles}>
          {([x1, y1, x2, y2]) => (
            <ellipse cx={(x1 + x2) / 2} cy={(y1 + y2) / 2} rx={(x2 - x1) / 2} ry={(y2 - y1) / 2} />
          )}
        </For>
        <For each={p.f.segments}>{([x1, y1, x2, y2]) => <line x1={x1} y1={y1} x2={x2} y2={y2} />}</For>
      </g>
      <For each={p.f.captions}>
        {(c) => (
          <text x={c.x + 6} y={c.y + 4} text-anchor={anchor(c.x)} class="fill-faint" font-size="3.6">
            {c.label}
          </text>
        )}
      </For>
      <For each={p.f.slots}>
        {(s, k) => (
          <g>
            <title>{s.label}</title>
            <text x={s.x + 6} y={s.y + 4} text-anchor="middle" class="fill-muted" font-size="4">
              {short(s.label)}
            </text>
            <text
              x={bodyPos(k(), 0).x}
              y={bodyPos(k(), 0).y}
              text-anchor="middle"
              class="fill-fg"
              font-size="4"
              font-weight="600"
            >
              {at(p.f.natal, k()).map(tag).join(" ")}
            </text>
            <Show when={p.transit}>
              <text x={bodyPos(k(), 1).x} y={bodyPos(k(), 1).y} text-anchor="middle" class="fill-accent" font-size="4">
                {at(p.f.transit, k()).map(tag).join(" ")}
              </text>
            </Show>
          </g>
        )}
      </For>
    </svg>
  );
}

/** JHora's chakras: Sarvatobhadra and Kota on 9×9 grids (east on the
 * right), and the figure chakras (Kalachakra, Sudarsana, Shoola, Surya and
 * Chandra Kalanala, Tripataki), with the natal bodies and today's transits. */
export function ChakraCard(p: { config: { view?: View }; onConfig: (c: { view?: View }) => void }): JSX.Element {
  const ctx = useChart();
  const data = createFetched(
    () => ctx.castBirth(),
    (birth) => invoke<Chakras>("get_chakras", { birth }).catch(() => null),
  );
  const [showTransit, setShowTransit] = createSignal(true);
  const view = () => p.config.view ?? "sbc";
  const figure = (d: Chakras) => d.figures.find((f) => f.id === view());
  const cells = (d: Chakras) => (view() === "sbc" ? d.sbc : d.kota);
  const natal = (d: Chakras) => (view() === "sbc" ? d.sbcNatal : d.kotaNatal);
  const transit = (d: Chakras) => (view() === "sbc" ? d.sbcTransit : d.kotaTransit);
  const at = (list: Body[], r: number, c: number) => list.filter((b) => b.row === r && b.col === c);
  const tag = (b: Body) => `${ABBR[b.graha] ?? b.graha}${b.retrograde ? "℞" : ""}`;

  return (
    <div class="flex h-full flex-col gap-2 overflow-auto text-[0.7rem]">
      <div class="flex flex-wrap items-center gap-2">
        <select
          class="rounded border border-line bg-panel-2 px-1.5 py-0.5 text-[0.76rem]"
          value={view()}
          onChange={(e) => p.onConfig({ ...p.config, view: e.currentTarget.value })}
        >
          <For each={VIEWS}>{([id, label]) => <option value={id}>{label}</option>}</For>
        </select>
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
            <Show when={figure(d())}>
              {(f) => (
                <>
                  <p class="text-muted">{f().basis}</p>
                  <div class="min-h-[220px] flex-1" style={{ "container-type": "size" }}>
                    <FigureView f={f()} transit={showTransit()} />
                  </div>
                </>
              )}
            </Show>
            <Show when={!figure(d())}>
              {/* The grid fills the card as a square (the smaller of its width and
                  height), and its text grows with the cells. */}
              <div class="min-h-[220px] flex-1" style={{ "container-type": "size" }}>
                <div
                  class="mx-auto grid grid-cols-9 grid-rows-9 gap-px rounded border border-line bg-line"
                  style={{
                    width: "min(100cqw, 100cqh)",
                    height: "min(100cqw, 100cqh)",
                    "font-size": "clamp(0.7rem, 1.5cqmin, 1.05rem)",
                  }}
                >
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
                          {/* Long names (Purva Bhadrapada) wrap onto a second line. */}
                          <span
                            class="line-clamp-2 max-w-full break-words text-muted"
                            style={{ "font-size": "clamp(0.62rem, 1.3cqmin, 0.92rem)" }}
                          >
                            {cell()?.label ?? ""}
                          </span>
                          <span class="font-semibold text-fg">{at(natal(d()), r, c).map(tag).join(" ")}</span>
                          <Show when={showTransit()}>
                            <span class="text-accent">{at(transit(d()), r, c).map(tag).join(" ")}</span>
                          </Show>
                        </div>
                      );
                    }}
                  </For>
                </div>
              </div>
            </Show>
            <p class="text-faint">
              Natal bodies in bold; today's transits in the accent colour.
              <Show when={!figure(d())}> East is on the right.</Show>
            </p>
          </>
        )}
      </Show>
    </div>
  );
}
