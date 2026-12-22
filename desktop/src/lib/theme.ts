// App themes (View → Theme) and how they pick the charts' palette.

/** The whole-app colour themes. "system" follows the OS light/dark setting. */
export type AppTheme = "system" | "parchment" | "midnight";
export const APP_THEMES: AppTheme[] = ["system", "parchment", "midnight"];

/** Chart palettes (View → Chart Theme); "match" follows the app theme. */
export const CHART_THEMES = ["match", "light", "dark", "midnight", "ink", "cosmic", "parchment"];

/** Each app theme's own chart palette, used while Chart Theme is "match". */
const MATCHING_CHART: Record<AppTheme, string> = {
  system: "light",
  parchment: "parchment",
  midnight: "midnight",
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
