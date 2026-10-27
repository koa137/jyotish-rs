// @vitest-environment jsdom
import { it, expect, beforeAll } from "vitest";
import { createComponent } from "solid-js";
import { render } from "solid-js/web";
import { VedicChart } from "./vedic-chart.js";

beforeAll(() => {
  HTMLCanvasElement.prototype.getContext = (() => ({ measureText: (s: string) => ({ width: s.length * 7 }) })) as unknown as typeof HTMLCanvasElement.prototype.getContext;
});

it.each(["north", "south"] as const)("%s chart places a planet by cusps but retains its true sign and degree", (style) => {
  const planets = { Sun: 25, Moon: 40, Mars: 70, Mercury: 100, Jupiter: 130, Venus: 160, Saturn: 190, Rahu: 220, Ketu: 40 };
  const cusps = [10, 20, 50, 80, 110, 140, 170, 200, 230, 260, 290, 320];
  const one = document.createElement("div"), two = document.createElement("div");
  const dispose1 = render(() => createComponent(VedicChart, { planets, ascendant: 10, style, planetDisplayMode: "names", allowKetuOverride: true }), one);
  const dispose2 = render(() => createComponent(VedicChart, { planets, ascendant: 10, style, planetDisplayMode: "names", allowKetuOverride: true, houseCusps: cusps }), two);
  const sun1 = one.querySelector(".planet-sun")!, sun2 = two.querySelector(".planet-sun")!;
  expect(sun1).not.toBeNull(); expect(sun2).not.toBeNull();
  expect([sun1.getAttribute("x"), sun1.getAttribute("y")]).not.toEqual([sun2.getAttribute("x"), sun2.getAttribute("y")]);
  expect(sun2.textContent).toContain("Ari");
  expect(sun2.textContent).toContain("25°00");
  dispose1(); dispose2();
});
