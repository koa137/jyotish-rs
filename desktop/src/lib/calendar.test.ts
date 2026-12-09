import { describe, expect, it } from "vitest";
import { convertDate, dateOf, dayNumber, inCalendar, pickerCanShow } from "./calendar";

describe("calendar", () => {
  it("lines the Julian and Gregorian calendars up", () => {
    expect(convertDate("Julian", "Gregorian", 1582, 10, 5)).toEqual([1582, 10, 15]);
    expect(convertDate("Julian", "Gregorian", 1500, 1, 1)).toEqual([1500, 1, 10]);
    expect(convertDate("Gregorian", "Julian", 1500, 1, 10)).toEqual([1500, 1, 1]);
    expect(convertDate("Julian", "Gregorian", 1752, 9, 3)).toEqual([1752, 9, 14]);
    expect(dayNumber("Gregorian", 2000, 1, 1)).toBe(2451545);
    expect(dateOf("Gregorian", 2451545)).toEqual([2000, 1, 1]);
  });
  it("refuses a date its calendar doesn't have", () => {
    expect(convertDate("Julian", "Gregorian", 1500, 2, 29)).toEqual([1500, 3, 10]);
    expect(convertDate("Gregorian", "Julian", 1500, 2, 29)).toBeNull();
    expect(convertDate("Julian", "Gregorian", 1500, 4, 31)).toBeNull();
  });
  it("round-trips ancient and negative years", () => {
    for (const [y, m, d] of [
      [1, 1, 1],
      [0, 3, 1],
      [-500, 6, 15],
    ])
      for (const cal of ["Julian", "Gregorian"] as const)
        expect(dateOf(cal, dayNumber(cal, y, m, d))).toEqual([y, m, d]);
  });
});

describe("inCalendar", () => {
  it("writes a Gregorian date in the chart's calendar", () => {
    expect(inCalendar("2026-12-08", "Julian")).toBe("2026-11-25");
    expect(inCalendar("2026-12-08", "Gregorian")).toBe("2026-12-08");
    expect(inCalendar("not a date", "Julian")).toBe("not a date");
  });
});

describe("pickerCanShow", () => {
  it("only a padded, real Gregorian date can go in the browser's date picker", () => {
    expect(pickerCanShow("2026-12-08")).toBe(true);
    expect(pickerCanShow("1500-02-29")).toBe(false); // Julian-only day
    expect(pickerCanShow("1500-1-5")).toBe(false); // unpadded
    expect(pickerCanShow("")).toBe(true); // empty is fine
  });
});
