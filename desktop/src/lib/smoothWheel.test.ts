import { describe, expect, it, vi } from "vitest";
import { decideScroller, isMouseWheel, needsSmoothWheel } from "./smoothWheel";

// Minimal stand-in for an HTMLElement — only the fields the latch logic touches.
const elem = (parent: HTMLElement | null = null) =>
  ({ parentElement: parent }) as unknown as HTMLElement;

it("only installs the WKWebView workaround on macOS", () => {
  expect(needsSmoothWheel("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)")).toBe(true);
  expect(needsSmoothWheel("Mozilla/5.0 (Windows NT 10.0; Win64; x64)")).toBe(false);
});

describe("isMouseWheel (device classification)", () => {
  it("treats line/page delta modes as a wheel", () => {
    expect(isMouseWheel({ deltaMode: 1, deltaX: 0, wheelDeltaY: 0 })).toBe(true);
    expect(isMouseWheel({ deltaMode: 2, deltaX: 0 })).toBe(true);
  });

  it("treats a clean 120-multiple notch with no deltaX as a wheel", () => {
    expect(isMouseWheel({ deltaMode: 0, deltaX: 0, wheelDeltaY: 120 })).toBe(true);
    expect(isMouseWheel({ deltaMode: 0, deltaX: 0, wheelDeltaY: -240 })).toBe(true);
  });

  it("treats trackpad-style pixel deltas as NOT a wheel (so they stay native)", () => {
    // Continuous / non-120 wheelDeltaY — the hallmark of a trackpad.
    expect(isMouseWheel({ deltaMode: 0, deltaX: 0, wheelDeltaY: 37 })).toBe(false);
    // A big, fast flick (large delta) must still read as trackpad, not wheel.
    expect(isMouseWheel({ deltaMode: 0, deltaX: 0, wheelDeltaY: 900 - 1 })).toBe(false);
    // Two-axis motion is a trackpad even when vertically a 120-multiple.
    expect(isMouseWheel({ deltaMode: 0, deltaX: 4, wheelDeltaY: 120 })).toBe(false);
    // Missing wheelDeltaY → don't assume wheel; leave it native.
    expect(isMouseWheel({ deltaMode: 0, deltaX: 0 })).toBe(false);
  });
});

describe("decideScroller (gesture latching)", () => {
  it("picks a scroller from the cursor on a new gesture", () => {
    const card = elem();
    const pick = vi.fn(() => card);
    const canScroll = vi.fn(() => true);

    const { el, set } = decideScroller(card, 1, true, { el: null, set: false }, pick, canScroll);

    expect(el).toBe(card);
    expect(set).toBe(true);
    expect(pick).toHaveBeenCalledTimes(1); // fresh pick
  });

  it("keeps the latched scroller mid-gesture without re-picking from the cursor", () => {
    const someCard = elem();
    const pick = vi.fn(() => someCard); // cursor now happens to be over a card
    const canScroll = vi.fn(() => true); // page can still move

    // Gesture started on the page (el: null); a later event must stay on the page.
    const { el } = decideScroller(someCard, 1, false, { el: null, set: true }, pick, canScroll);

    expect(el).toBe(null); // stayed on the page — no mid-scroll capture
    expect(pick).not.toHaveBeenCalled();
  });

  it("re-picks under the cursor when a new gesture starts", () => {
    const card = elem();
    const pick = vi.fn(() => card);
    const canScroll = vi.fn(() => true);

    // newGesture=true even though a previous latch exists → fresh pick.
    const { el } = decideScroller(card, 1, true, { el: null, set: true }, pick, canScroll);

    expect(el).toBe(card);
    expect(pick).toHaveBeenCalledTimes(1);
  });

  it("chains outward when the latched scroller is exhausted mid-gesture", () => {
    const parent = elem();
    const card = elem(parent);
    const pick = vi.fn((start: EventTarget | null) => (start === parent ? null : card));
    const canScroll = vi.fn(() => false); // latched card is at its edge

    const { el, set } = decideScroller(card, 1, false, { el: card, set: true }, pick, canScroll);

    expect(pick).toHaveBeenCalledWith(parent, 1); // chained from the card's parent
    expect(el).toBe(null); // fell through to the page
    expect(set).toBe(true);
  });

  it("does not re-pick while the latched scroller still has room", () => {
    const card = elem();
    const pick = vi.fn(() => card);
    const canScroll = vi.fn(() => true);

    const { el } = decideScroller(card, 1, false, { el: card, set: true }, pick, canScroll);

    expect(el).toBe(card);
    expect(pick).not.toHaveBeenCalled();
  });
});
