import { Show, type JSX } from "solid-js";
import { type Card, ROW_H, GAP } from "./layout";
import { ChartCard, type ChartCardConfig } from "../cards/ChartCard";
import { DashaCard, type DashaCardConfig } from "../cards/DashaCard";
import { PositionsCard, type PositionsCardConfig } from "../cards/PositionsCard";
import { BirthCard } from "../cards/BirthCard";
import { PANEL } from "../lib/ui";

export function GridCard(p: {
  card: Card; cellW: number;
  onMoveStart: (e: PointerEvent) => void;
  onResizeStart: (e: PointerEvent) => void;
  onRemove: () => void;
  onConfig: (config: Record<string, unknown>) => void;
  dragging: boolean;
}): JSX.Element {
  const c = () => p.card;
  const title = () => ({ chart: "Chart", dasha: "Dasha", positions: "Positions", birth: "Birth" })[c().type];
  return (
    <div
      class={`absolute overflow-hidden flex flex-col ${PANEL}`}
      classList={{ "z-20 opacity-90 shadow-lg": p.dragging }}
      style={{
        left: `${c().x * p.cellW}px`,
        top: `${c().y * ROW_H}px`,
        width: `${c().w * p.cellW - GAP}px`,
        height: `${c().h * ROW_H - GAP}px`,
      }}
    >
      <div
        class="flex cursor-move items-center justify-between border-b border-line px-2 py-1 text-[0.72rem] font-semibold text-muted select-none"
        onPointerDown={p.onMoveStart}
      >
        <span>{title()}</span>
        <button class="px-1 text-faint hover:text-error" onPointerDown={(e) => e.stopPropagation()} onClick={p.onRemove}>✕</button>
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
        <Show when={c().type === "birth"}>
          <BirthCard config={{}} />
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
