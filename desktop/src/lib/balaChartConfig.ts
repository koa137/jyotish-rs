import type { ChartConfiguration, ChartType, Plugin } from "chart.js";
import type { BalaChartData } from "./shadbalaChart";

// Categorical slots, stepped per mode (validated against the panel surfaces:
// #ffffff light, #1c1c22 dark).
const SERIES_LIGHT = ["#257de0", "#f47230", "#00b894", "#f2a600", "#ee7fac", "#008a17"];
const SERIES_DARK = ["#338ced", "#e76624", "#00a888", "#d28e05", "#e24d8b", "#0aac23"];

export interface BalaTheme {
  series: string[];
  panel: string;
  fg: string;
  muted: string;
  line: string;
}
const dark = () => matchMedia("(prefers-color-scheme: dark)").matches;
export const readBalaTheme = (): BalaTheme => {
  const css = getComputedStyle(document.documentElement);
  const v = (name: string) => css.getPropertyValue(name).trim();
  return {
    series: dark() ? SERIES_DARK : SERIES_LIGHT,
    panel: v("--panel"),
    fg: v("--fg"),
    muted: v("--muted"),
    line: v("--line"),
  };
};
const fmt = (n: number) => (Math.abs(n) >= 10 ? n.toFixed(1) : n.toFixed(2));

/** Each column's total as a % of its required rupas, written just above the
 * higher of the bar's tip and its required tick. */
export const percentOfRequired = (d: BalaChartData, i: number): number | null => {
  const req = d.required?.[i];
  if (!req) return null;
  return (d.series.reduce((a, s) => a + s.values[i], 0) / req) * 100;
};
/** Options for {@link tipLabels}, carried in `options.plugins` so an update
 * (new chart, theme) reaches the plugin: Chart.js keeps a chart's plugin
 * objects from construction, so they must not close over the data. */
interface TipLabelOpts {
  data: BalaChartData | null;
  color: string;
}
declare module "chart.js" {
  interface PluginOptionsByType<TType extends ChartType> {
    balaTipLabels?: TipLabelOpts;
  }
}
const tipLabels: Plugin<"bar" | "line", TipLabelOpts> = {
  id: "balaTipLabels",
  afterDatasetsDraw(chart, _args, o) {
    const d = o.data;
    if (!d?.required) return;
    const { ctx, scales } = chart;
    ctx.save();
    ctx.fillStyle = o.color;
    ctx.font = `600 10.5px ${getComputedStyle(document.body).fontFamily}`;
    ctx.textAlign = "center";
    ctx.textBaseline = "bottom";
    d.labels.forEach((_, i) => {
      const pct = percentOfRequired(d, i);
      if (pct == null) return;
      // The positive stack's top (negative parts hang below zero).
      const top = d.series.reduce((a, s) => a + Math.max(0, s.values[i]), 0);
      const y = scales.y.getPixelForValue(Math.max(top, d.required![i]));
      ctx.fillText(`${Math.round(pct)}%`, scales.x.getPixelForValue(i), y - 5);
    });
    ctx.restore();
  },
};

export function balaChartConfig(d: BalaChartData, t: BalaTheme): ChartConfiguration<"bar" | "line"> {
  const datasets: ChartConfiguration<"bar" | "line">["data"]["datasets"] = d.series.map((s, i) => ({
    type: "bar" as const,
    label: s.label,
    data: s.values,
    backgroundColor: t.series[i],
    // A hairline of the surface between neighbouring segments/bars.
    borderColor: t.panel,
    borderWidth: d.stacked ? { top: 1, bottom: 1 } : 0,
    borderRadius: d.stacked ? 0 : 3,
    maxBarThickness: 34,
    stack: d.stacked ? "bala" : undefined,
    order: 1,
  }));
  if (d.required)
    datasets.push({
      type: "line" as const,
      label: "Required",
      data: d.required,
      showLine: false,
      pointStyle: "line",
      pointRadius: 18,
      pointHoverRadius: 18,
      pointBorderWidth: 3,
      pointHoverBorderWidth: 3,
      borderColor: t.fg,
      backgroundColor: t.fg,
      stack: "required",
      order: 0,
    });
  return {
    type: "bar",
    plugins: [tipLabels],
    data: { labels: d.labels, datasets },
    options: {
      responsive: true,
      maintainAspectRatio: false,
      animation: { duration: 250 },
      interaction: { mode: "index", intersect: false },
      font: { family: getComputedStyle(document.body).fontFamily, size: 11 },
      scales: {
        x: { stacked: d.stacked, grid: { display: false }, ticks: { color: t.muted }, border: { color: t.line } },
        y: {
          // Headroom for the % labels over the tallest bar.
          grace: d.required ? "10%" : 0,
          stacked: d.stacked,
          grid: { color: t.line },
          border: { display: false },
          ticks: { color: t.muted },
          title: { display: true, text: d.unit, color: t.muted },
        },
      },
      plugins: {
        // Read at draw time (see TipLabelOpts).
        balaTipLabels: { data: d, color: t.fg },
        legend: {
          position: "bottom",
          labels: { color: t.fg, boxWidth: 10, boxHeight: 10, usePointStyle: true, padding: 10 },
        },
        tooltip: {
          callbacks: {
            label: (c) => ` ${c.dataset.label}: ${fmt(c.parsed.y ?? 0)}`,
            // Stacked: the column's total (and how it compares with the requirement).
            footer: (items) => {
              if (!d.stacked || !items.length) return "";
              const i = items[0].dataIndex;
              const total = d.series.reduce((a, s) => a + s.values[i], 0);
              const req = d.required?.[i];
              return req
                ? `Total: ${fmt(total)} ${d.unit} (${Math.round((total / req) * 100)}% of required)`
                : `Total: ${fmt(total)} ${d.unit}`;
            },
          },
        },
      },
    },
  };
}
