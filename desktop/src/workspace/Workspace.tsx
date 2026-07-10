import { Index, createSignal, onCleanup, onMount } from "solid-js";
import { GridCard } from "./GridCard";
import { type Workspace as WS, type Card, COLS, ROW_H, clampCard, MIN_SIZE } from "./layout";
import { Palette } from "./Palette";

export function Workspace(p: { workspace: WS; onChange: (ws: WS) => void; paletteOpen: boolean }) {
  let host!: HTMLDivElement;
  const [width, setWidth] = createSignal(1200);
  const cell = () => width() / COLS; // pixel width of one grid column
  const [drag, setDrag] = createSignal<{ id: string; mode: "move" | "resize"; sx: number; sy: number; ox: number; oy: number } | null>(null);

  onMount(() => {
    const ro = new ResizeObserver(() => setWidth(host.clientWidth));
    ro.observe(host);
    setWidth(host.clientWidth);
    onCleanup(() => ro.disconnect());
  });

  const update = (id: string, fn: (c: Card) => Card) =>
    p.onChange({ ...p.workspace, cards: p.workspace.cards.map((c) => (c.id === id ? clampCard(fn(c)) : c)) });

  const start = (id: string, mode: "move" | "resize") => (e: PointerEvent) => {
    e.preventDefault();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    const c = p.workspace.cards.find((x) => x.id === id)!;
    setDrag({ id, mode, sx: e.clientX, sy: e.clientY, ox: c.x, oy: c.y });
    const move = (ev: PointerEvent) => {
      const d = drag(); if (!d) return;
      const dcx = Math.round((ev.clientX - d.sx) / cell());
      const dcy = Math.round((ev.clientY - d.sy) / ROW_H);
      update(id, (card) => {
        if (d.mode === "move") return { ...card, x: d.ox + dcx, y: d.oy + dcy };
        const min = MIN_SIZE[card.type];
        return { ...card, w: Math.max(min.w, card.w + dcx), h: Math.max(min.h, card.h + dcy) };
      });
      // re-anchor so deltas are incremental
      setDrag({ ...d, sx: ev.clientX, sy: ev.clientY, ox: d.mode === "move" ? d.ox + dcx : d.ox, oy: d.mode === "move" ? d.oy + dcy : d.oy });
    };
    const up = () => { setDrag(null); window.removeEventListener("pointermove", move); window.removeEventListener("pointerup", up); };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
  };

  const rows = () => Math.max(6, ...p.workspace.cards.map((c) => c.y + c.h)) + 2;

  const addCard = (card: Card) => p.onChange({ ...p.workspace, cards: [...p.workspace.cards, card] });
  const removeCard = (id: string) => p.onChange({ ...p.workspace, cards: p.workspace.cards.filter((c) => c.id !== id) });

  return (
    <div class="relative flex">
      <div ref={host} class="relative flex-1" style={{ height: `${rows() * ROW_H}px` }}>
        <Index each={p.workspace.cards}>
          {(card) => (
            <GridCard
              card={card()} cellW={cell()}
              dragging={drag()?.id === card().id}
              onMoveStart={(e) => start(card().id, "move")(e)}
              onResizeStart={(e) => start(card().id, "resize")(e)}
              onRemove={() => removeCard(card().id)}
              onConfig={(config) => update(card().id, (c) => ({ ...c, config }))}
            />
          )}
        </Index>
      </div>
      <Palette open={p.paletteOpen} onAdd={addCard} existing={p.workspace.cards} />
    </div>
  );
}
