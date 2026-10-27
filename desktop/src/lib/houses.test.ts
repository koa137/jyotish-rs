import { expect, it } from "vitest";
import { houseFromCusps } from "./houses";

it("places longitudes in unequal cusp intervals across 0 degrees", () => {
  const cusps = [350, 18, 52, 81, 112, 141, 170, 198, 232, 261, 292, 321];
  expect(houseFromCusps(350, cusps)).toBe(0);
  expect(houseFromCusps(0, cusps)).toBe(0);
  expect(houseFromCusps(17.999, cusps)).toBe(0);
  expect(houseFromCusps(18, cusps)).toBe(1);
  expect(houseFromCusps(349.999, cusps)).toBe(11);
  expect(() => houseFromCusps(1, [])).toThrow();
  expect(() => houseFromCusps(45, [0,330,300,270,240,210,180,150,120,90,60,30])).toThrow();
});
