import { describe, expect, it } from "vitest";
import { birthPayload, closeTab, parseOpenCharts, tabTitle, type BirthRecord } from "./chartTabs";

const rec: BirthRecord = {
  name: "Ann",
  place: "Swindon, England, UK",
  date: "1990-05-01",
  time: "23:59:30",
  timezone: "Europe/London",
  calendar: "Gregorian",
  latitude: 51.56,
  longitude: -1.78,
  category: null,
  roddenRating: "AA",
  sex: "Female",
  chartId: "abc",
};
const settings = { ayanamsa: "Lahiri", node: "Mean", varga_methods: {}, karaka_scheme: 8, calc: {} };

describe("birthPayload", () => {
  it("applies the rectification offset across midnight", () => {
    const p = birthPayload(rec, 45, settings);
    expect(p).toMatchObject({ year: 1990, month: 5, day: 2, hour: 0, minute: 0, second: 15, ayanamsa: "Lahiri" });
  });
  it("sends the sex only when it is recorded", () => {
    expect(birthPayload(rec, 0, settings)).toMatchObject({ sex: "Female" });
    expect(birthPayload({ ...rec, sex: null }, 0, settings)).not.toHaveProperty("sex");
  });
  it("rejects bad input with a message", () => {
    expect(birthPayload({ ...rec, date: "nope" }, 0, settings)).toEqual({
      error: "Please enter a valid date, time, and coordinates.",
    });
    expect(birthPayload({ ...rec, date: "3001-01-01" }, 0, settings)).toEqual({
      error: "Year must be between 1 and 3000.",
    });
  });
});

describe("tabTitle", () => {
  it("uses the name, else the town", () => {
    expect(tabTitle(rec)).toBe("Ann");
    expect(tabTitle({ ...rec, name: "  " })).toBe("Swindon");
    expect(tabTitle({ ...rec, name: "", place: "" })).toBe("Untitled");
  });
});

describe("closeTab", () => {
  const tabs = [{ id: "a" }, { id: "b" }, { id: "c" }];
  it("keeps the active tab when another closes", () => {
    expect(closeTab(tabs, "a", "b")).toEqual({ tabs: [{ id: "a" }, { id: "c" }], active: "a" });
  });
  it("moves to the right neighbour, or the left for the last tab", () => {
    expect(closeTab(tabs, "b", "b").active).toBe("c");
    expect(closeTab(tabs, "c", "c").active).toBe("b");
  });
  it("leaves nothing active after the last tab closes", () => {
    expect(closeTab([{ id: "a" }], "a", "a")).toEqual({ tabs: [], active: null });
  });
});

describe("parseOpenCharts", () => {
  it("round-trips records and drops malformed ones", () => {
    expect(parseOpenCharts([rec, { place: "x" }, null, 3])).toEqual([rec]);
    expect(parseOpenCharts("nope")).toEqual([]);
    // Charts saved before sex was recorded open with it unrecorded.
    expect(parseOpenCharts([{ ...rec, sex: undefined }])[0].sex).toBeNull();
  });
  it("defaults optional fields", () => {
    const { name: _n, category: _c, roddenRating: _r, chartId: _i, calendar: _k, ...bare } = rec;
    expect(parseOpenCharts([bare])[0]).toMatchObject({
      name: "",
      category: null,
      roddenRating: null,
      chartId: null,
      calendar: "Gregorian",
    });
  });
});
