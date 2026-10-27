import type { Component } from "solid-js";
import type { VedicChartProps } from "vedic-astrology-chart-solid";
/** Local MIT-licensed 1.2.3 renderer with custom cusp-based placement. */
export const VedicChart: Component<VedicChartProps & { houseCusps?: number[] }>;
