import { describe, expect, it } from "vitest";
import { latestOnly } from "./latest";

describe("latestOnly", () => {
  it("only the newest request's reply counts", () => {
    const next = latestOnly();
    const a = next();
    const b = next();
    expect(a()).toBe(false);
    expect(b()).toBe(true);
  });
  it("cancel() makes every earlier request stale", () => {
    const next = latestOnly();
    const a = next();
    next.cancel();
    expect(a()).toBe(false);
  });
});
