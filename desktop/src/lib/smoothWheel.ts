// Smooth mouse-wheel scrolling for WKWebView (Tauri on macOS).
//
// A mouse wheel sends one large discrete "notch" per turn that the webview
// applies instantly — a jagged, stepped jump. We intercept those and ease the
// scroll instead. A trackpad already scrolls smoothly (native momentum) and
// must NEVER be intercepted: hijacking even a few events mid-flick fights
// WebKit's momentum and stutters/stops the scroll.
//
// Telling them apart is the whole game. On macOS both report pixel-precise
// deltas (deltaMode 0), so delta *size* can't classify them — a fast trackpad
// flick produces per-event deltas as large as a mouse notch. Instead we use
// speed-independent signals (delta mode, and a clean 120-multiple wheelDeltaY
// with no horizontal component = a real notch), and we classify ONCE per
// gesture and hold it, so a fast flick can't flip to "mouse" partway through.
//
// The workspace also nests scrollers (the page, plus each card's overflow-auto
// body). For the animated mouse path, a gesture LATCHES to the scroller it
// started on so it doesn't get captured when the cursor drifts over a card;
// when that scroller hits its edge, chaining hands off to the page. Trackpad
// gestures go native, where WebKit does its own latching.

/** Per-scroller animation state: where we're easing toward, and the rAF id. */
type Anim = { target: number; raf: number };

/** Which scroller a gesture is latched to (`el: null` = page/window). */
type Latch = { el: HTMLElement | null; set: boolean };

// Fraction of the remaining distance covered each frame (higher = snappier).
const EASE = 0.2;
const LINE_PX = 16; // px per line, for line-mode (deltaMode 1) wheels
// Wheel events closer together than this belong to the same gesture (same
// device classification and same latched scroller); a longer pause starts a
// fresh gesture.
const GESTURE_GAP_MS = 150;

/** Fields of a WheelEvent we classify on (`wheelDeltaY` is non-standard). */
type WheelLike = { deltaMode: number; deltaX: number; wheelDeltaY?: number };

export const needsSmoothWheel = (userAgent: string): boolean => userAgent.includes("Macintosh");

/**
 * Is this a physical mouse wheel (which we ease) rather than a trackpad (which
 * scrolls natively)? Uses only speed-independent signals so a fast trackpad
 * flick isn't mistaken for a wheel. Only called for the FIRST event of a
 * gesture; the result is held for the rest of it.
 */
export function isMouseWheel(e: WheelLike): boolean {
  // Line/page deltas are only ever produced by a wheel.
  if (e.deltaMode !== 0) return true;
  // A wheel notch reports wheelDeltaY in multiples of 120 with no horizontal
  // component; a trackpad reports continuous, often two-axis deltas.
  const wd = e.wheelDeltaY;
  return wd !== undefined && wd !== 0 && wd % 120 === 0 && e.deltaX === 0;
}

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

/**
 * Pick which scroller an animated wheel event drives, honoring gesture
 * latching. Pure — DOM access is injected via `pick` (scroller under a node)
 * and `canScroll` (can a scroller still move in `dir`) — so it's testable
 * without layout. On a new gesture it latches under the cursor; while
 * continuing it stays latched, chaining outward only once the latched scroller
 * is spent.
 */
export function decideScroller(
  target: EventTarget | null,
  dir: number,
  newGesture: boolean,
  latch: Latch,
  pick: (start: EventTarget | null, dir: number) => HTMLElement | null,
  canScroll: (el: HTMLElement | null, dir: number) => boolean,
): { el: HTMLElement | null; set: boolean } {
  if (!newGesture && latch.set) {
    let el = latch.el;
    // Latched scroller is exhausted → chain to the next one outward (the page).
    if (!canScroll(el, dir)) el = pick(el ? el.parentElement : null, dir);
    return { el, set: true };
  }
  return { el: pick(target, dir), set: true };
}

/** Install the shim on `window`; returns a disposer that removes it. */
export function installSmoothWheel(): () => void {
  if (!needsSmoothWheel(navigator.userAgent)) return () => {};

  const anims = new WeakMap<Element | Window, Anim>();
  const doc = document.documentElement;
  const latch: Latch = { el: null, set: false };
  let lastWheel = 0;
  let animateGesture = false; // is the current gesture a mouse wheel we ease?

  // Can `el` (null = page/window) still scroll in `dir`? Used to chain a spent
  // latched scroller onto the next one, and to bail when nothing can move.
  const canScroll = (el: HTMLElement | null, dir: number): boolean => {
    const maxTop = el ? el.scrollHeight - el.clientHeight : doc.scrollHeight - window.innerHeight;
    const cur = el ? el.scrollTop : window.scrollY;
    return dir < 0 ? cur > 0 : cur < maxTop;
  };

  const onWheel = (e: WheelEvent) => {
    // ctrl+wheel is a zoom gesture, and pure-horizontal wheels aren't ours;
    // nor is a wheel an element already handled (e.g. the dasha list's).
    if (e.ctrlKey || e.deltaY === 0 || e.defaultPrevented) return;

    const now = performance.now();
    const newGesture = now - lastWheel >= GESTURE_GAP_MS;
    lastWheel = now;
    // Classify the device once, at the gesture's first event, and hold it — so
    // a fast trackpad flick can't flip mid-gesture and get hijacked.
    if (newGesture) {
      animateGesture = isMouseWheel(e as unknown as WheelLike);
      latch.set = false; // start a fresh scroller latch for this gesture
    }
    // Trackpad (or anything we're unsure about) → leave it fully native.
    if (!animateGesture) return;

    const dir = Math.sign(e.deltaY);
    const decided = decideScroller(e.target, dir, newGesture, latch, scrollableAncestor, canScroll);
    latch.el = decided.el;
    latch.set = decided.set;
    const el = decided.el;

    const key: Element | Window = el ?? window;
    const maxTop = el ? el.scrollHeight - el.clientHeight : doc.scrollHeight - window.innerHeight;
    const cur = el ? el.scrollTop : window.scrollY;
    // Nothing to do if the chosen scroller (page included) can't move.
    if ((dir < 0 && cur <= 0) || (dir > 0 && cur >= maxTop)) return;

    e.preventDefault();
    const delta = e.deltaMode === 1 ? e.deltaY * LINE_PX : e.deltaY;
    const prev = anims.get(key);
    if (prev) cancelAnimationFrame(prev.raf);
    const target = Math.max(0, Math.min(maxTop, (prev ? prev.target : cur) + delta));

    const step = () => {
      const nowTop = el ? el.scrollTop : window.scrollY;
      const diff = target - nowTop;
      if (Math.abs(diff) < 0.5) {
        if (el) el.scrollTop = target;
        else window.scrollTo(0, target);
        anims.delete(key);
        return;
      }
      const next = nowTop + diff * EASE;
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
