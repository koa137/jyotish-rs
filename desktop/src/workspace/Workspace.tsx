import { For, Show, createEffect, createSignal, flush, onSettled } from "solid-js";
import { CARD_TITLES, GridCard } from "./GridCard";
import { toast } from "../lib/toast";
import {
  type Workspace as WS,
  type Card,
  ROW_H,
  GAP,
  clampCard,
  applyDrag,
  colsFor,
  reflow,
  overlaps,
  nextFreeSlot,
} from "./layout";
import { Palette } from "./Palette";

// In-flight drag/resize state, tracked in raw pixels so the card follows the
// cursor smoothly. `ghost` is the snapped grid cell the card will land in on
// release — rendered as a placeholder outline and committed on pointerup.
type Live = { id: string; mode: "move" | "resize"; dx: number; dy: number; ghost: Card };

// The card just added, highlighted until its glow fades (ids are unique across
// every tab's workspaces).
const [freshId, setFreshId] = createSignal<string | null>(null);
let freshTimer: number | undefined;

/** Scroll a just-added card into view and highlight it. Call after adding it. */
export function revealCard(id: string) {
  setFreshId(id);
  clearTimeout(freshTimer);
  freshTimer = setTimeout(() => setFreshId(null), 1800) as unknown as number;
  flush(); // render the card now, so it can be scrolled to
  requestAnimationFrame(() =>
    document.querySelector(`[data-card-id="${id}"]`)?.scrollIntoView({ behavior: "smooth", block: "nearest" }),
  );
}

export function Workspace(p: {
  workspace: WS;
  onChange: (ws: WS) => void;
  paletteOpen: boolean;
  /** A workspace of this dashboard as it stands now, by id (for Undo after
   * switching workspaces). */
  lookup: (id: string) => WS | undefined;
}) {
  let outer!: HTMLDivElement;
  let host!: HTMLDivElement;
  // Both 0 until measured; the reflow effect waits for a real width.
  // `width` is the card canvas (shrinks when the palette opens); `frame` is the
  // whole component and does NOT, which is what the column count keys off.
  const [width, setWidth] = createSignal(0);
  const [frame, setFrame] = createSignal(0);
  // Columns follow the frame width so a cell stays ~TARGET_CELL px on every
  // monitor. Cards then keep their designed size and a wide screen fits more
  // of them, instead of stretching three cards across 3440px. Deriving this
  // from `frame` rather than `width` means opening the palette only narrows the
  // cells slightly — it must never re-pack the user's layout.
  const cols = () => colsFor(frame() || 1472);
  const cell = () => (width() || 1472) / cols(); // pixel width of one grid column
  const [live, setLive] = createSignal<Live | null>(null);

  onSettled(() => {
    const ro = new ResizeObserver(() => {
      setWidth(host.clientWidth);
      setFrame(outer.clientWidth);
    });
    ro.observe(host);
    ro.observe(outer);
    setWidth(host.clientWidth);
    setFrame(outer.clientWidth);
    return () => ro.disconnect();
  });

  // A layout arranged at a different column count — another monitor, or a
  // resized window — is re-packed to this one. Sizes and reading order are
  // kept; only positions move. Skipped until the canvas has been measured.
  createEffect(
    () => ({ c: cols(), ws: frame() ? p.workspace : null }),
    ({ c, ws }) => {
      if (!ws || ws.cols === c) return;
      p.onChange({ ...ws, cols: c, cards: reflow(ws.cards, c) });
    },
  );

  const update = (id: string, fn: (c: Card) => Card) =>
    p.onChange({
      ...p.workspace,
      cards: p.workspace.cards.map((c) => (c.id === id ? clampCard(fn(c), cols()) : c)),
    });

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
      const ghost = applyDrag(orig, mode, Math.round(dx / cell()), Math.round(dy / ROW_H), cols());
      setLive({ id, mode, dx, dy, ghost });
    };
    const end = (commit: boolean) => () => {
      const l = live();
      if (commit && l) update(id, () => l.ghost); // commit the snapped position once
      setLive(null);
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
      window.removeEventListener("pointercancel", cancel);
    };
    const up = end(true);
    // An interrupted drag (a system gesture, lost capture) is abandoned, not
    // left armed for the next click anywhere to drop a stale ghost.
    const cancel = end(false);
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    window.addEventListener("pointercancel", cancel);
  };

  const rows = () => Math.max(6, ...p.workspace.cards.map((c) => c.y + c.h)) + 2;

  const addCard = (card: Card) => {
    p.onChange({ ...p.workspace, cards: [...p.workspace.cards, card] });
    revealCard(card.id);
    toast(`Added ${CARD_TITLES[card.type]} card`, { kind: "success" });
  };
  const removeCard = (id: string) => {
    const card = p.workspace.cards.find((c) => c.id === id);
    const after = { ...p.workspace, cards: p.workspace.cards.filter((c) => c.id !== id) };
    p.onChange(after);
    if (!card) return;
    toast(`Removed ${CARD_TITLES[card.type]} card`, {
      action: {
        label: "Undo",
        run: () => {
          // Into the workspace it came from, as it stands now, even if another
          // is showing (updates go to a workspace by id).
          const ws = p.lookup(after.id);
          if (!ws) return toast("That workspace no longer exists", { kind: "error" });
          // Back where it was, unless another card has taken that spot since.
          const cards = ws.cards;
          const spot = cards.some((c) => overlaps(c, card)) ? nextFreeSlot(cards, card.w, card.h, cols()) : card;
          const restored = { ...card, x: spot.x, y: spot.y };
          p.onChange({ ...ws, cards: [...cards, restored] });
          if (ws.id === p.workspace.id) revealCard(card.id);
        },
      },
    });
  };

  return (
    <div ref={outer} class="relative flex">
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
        <For each={p.workspace.cards} keyed={false}>
          {(card) => (
            <GridCard
              card={card()}
              cellW={cell()}
              fresh={freshId() === card().id}
              dragging={live()?.id === card().id}
              live={live()?.id === card().id ? live()! : null}
              onMoveStart={(e) => start(card().id, "move")(e)}
              onResizeStart={(e) => start(card().id, "resize")(e)}
              onRemove={() => removeCard(card().id)}
              onConfig={(config) => update(card().id, (c) => ({ ...c, config }))}
            />
          )}
        </For>
      </div>
      <Palette open={p.paletteOpen} onAdd={addCard} existing={p.workspace.cards} cols={cols()} />
    </div>
  );
}
