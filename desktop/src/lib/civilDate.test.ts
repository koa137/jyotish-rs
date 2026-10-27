import { describe, expect, it } from "vitest";
import { parseCivilDate } from "./civilDate";

describe("proleptic Gregorian birth dates", () => {
  it("uses astronomical year numbering for BCE dates", () => {
    expect(parseCivilDate("0000-01-01")).toEqual({ year: 0, month: 1, day: 1 });
    expect(parseCivilDate("-0043-03-15")).toEqual({ year: -43, month: 3, day: 15 });
    expect(parseCivilDate("2000-01-01")).toEqual({ year: 2000, month: 1, day: 1 });
  });
  it("rejects invalid days and respects Gregorian leap years across BCE", () => {
    expect(parseCivilDate("0000-02-29")).not.toBeNull();
    expect(parseCivilDate("-0100-02-29")).toBeNull();
    expect(parseCivilDate("1900-02-29")).toBeNull();
    expect(parseCivilDate("2020-02-30")).toBeNull();
    expect(parseCivilDate("not a date")).toBeNull();
  });
});
