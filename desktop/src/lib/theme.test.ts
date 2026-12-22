import { describe, it, expect } from "vitest";
import { APP_THEMES, appThemeOf, chartThemeFor, chartThemeOf, isDarkTheme } from "./theme";

describe("app themes", () => {
  it("Match Theme gives each app theme its own chart palette", () => {
    expect(chartThemeFor("match", "system")).toBe("light");
    expect(chartThemeFor("match", "parchment")).toBe("parchment");
    expect(chartThemeFor("match", "midnight")).toBe("midnight");
  });

  it("a specific chart theme overrides the match", () => {
    expect(chartThemeFor("ink", "parchment")).toBe("ink");
    expect(chartThemeFor("light", "midnight")).toBe("light");
  });

  it("unknown or missing saved values fall back to the defaults", () => {
    expect(appThemeOf(undefined)).toBe("system");
    expect(appThemeOf("neon")).toBe("system");
    expect(appThemeOf("midnight")).toBe("midnight");
    expect(chartThemeOf(undefined)).toBe("match");
    expect(chartThemeOf("bogus")).toBe("match");
    expect(chartThemeOf("cosmic")).toBe("cosmic");
  });

  it("every theme has a chart palette of its own name, and a light or dark title bar", () => {
    expect(APP_THEMES).toEqual(["system", "parchment", "midnight", "saffron", "lotus", "tulsi", "eclipse"]);
    for (const theme of ["saffron", "lotus", "tulsi", "eclipse"] as const) {
      expect(chartThemeFor("match", theme)).toBe(theme);
      expect(chartThemeOf(theme)).toBe(theme);
    }
    expect(["midnight", "tulsi", "eclipse"].every((t) => isDarkTheme(t))).toBe(true);
    expect(["parchment", "saffron", "lotus"].some((t) => isDarkTheme(t))).toBe(false);
    expect(isDarkTheme("system")).toBeNull();
  });
});
