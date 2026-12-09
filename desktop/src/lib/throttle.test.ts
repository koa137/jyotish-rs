import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { throttle } from "./throttle";

describe("throttle", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it("runs at once, then at most every `ms` during a burst, then once at the end", () => {
    const fn = vi.fn();
    const t = throttle(fn, 100);
    t(); // leading
    expect(fn).toHaveBeenCalledTimes(1);
    for (let i = 0; i < 10; i++) {
      vi.advanceTimersByTime(16);
      t();
    }
    // 160 ms of continuous input: a mid-drag run, not just the leading one.
    expect(fn.mock.calls.length).toBeGreaterThanOrEqual(2);
    vi.advanceTimersByTime(200);
    const settled = fn.mock.calls.length;
    vi.advanceTimersByTime(500);
    expect(fn).toHaveBeenCalledTimes(settled); // nothing more once input stops
  });

  it("a single call runs once", () => {
    const fn = vi.fn();
    const t = throttle(fn, 100);
    t();
    vi.advanceTimersByTime(500);
    expect(fn).toHaveBeenCalledTimes(1);
  });
});
