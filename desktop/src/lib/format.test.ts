import { describe, it, expect } from "vitest";
import { dms } from "./format";

describe("dms", () => {
  it("formats degrees as d°m'", () => {
    expect(dms(18.5)).toContain("18");
  });
});
