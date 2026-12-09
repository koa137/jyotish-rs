import { describe, it, expect } from "vitest";
import {
  ageSpan,
  dms,
  dmsParts,
  fmtDate,
  fmtWeekday,
  fromDms,
  zodiacLine,
  zodiacSettingLabel,
  zonedYmd,
} from "./format";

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

describe("dates in the chart's time zone", () => {
  // 2000-01-01 20:00 UT: already 2 January in India, still 1 January in UTC
  // and New York.
  const jd = 2451545.0 + 8 / 24;
  it("uses an IANA zone", () => {
    expect(zonedYmd(jd, "Asia/Kolkata")).toEqual({ year: 2000, month: 1, day: 2 });
    expect(zonedYmd(jd, "America/New_York")).toEqual({ year: 2000, month: 1, day: 1 });
  });
  it("uses a fixed UTC offset, either side", () => {
    expect(zonedYmd(jd, "+05:30")).toEqual({ year: 2000, month: 1, day: 2 });
    // 02:00 UT on 1 January is 22:30 on 31 December at -03:30.
    expect(zonedYmd(2451545.0 - 10 / 24, "-03:30")).toEqual({ year: 1999, month: 12, day: 31 });
  });
  it("reads every offset form the backend accepts (UTC-6, -6, GMT+5:30, 5:30)", () => {
    expect(zonedYmd(jd, "GMT+5:30")).toEqual({ year: 2000, month: 1, day: 2 });
    expect(zonedYmd(jd, "5:30")).toEqual({ year: 2000, month: 1, day: 2 });
    expect(zonedYmd(2451545.0 - 10 / 24, "UTC-6")).toEqual({ year: 1999, month: 12, day: 31 });
    expect(zonedYmd(2451545.0 - 10 / 24, "-6")).toEqual({ year: 1999, month: 12, day: 31 });
    expect(zonedYmd(jd, "UTC")).toEqual({ year: 2000, month: 1, day: 1 });
  });
  it("falls back to UTC for an unknown zone rather than throwing", () => {
    expect(zonedYmd(jd, "Nowhere/Atlantis")).toEqual({ year: 2000, month: 1, day: 1 });
  });
  it("fmtDate shows the zoned day whatever the computer's own zone", () => {
    expect(fmtDate(jd, "Asia/Kolkata")).toMatch(/\b2\b/);
    expect(fmtDate(jd, "America/New_York")).toMatch(/\b1\b/);
  });
});

describe("fmtDate in a Julian chart", () => {
  it("shows the Julian calendar date, including Julian-only leap days", () => {
    // JDN 2268933 (noon UT) is 1 Jan 1500 Julian = 10 Jan 1500 Gregorian.
    const jd = 2268933.0;
    expect(zonedYmd(jd, "+00:00", "Julian")).toEqual({ year: 1500, month: 1, day: 1 });
    expect(zonedYmd(jd, "+00:00")).toEqual({ year: 1500, month: 1, day: 10 });
    // 29 Feb 1500 (Julian) = 10 Mar 1500 (Gregorian).
    const leap = 2268933.0 + 59;
    expect(zonedYmd(leap, "+00:00", "Julian")).toEqual({ year: 1500, month: 2, day: 29 });
    expect(fmtDate(leap, "+00:00", "Julian")).toMatch(/29/);
    expect(fmtDate(leap, "+00:00", "Julian")).toMatch(/1500/);
  });
});

describe("fmtDate in locales whose own calendar isn't Gregorian", () => {
  it("always lays out the Gregorian/Julian day and month, with the real year", () => {
    const jd = 2451614.0; // 10 Mar 2000 (Gregorian), noon UT
    for (const locale of ["fa-IR", "th-TH", "ar-SA", "ja-JP-u-ca-japanese"]) {
      const s = fmtDate(jd, "+00:00", "Gregorian", locale);
      expect(s, locale).not.toMatch(/1378|2543|1420|平成|اسفند|ذو/);
      const digits = s
        .replace(/[٠-٩]/g, (c) => String("٠١٢٣٤٥٦٧٨٩".indexOf(c)))
        .replace(/[۰-۹]/g, (c) => String("۰۱۲۳۴۵۶۷۸۹".indexOf(c)));
      expect(digits, locale).toMatch(/2000/);
      expect(digits, locale).toMatch(/\b10\b/);
    }
  });
});

describe("fmtWeekday", () => {
  it("is the weekday where the chart is, the same in either calendar", () => {
    // 2000-01-01 was a Saturday; 20:00 UT is already Sunday in India.
    const jd = 2451545.0 + 8 / 24;
    expect(fmtWeekday(jd, "+00:00", "en-US")).toBe("Sat");
    expect(fmtWeekday(jd, "Asia/Kolkata", "en-US")).toBe("Sun");
    // 4 Oct 1582 (Julian) was a Thursday.
    const jd1582 = 2299159.5 + 0.5;
    expect(fmtWeekday(jd1582, "+00:00", "en-US")).toBe("Thu");
  });
});
