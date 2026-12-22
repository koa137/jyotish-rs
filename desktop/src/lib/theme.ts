// App themes (View → Theme) and how they pick the charts' palette.

/** The whole-app colour themes. "system" follows the OS light/dark setting. */
export type AppTheme = "system" | "parchment" | "midnight" | "saffron" | "lotus" | "tulsi" | "eclipse";
export const APP_THEMES: AppTheme[] = ["system", "parchment", "midnight", "saffron", "lotus", "tulsi", "eclipse"];

/** Themes with dark colours (the rest are light; "system" follows the OS). */
const DARK_THEMES = ["midnight", "tulsi", "eclipse"];

/** Whether a theme is dark (true), light (false), or follows the OS (null). */
export function isDarkTheme(theme: string | undefined): boolean | null {
  if (!theme || theme === "system") return null;
  return DARK_THEMES.includes(theme);
}

/** Chart palettes (View → Chart Theme); "match" follows the app theme. */
export const CHART_THEMES = [
  "match",
  "light",
  "dark",
  "midnight",
  "ink",
  "cosmic",
  "parchment",
  "saffron",
  "lotus",
  "tulsi",
  "eclipse",
];

/** Each app theme's own chart palette, used while Chart Theme is "match". */
const MATCHING_CHART: Record<AppTheme, string> = {
  system: "light",
  parchment: "parchment",
  midnight: "midnight",
  saffron: "saffron",
  lotus: "lotus",
  tulsi: "tulsi",
  eclipse: "eclipse",
};

/** The chart palette to show for a Chart Theme setting under an app theme. */
export function chartThemeFor(chartTheme: string, app: AppTheme): string {
  return chartTheme === "match" ? MATCHING_CHART[app] : chartTheme;
}

/** A saved app theme, or the default for anything unknown. */
export function appThemeOf(saved: string | undefined): AppTheme {
  return APP_THEMES.includes(saved as AppTheme) ? (saved as AppTheme) : "system";
}

/** A saved Chart Theme setting, or "match" for anything unknown. */
export function chartThemeOf(saved: string | undefined): string {
  return saved && CHART_THEMES.includes(saved) ? saved : "match";
}
