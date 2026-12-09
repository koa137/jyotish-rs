import { describe, it, expect } from "vitest";
import { ageSpan, dms, dmsParts, fromDms, zodiacLine, zodiacSettingLabel } from "./format";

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

describe("ageSpan", () => {
  const birth = 2451545; // any birth moment
  const at = (years: number) => birth + years * 365.2425;
  it("gives the whole-year ages at the start and end", () => {
    expect(ageSpan(birth, at(23.4), at(39.4))).toBe("23–39");
  });
  it("collapses a period inside one year of life", () => {
    expect(ageSpan(birth, at(23.1), at(23.8))).toBe("23");
  });
  it("counts a period that began before birth from 0", () => {
    expect(ageSpan(birth, at(-4.2), at(6.5))).toBe("0–6");
  });
});

describe("dmsParts", () => {
  it("keeps S/W at exactly 0° (fromDms gives -0) so the hemisphere doesn't flip while typing", () => {
    expect(dmsParts(fromDms(0, 0, 0, "W"), "lon").hemi).toBe("W");
    expect(dmsParts(fromDms(0, 0, 0, "S"), "lat").hemi).toBe("S");
    expect(dmsParts(0, "lon").hemi).toBe("E");
    expect(dmsParts(-0.1278, "lon")).toEqual({ deg: 0, min: 7, sec: 40, hemi: "W" });
  });
});
