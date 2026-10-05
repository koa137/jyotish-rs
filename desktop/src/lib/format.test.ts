import { describe, it, expect } from "vitest";
import { dms, zodiacLine, zodiacSettingLabel } from "./format";

describe("dms", () => {
  it("formats degrees as d°m'", () => {
    expect(dms(18.5)).toContain("18");
  });
});

describe("zodiacLine", () => {
  it("names a sidereal ayanamsa with its value", () => {
    expect(zodiacLine({ ayanamsaName: "Lahiri (Chitrapaksha)", ayanamsa: 23.85 })).toBe(
      "Sidereal · Lahiri (Chitrapaksha) 23.8500°",
    );
  });
  it("shows plain tropical without a value", () => {
    expect(zodiacLine({ ayanamsaName: "Tropical", ayanamsa: 0, nakshatraAyanamsaName: null })).toBe("Tropical");
  });
  it("names the nakshatra frame when it differs from the signs'", () => {
    expect(
      zodiacLine({
        ayanamsaName: "Tropical",
        ayanamsa: 0,
        nakshatraAyanamsaName: "True Chitra Paksha",
        nakshatraAyanamsa: 23.8463,
      }),
    ).toBe("Tropical · nakshatras: True Chitra Paksha 23.8463°");
  });
});

describe("zodiacSettingLabel", () => {
  it("labels the menu's zodiac choices", () => {
    expect(zodiacSettingLabel("Lahiri")).toBe("Lahiri ayanamsa");
    expect(zodiacSettingLabel("Tropical")).toBe("Tropical zodiac");
    expect(zodiacSettingLabel("TropicalSpica")).toBe("Tropical zodiac, Spica nakshatras");
  });
});
