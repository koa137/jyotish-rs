import { Show, For } from "solid-js";
import type { RasiMahaSpan, RasiSpan } from "../lib/types";
import { ageSpan, fmtDate, isActive } from "../lib/format";
import { useChart } from "../chart/ChartContext";
import { calendarOf } from "../lib/calendar";
import { childPath, periodKey, type OpenPaths } from "../lib/openPaths";

/** One row of a rasi (sign-based) dasha. Mahadashas expand to their precomputed
 * antardashas (no lazy fetch — both levels come from the backend at once). */
export function RasiDashaNode(props: {
  node: RasiMahaSpan | RasiSpan;
  level: number;
  /** This row's key in `openPaths`. */
  path: string;
  openPaths: OpenPaths;
}) {
  const antars = () => (props.node as RasiMahaSpan).antars ?? [];
  const canExpand = () => props.level === 0 && antars().length > 0;
  const open = () => canExpand() && props.openPaths.isOpen(props.path);
  const running = () => isActive(props.node.startJd, props.node.endJd);
  const ctx = useChart();
  // Dates as the calendar reads where the chart is, not on this computer.
  const zone = () => ctx.castBirth()?.timezone;
  const cal = () => calendarOf(ctx.castBirth()?.calendar);
  const age = () => {
    const jd = ctx.natalJd();
    return jd == null ? null : ageSpan(jd, props.node.startJd, props.node.endJd);
  };

  return (
    <li>
      <button
        class={[
          "flex w-full items-baseline gap-2 rounded-md py-[0.32rem] px-2 text-left text-fg hover:bg-panel-2",
          { "bg-accent-soft": running() },
        ]}
        style={{ "padding-left": `${0.4 + props.level * 0.85}rem` }}
        onClick={() => canExpand() && props.openPaths.toggle(props.path)}
      >
        <span class="w-3 shrink-0 text-[0.7rem] text-faint">{canExpand() ? (open() ? "▾" : "▸") : "·"}</span>
        <span class={["min-w-[4.5rem] text-[0.85rem] font-semibold", { "text-accent": running() }]}>
          {props.node.lord}
          <Show when={running()}>
            <span class="ml-1.5 text-[0.6rem] font-bold text-accent">● now</span>
          </Show>
        </span>
        <Show when={age()}>
          <span class="shrink-0 whitespace-nowrap text-[0.7rem] text-faint tabular-nums" title="The native's age">
            age {age()}
          </span>
        </Show>
        <span class="flex-1 whitespace-nowrap text-right text-[0.76rem] text-muted tabular-nums">
          {fmtDate(props.node.startJd, zone(), cal())} – {fmtDate(props.node.endJd, zone(), cal())}
        </span>
      </button>
      <Show when={open()}>
        <ul>
          <For each={antars()} keyed={periodKey}>
            {(a, i) => (
              <RasiDashaNode
                node={a()}
                level={props.level + 1}
                path={childPath(props.path, i(), a().lord)}
                openPaths={props.openPaths}
              />
            )}
          </For>
        </ul>
      </Show>
    </li>
  );
}
