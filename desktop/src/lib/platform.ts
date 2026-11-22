/** True in the Windows build (WebView2). */
export const IS_WINDOWS = /Win/i.test(navigator.platform);

/** Spacing of the stacked planet rows in a chart house. Windows fonts render
 * taller than macOS's, so the rows there need more room to breathe. */
export const CHART_ROW_SPACING = IS_WINDOWS ? 1.2 : 1;
