import { Index, Show, createSignal, onCleanup, onMount } from "solid-js";
import { GridCard } from "./GridCard";
import { type Workspace as WS, type Card, COLS, ROW_H, GAP, clampCard, applyDrag } from "./layout";
import { Palette } from "./Palette";

// In-flight drag/resize state, tracked in raw pixels so the card follows the
// cursor smoothly. `ghost` is the snapped grid cell the card will land in on
// release — rendered as a placeholder outline and committed on pointerup.
type Live = { id: string; mode: "move" | "resize"; dx: number; dy: number; ghost: Card };

export function Workspace(p: { workspace: WS; onChange: (ws: WS) => void; paletteOpen: boolean }) {
  let host!: HTMLDivElement;
  const [width, setWidth] = createSignal(1200);
  const cell = () => width() / COLS; // pixel width of one grid column
  const [live, setLive] = createSignal<Live | null>(null);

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
    // Capture the card's geometry and the press point ONCE; every pointermove
    // computes the delta from these fixed anchors so sub-cell motion accumulates.
    const orig = { ...p.workspace.cards.find((x) => x.id === id)! };
    const sx = e.clientX;
    const sy = e.clientY;
    setLive({ id, mode, dx: 0, dy: 0, ghost: orig });
    const move = (ev: PointerEvent) => {
      const dx = ev.clientX - sx;
      const dy = ev.clientY - sy;
      // Follow the cursor in pixels; snap only the ghost target to the grid.
      const ghost = applyDrag(orig, mode, Math.round(dx / cell()), Math.round(dy / ROW_H));
      setLive({ id, mode, dx, dy, ghost });
    };
    const up = () => {
      const l = live();
      if (l) update(id, () => l.ghost); // commit the snapped position once
      setLive(null);
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
  };

  const rows = () => Math.max(6, ...p.workspace.cards.map((c) => c.y + c.h)) + 2;

  const addCard = (card: Card) => p.onChange({ ...p.workspace, cards: [...p.workspace.cards, card] });
  const removeCard = (id: string) => p.onChange({ ...p.workspace, cards: p.workspace.cards.filter((c) => c.id !== id) });

  return (
    <div class="relative flex">
      <div ref={host} class="relative flex-1" style={{ height: `${rows() * ROW_H}px` }}>
        <Show when={live()}>
          {(l) => (
            <div
              class="absolute z-10 rounded-panel pointer-events-none"
              style={{
                left: `${l().ghost.x * cell()}px`,
                top: `${l().ghost.y * ROW_H}px`,
                width: `${l().ghost.w * cell() - GAP}px`,
                height: `${l().ghost.h * ROW_H - GAP}px`,
                border: "2px dashed var(--color-accent)",
                background: "var(--color-accent-soft)",
              }}
            />
          )}
        </Show>
        <Index each={p.workspace.cards}>
          {(card) => (
            <GridCard
              card={card()} cellW={cell()}
              dragging={live()?.id === card().id}
              live={live()?.id === card().id ? live()! : null}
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
