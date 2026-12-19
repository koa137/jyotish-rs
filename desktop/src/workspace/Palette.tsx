import { For, Show } from "solid-js";
import { type Card, type CardType, DEFAULT_SIZE, nextFreeSlot, uid } from "./layout";

const ITEMS: { type: CardType; label: string }[] = [
  { type: "chart", label: "Chart" },
  { type: "dasha", label: "Dasha" },
  { type: "positions", label: "Positions" },
  { type: "aspects", label: "Aspects" },
  { type: "deities", label: "Deities" },
  { type: "ashtakavarga", label: "Ashtakavarga" },
  { type: "transits", label: "Transit table" },
  { type: "transitChart", label: "Transit chart" },
  { type: "birth", label: "Birth details" },
  { type: "rectify", label: "Rectify time" },
  { type: "node", label: "Node" },
  { type: "shadbala", label: "Shadbala" },
  { type: "details", label: "Graha details" },
  { type: "pushkara", label: "Pushkara" },
  { type: "chakras", label: "Chakras (SBC, Kota)" },
  { type: "yogas", label: "Yogas" },
];

export function Palette(p: { open: boolean; existing: Card[]; cols: number; onAdd: (c: Card) => void }) {
  const add = (type: CardType) => {
    const size = DEFAULT_SIZE[type];
    // Place into the canvas's live column count, not the 12-column base.
    const slot = nextFreeSlot(p.existing, size.w, size.h, p.cols);
    const config =
      type === "chart"
        ? { varga: "D1", chalit: false }
        : type === "positions" || type === "aspects" || type === "ashtakavarga" || type === "pushkara"
          ? { varga: "D1" }
          : type === "deities"
            ? { varga: "D60" }
            : {};
    p.onAdd({ id: uid(), type, x: slot.x, y: slot.y, w: size.w, h: size.h, config });
  };
  return (
    <Show when={p.open}>
      {/* Sticks to the top while scrolling, so cards can be added one after another. */}
      <div class="sticky top-[3.75rem] ml-3 max-h-[calc(100vh-4.75rem)] w-48 shrink-0 self-start overflow-y-auto rounded-panel border border-line bg-panel p-3">
        <h3 class="mb-2 text-[0.72rem] font-semibold uppercase tracking-[0.04em] text-faint">Add card</h3>
        <div class="flex flex-col gap-2">
          <For each={ITEMS}>
            {(it) => (
              <button
                class="rounded-md border border-line-strong px-3 py-2 text-left text-[0.85rem] hover:border-accent hover:bg-panel-2"
                onClick={() => add(it.type)}
              >
                + {it.label}
              </button>
            )}
          </For>
        </div>
      </div>
    </Show>
  );
}
