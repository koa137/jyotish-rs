import { describe, it, expect } from "vitest";
import { deityFor, DEITY_VARGAS } from "./deities";

// Longitude helper: sign 0=Aries … 11=Pisces, plus degrees within the sign.
const lon = (sign: number, deg: number, min = 0) => sign * 30 + deg + min / 60;

describe("deityFor", () => {
  it("returns null for a varga with no deity scheme", () => {
    expect(deityFor("D9", lon(0, 5))).toBeNull();
    expect(deityFor("D1", lon(0, 5))).toBeNull();
  });

  it("D60: odd sign counts forward, even sign reversed (verified vs reference)", () => {
    // Aries (odd) 0–0°30' → 1st shashtiamsa = Ghora.
    expect(deityFor("D60", lon(0, 0, 15))?.name).toBe("Ghora");
    // Taurus (even) 0–0°30' → reversed list's 1st = Indurekha.
    expect(deityFor("D60", lon(1, 0, 15))?.name).toBe("Indurekha");
  });

  it("D2 Hora: odd sign's first half is the Sun's hora (Vishnu)", () => {
    expect(deityFor("D2", lon(0, 5))?.name).toBe("Vishnu"); // Aries 0–15°
    expect(deityFor("D2", lon(0, 20))?.name).toBe("Lakshmi"); // Aries 15–30°
    expect(deityFor("D2", lon(1, 5))?.name).toBe("Lakshmi"); // Taurus 0–15° (even → Moon)
  });

  it("D10: odd sign starts at Indra, even sign at Ananta", () => {
    expect(deityFor("D10", lon(0, 1))?.name).toBe("Indra");
    expect(deityFor("D10", lon(1, 1))?.name).toBe("Ananta");
  });

  it("D27 maps each part to a nakshatra in order", () => {
    const d = deityFor("D27", lon(0, 0, 30));
    expect(d?.name).toBe("Ashwini Kumar");
    expect(d?.meta).toContain("Ashwini");
  });

  it("D30 uses the unequal planetary bands", () => {
    // Aries (odd) 0–5° → Mars band → Agni (Fire).
    expect(deityFor("D30", lon(0, 3))?.name).toBe("Agni");
    // Taurus (even) 0–5° → Venus band → Varuna (Water).
    expect(deityFor("D30", lon(1, 3))?.name).toBe("Varuna");
  });

  it("every listed deity-varga resolves to a deity", () => {
    for (const v of DEITY_VARGAS) {
      expect(deityFor(v.code, lon(2, 12, 40)), v.code).not.toBeNull();
    }
  });
});
