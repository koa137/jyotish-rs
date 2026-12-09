import { describe, expect, it } from "vitest";
import { fmtLongitude, nodeLabel, nodeWire } from "./node";

describe("nodeWire", () => {
  it("passes Mean and True through and encodes Custom with its blend", () => {
    expect(nodeWire("Mean", 620)).toBe("Mean");
    expect(nodeWire("True", 620)).toBe("True");
    expect(nodeWire("Custom", 620)).toBe("Custom:620");
    expect(nodeWire("Custom", 1200)).toBe("Custom:1000");
    expect(nodeWire("Custom", 62.4)).toBe("Custom:62");
  });
});

describe("fmtLongitude", () => {
  it("formats sign and degree like the charts, wrapping below 0°", () => {
    expect(fmtLongitude(89.21)).toBe("Gem 29°12'");
    expect(fmtLongitude(270.68)).toBe("Cap 0°40'");
    expect(fmtLongitude(-0.5)).toBe("Pis 29°30'");
  });
});

describe("nodeLabel", () => {
  it("shows a wire node name for people", () => {
    expect(nodeLabel("Mean")).toBe("Mean");
    expect(nodeLabel("True")).toBe("True");
    expect(nodeLabel("Custom:620")).toBe("Custom 62.0%");
  });
});
