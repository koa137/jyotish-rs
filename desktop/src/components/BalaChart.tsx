import { createEffect, createSignal, onSettled } from "solid-js";
import type { JSX } from "@solidjs/web";
import {
  BarController,
  BarElement,
  CategoryScale,
  Chart,
  Legend,
  LinearScale,
  LineController,
  LineElement,
  PointElement,
  Tooltip,
} from "chart.js";
import { balaChartConfig, readBalaTheme } from "../lib/balaChartConfig";
import type { BalaChartData } from "../lib/shadbalaChart";

Chart.register(
  BarController,
  BarElement,
  CategoryScale,
  LinearScale,
  LineController,
  LineElement,
  PointElement,
  Tooltip,
  Legend,
);

/** A Chart.js bar chart of one Shadbala-card tab, in the app's colours; it
 * follows light/dark mode and fills its parent. */
export function BalaChart(p: { data: BalaChartData }): JSX.Element {
  let canvas!: HTMLCanvasElement;
  let chart: Chart<"bar" | "line"> | undefined;
  const [theme, setTheme] = createSignal(readBalaTheme());
  onSettled(() => {
    const mq = matchMedia("(prefers-color-scheme: dark)");
    const onScheme = () => setTheme(readBalaTheme());
    mq.addEventListener("change", onScheme);
    return () => {
      mq.removeEventListener("change", onScheme);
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
