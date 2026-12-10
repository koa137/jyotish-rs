import { describe, expect, it } from "vitest";
import { parsePrashnaPlace, prashnaMoment } from "./prashna";

describe("prashnaMoment", () => {
  it("stamps the name and keeps the seconds", () => {
    expect(prashnaMoment({ date: "2026-12-09", time: "18:42", seconds: "07" })).toEqual({
      name: "Prashna 2026-12-09 18:42",
      date: "2026-12-09",
      time: "18:42:07",
    });
  });
});

describe("parsePrashnaPlace", () => {
  it("accepts a saved place", () => {
    const p = { place: "Swindon, England", latitude: 51.56, longitude: -1.78, timezone: "Europe/London" };
    expect(parsePrashnaPlace(p)).toEqual(p);
  });
  it("rejects anything malformed", () => {
    expect(parsePrashnaPlace(undefined)).toBeNull();
    expect(parsePrashnaPlace({ place: "X", latitude: "51", longitude: 0, timezone: "UTC" })).toBeNull();
    expect(parsePrashnaPlace({ place: "X", latitude: 95, longitude: 0, timezone: "UTC" })).toBeNull();
    expect(parsePrashnaPlace({ place: "X", latitude: 0, longitude: 0, timezone: "" })).toBeNull();
  });
});
