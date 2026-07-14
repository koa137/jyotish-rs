// Smooth mouse-wheel scrolling for WKWebView (Tauri on macOS).
//
// The trackpad sends many small pixel-precise wheel events, so it scrolls
// smoothly. A mouse wheel sends one large discrete "notch" event that the
// webview applies instantly — a jagged, stepped jump. We intercept those
// mousey events and ease the scroll instead; trackpad events (small,
// high-frequency) are left to scroll natively.

/** Per-scroller animation state: where we're easing toward, and the rAF id. */
type Anim = { target: number; raf: number };

// A wheel event is treated as "mouse" (and animated) when it isn't
// pixel-precise, or when a single event jumps at least this many pixels —
// well above a trackpad's typical per-event delta.
const MOUSE_DELTA_PX = 40;
// Fraction of the remaining distance covered each frame (higher = snappier).
const EASE = 0.2;
const LINE_PX = 16; // px per line, for line-mode (deltaMode 1) wheels

/** The nearest ancestor that can actually scroll `dir` (−1 up, +1 down). */
function scrollableAncestor(start: EventTarget | null, dir: number): HTMLElement | null {
  let el = start instanceof Element ? (start as HTMLElement) : null;
  while (el && el !== document.body && el !== document.documentElement) {
    const oy = getComputedStyle(el).overflowY;
    if ((oy === "auto" || oy === "scroll") && el.scrollHeight > el.clientHeight) {
      const atTop = el.scrollTop <= 0;
      const atBottom = el.scrollTop >= el.scrollHeight - el.clientHeight - 1;
      if (!((dir < 0 && atTop) || (dir > 0 && atBottom))) return el;
    }
    el = el.parentElement;
  }
  return null; // fall back to the document (page) scroll
}

/** Install the shim on `window`; returns a disposer that removes it. */
export function installSmoothWheel(): () => void {
  const anims = new WeakMap<Element | Window, Anim>();
  const doc = document.documentElement;

  const onWheel = (e: WheelEvent) => {
    const mousey = e.deltaMode !== 0 || Math.abs(e.deltaY) >= MOUSE_DELTA_PX;
    // ctrl+wheel is a zoom gesture — never hijack it.
    if (!mousey || e.ctrlKey || e.deltaY === 0) return;

    const dir = Math.sign(e.deltaY);
    const el = scrollableAncestor(e.target, dir);
    const key: Element | Window = el ?? window;
    const maxTop = el ? el.scrollHeight - el.clientHeight : doc.scrollHeight - window.innerHeight;
    const cur = el ? el.scrollTop : window.scrollY;
    // Nothing to do if this scroller (and thus the chosen one) can't move.
    if ((dir < 0 && cur <= 0) || (dir > 0 && cur >= maxTop)) return;

    e.preventDefault();
    const delta = e.deltaMode === 1 ? e.deltaY * LINE_PX : e.deltaY;
    const prev = anims.get(key);
    if (prev) cancelAnimationFrame(prev.raf);
    const target = Math.max(0, Math.min(maxTop, (prev ? prev.target : cur) + delta));

    const step = () => {
      const now = el ? el.scrollTop : window.scrollY;
      const diff = target - now;
      if (Math.abs(diff) < 0.5) {
        if (el) el.scrollTop = target;
        else window.scrollTo(0, target);
        anims.delete(key);
        return;
      }
      const next = now + diff * EASE;
      if (el) el.scrollTop = next;
      else window.scrollTo(0, next);
      const a = anims.get(key);
      if (a) a.raf = requestAnimationFrame(step);
    };
    anims.set(key, { target, raf: requestAnimationFrame(step) });
  };

  window.addEventListener("wheel", onWheel, { passive: false });
  return () => window.removeEventListener("wheel", onWheel);
}
