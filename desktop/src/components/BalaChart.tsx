import { createEffect, createSignal, onSettled } from "solid-js";
import type { JSX } from "@solidjs/web";
import { BarController, BarElement, CategoryScale, Chart, Legend, LinearScale, Tooltip } from "chart.js";
import { balaChartConfig, readBalaTheme } from "../lib/balaChartConfig";
import type { BalaChartData } from "../lib/shadbalaChart";

Chart.register(BarController, BarElement, CategoryScale, LinearScale, Tooltip, Legend);

/** A Chart.js bar chart of one Shadbala-card tab, in the app's colours; it
 * follows light/dark mode and fills its parent. */
export function BalaChart(p: { data: BalaChartData }): JSX.Element {
  let canvas!: HTMLCanvasElement;
  let chart: Chart<"bar"> | undefined;
  const [theme, setTheme] = createSignal(readBalaTheme());
  onSettled(() => {
    const mq = matchMedia("(prefers-color-scheme: dark)");
    const onScheme = () => setTheme(readBalaTheme());
    mq.addEventListener("change", onScheme);
    // A theme change (View → Theme) also recolours the chart.
    const themeWatch = new MutationObserver(onScheme);
    themeWatch.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
    return () => {
      mq.removeEventListener("change", onScheme);
      themeWatch.disconnect();
      chart?.destroy();
      chart = undefined;
    };
  });
  createEffect(
    () => balaChartConfig(p.data, theme()),
    (cfg) => {
      if (!chart) chart = new Chart(canvas, cfg);
      else {
        chart.data = cfg.data;
        chart.options = cfg.options!;
        chart.update();
      }
    },
  );
  return (
    <div class="relative min-h-[180px] flex-1">
      <canvas ref={canvas} role="img" aria-label="Bar chart (switch to Table for the numbers)" />
    </div>
  );
}
