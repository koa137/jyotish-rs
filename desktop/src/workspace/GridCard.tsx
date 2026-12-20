import { Show } from "solid-js";
import type { JSX } from "@solidjs/web";
import { type Card, type CardType, ROW_H, GAP, MIN_SIZE } from "./layout";
import { ChartCard, type ChartCardConfig } from "../cards/ChartCard";
import { DashaCard, type DashaCardConfig } from "../cards/DashaCard";
import { PositionsCard, type PositionsCardConfig } from "../cards/PositionsCard";
import { AspectsCard, type AspectsCardConfig } from "../cards/AspectsCard";
import { DeitiesCard, type DeitiesCardConfig } from "../cards/DeitiesCard";
import { AshtakavargaCard, type AshtakavargaCardConfig } from "../cards/AshtakavargaCard";
import { TransitsCard } from "../cards/TransitsCard";
import { TransitChartCard } from "../cards/TransitChartCard";
import { BirthCard } from "../cards/BirthCard";
import { RectifyCard } from "../cards/RectifyCard";
import { NodeCard } from "../cards/NodeCard";
import { ShadbalaCard } from "../cards/ShadbalaCard";
import { DetailsCard } from "../cards/DetailsCard";
import { ChakraCard } from "../cards/ChakraCard";
import { YogaCard, type YogaCardConfig } from "../cards/YogaCard";
import { PushkaraCard, type PushkaraCardConfig } from "../cards/PushkaraCard";
import { PANEL } from "../lib/ui";

/** Each card type's title, shown in its header and in notifications. */
export const CARD_TITLES: Record<CardType, string> = {
  chart: "Chart",
  dasha: "Dasha",
  positions: "Positions",
  birth: "Birth",
  aspects: "Aspects",
  deities: "Deities",
  ashtakavarga: "Ashtakavarga",
  transits: "Transit table",
  transitChart: "Transit chart",
  rectify: "Rectify",
  node: "Node",
  shadbala: "Shadbala",
  details: "Graha details",
  chakras: "Chakras",
  yogas: "Yogas",
  pushkara: "Pushkara",
};

export function GridCard(p: {
  card: Card;
  cellW: number;
  /** Just added: animate in and glow. */
  fresh?: boolean;
  onMoveStart: (e: PointerEvent) => void;
  onResizeStart: (e: PointerEvent) => void;
  onRemove: () => void;
  onConfig: (config: Record<string, unknown>) => void;
  dragging: boolean;
  // Live pixel offset while this card is being dragged/resized (null otherwise).
  // "move" translates the card to follow the cursor; "resize" grows its size.
  live: { mode: "move" | "resize"; dx: number; dy: number } | null;
}): JSX.Element {
  const c = () => p.card;
  const title = () => CARD_TITLES[c().type];
  const resizing = () => p.live?.mode === "resize";
  const width = () => {
    const base = c().w * p.cellW - GAP;
    return resizing() ? Math.max(MIN_SIZE[c().type].w * p.cellW - GAP, base + p.live!.dx) : base;
  };
  const height = () => {
    const base = c().h * ROW_H - GAP;
    return resizing() ? Math.max(MIN_SIZE[c().type].h * ROW_H - GAP, base + p.live!.dy) : base;
  };
  const transform = () => (p.live?.mode === "move" ? `translate(${p.live.dx}px, ${p.live.dy}px)` : undefined);
  return (
    <div
      data-card-id={c().id}
      class={[
        `absolute overflow-hidden flex flex-col ${PANEL}`,
        { "z-20 opacity-90 shadow-lg": p.dragging, "card-new": p.fresh },
      ]}
      style={{
        left: `${c().x * p.cellW}px`,
        top: `${c().y * ROW_H}px`,
        width: `${width()}px`,
        height: `${height()}px`,
        transform: transform(),
        // Give each card its own compositing layer so page scrolling
        // translates the rasterized cards on the GPU instead of repainting
        // their SVG charts / tables every wheel step (WKWebView scroll jank).
        "will-change": "transform",
      }}
    >
      <div
        class="flex cursor-move items-center justify-between border-b border-line px-2 py-1 text-[0.72rem] font-semibold text-muted select-none"
        onPointerDown={p.onMoveStart}
      >
        <span>{title()}</span>
        <button
          class="rounded px-1 text-faint opacity-60 hover:text-error hover:opacity-100"
          title="Remove card"
          onPointerDown={(e) => e.stopPropagation()}
          onClick={p.onRemove}
        >
          ✕
        </button>
      </div>
      <div class="min-h-0 flex-1 overflow-auto p-2">
        <Show when={c().type === "chart"}>
          <ChartCard config={c().config as ChartCardConfig} onConfig={p.onConfig} />
        </Show>
        <Show when={c().type === "dasha"}>
          <DashaCard config={c().config as DashaCardConfig} onConfig={p.onConfig} />
        </Show>
        <Show when={c().type === "positions"}>
          <PositionsCard config={c().config as PositionsCardConfig} onConfig={p.onConfig} />
        </Show>
        <Show when={c().type === "aspects"}>
          <AspectsCard config={c().config as AspectsCardConfig} onConfig={p.onConfig} />
        </Show>
        <Show when={c().type === "deities"}>
          <DeitiesCard config={c().config as DeitiesCardConfig} onConfig={p.onConfig} />
        </Show>
        <Show when={c().type === "ashtakavarga"}>
          <AshtakavargaCard config={c().config as AshtakavargaCardConfig} onConfig={p.onConfig} />
        </Show>
        <Show when={c().type === "transits"}>
          <TransitsCard />
        </Show>
        <Show when={c().type === "transitChart"}>
          <TransitChartCard />
        </Show>
        <Show when={c().type === "birth"}>
          <BirthCard config={{}} />
        </Show>
        <Show when={c().type === "rectify"}>
          <RectifyCard />
        </Show>
        <Show when={c().type === "node"}>
          <NodeCard />
        </Show>
        <Show when={c().type === "details"}>
          <DetailsCard />
        </Show>
        <Show when={c().type === "pushkara"}>
          <PushkaraCard config={c().config as PushkaraCardConfig} onConfig={p.onConfig} />
        </Show>
        <Show when={c().type === "chakras"}>
          <ChakraCard config={c().config as { view?: string }} onConfig={p.onConfig} />
        </Show>
        <Show when={c().type === "yogas"}>
          <YogaCard config={c().config as YogaCardConfig} onConfig={p.onConfig} />
        </Show>
        <Show when={c().type === "shadbala"}>
          <ShadbalaCard
            config={
              c().config as { view?: "planets" | "houses" | "vimsopaka" | "vaiseshikamsa"; display?: "table" | "chart" }
            }
            onConfig={p.onConfig}
          />
        </Show>
      </div>
      <div
        class="absolute bottom-0 right-0 h-4 w-4 cursor-se-resize"
        style={{ background: "linear-gradient(135deg, transparent 50%, var(--color-line-strong) 50%)" }}
        onPointerDown={p.onResizeStart}
      />
    </div>
  );
}
