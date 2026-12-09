import { describe, it, expect } from "vitest";
import { shiftBirthTime, formatOffset } from "./rectify";

describe("shiftBirthTime", () => {
  it("shifts within the day and always returns seconds", () => {
    expect(shiftBirthTime("1990-03-15", "14:30", 75)).toEqual({ date: "1990-03-15", time: "14:31:15" });
    expect(shiftBirthTime("1990-03-15", "14:30:10", -20)).toEqual({ date: "1990-03-15", time: "14:29:50" });
  });
  it("rolls over midnight, month and year ends", () => {
    expect(shiftBirthTime("1999-12-31", "23:59:30", 45)).toEqual({ date: "2000-01-01", time: "00:00:15" });
    expect(shiftBirthTime("2000-03-01", "00:00:00", -1)).toEqual({ date: "2000-02-29", time: "23:59:59" });
  });
  it("keeps two-digit years literal", () => {
    expect(shiftBirthTime("0050-06-01", "12:00:00", 60)).toEqual({ date: "0050-06-01", time: "12:01:00" });
  });
  it("is the identity at zero and null for junk", () => {
    expect(shiftBirthTime("2002-02-11", "19:34:00", 0)).toEqual({ date: "2002-02-11", time: "19:34:00" });
    expect(shiftBirthTime("", "19:34", 10)).toBeNull();
  });
});

describe("formatOffset", () => {
  it("formats signed offsets compactly", () => {
    expect(formatOffset(0)).toBe("±0s");
    expect(formatOffset(45)).toBe("+45s");
    expect(formatOffset(-90)).toBe("−1m 30s");
    expect(formatOffset(120)).toBe("+2m");
    expect(formatOffset(7500)).toBe("+2h 05m");
  });
});

describe("shiftBirthTime in the Julian calendar", () => {
  it("rolls over on the chart's own calendar (1500 is a Julian leap year)", () => {
    expect(shiftBirthTime("1500-02-28", "23:59:59", 1, "Julian")).toEqual({ date: "1500-02-29", time: "00:00:00" });
    expect(shiftBirthTime("1500-02-28", "23:59:59", 1, "Gregorian")).toEqual({ date: "1500-03-01", time: "00:00:00" });
    expect(shiftBirthTime("1500-02-29", "00:00:00", -1, "Julian")).toEqual({ date: "1500-02-28", time: "23:59:59" });
  });
  it("refuses a date the calendar doesn't have", () => {
    expect(shiftBirthTime("1500-02-29", "12:00", 1, "Gregorian")).toBeNull();
  });
});
