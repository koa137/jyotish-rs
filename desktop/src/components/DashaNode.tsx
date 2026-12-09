import { createSignal, createEffect, untrack, Show, For } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import type { DashaSpan, DashaOpts, BirthPayload } from "../lib/types";
import { ageSpan, fmtDate, isActive } from "../lib/format";
import { useChart } from "../chart/ChartContext";
import { calendarOf } from "../lib/calendar";
import { childPath, periodKey, type OpenPaths } from "../lib/openPaths";

/** Vimshottari level names, deepest last. A node at level `i` can be drilled
 * into while `i < DASHA_LEVELS.length - 1`. */
export const DASHA_LEVELS = ["Maha", "Antar", "Pratyantar", "Sookshma", "Prana", "Deha"];

/** A recursive dasha row that fetches its sub-periods while it is open, and
 * fetches them again when the birth or options change (e.g. while rectifying). */
export function DashaNode(props: {
  node: DashaSpan;
  level: number;
  /** This row's key in `openPaths`. */
  path: string;
  openPaths: OpenPaths;
  birth: BirthPayload;
  dasha: string;
  opts: DashaOpts;
}) {
  const [children, setChildren] = createSignal<DashaSpan[] | null>(
    untrack(() => (props.openPaths.lastChildren.get(props.path) as DashaSpan[] | undefined) ?? null),
  );
  const canExpand = () => props.level < DASHA_LEVELS.length - 1;
  const open = () => canExpand() && props.openPaths.isOpen(props.path);

  // Only the latest request may land, so quick rectify steps can't arrive out of order.
  let seq = 0;
  createEffect(
    () =>
      open()
        ? {
            birth: props.birth,
            dasha: props.dasha,
            opts: props.opts,
            spanStart: props.node.spanStart,
            spanEnd: props.node.spanEnd,
            lord: props.node.lord,
          }
        : null,
    (req) => {
      if (!req) return;
      const n = ++seq;
      invoke<DashaSpan[]>("expand_dasha", req)
        .catch(() => null)
        .then((kids) => {
          if (n !== seq || !kids) return;
          props.openPaths.lastChildren.set(props.path, kids);
          setChildren(kids);
        });
    },
  );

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
      <Show when={open() && children()}>
        <ul>
          <For each={children()!} keyed={periodKey}>
            {(child, i) => (
              <DashaNode
                node={child()}
                level={props.level + 1}
                path={childPath(props.path, i(), child().lord)}
                openPaths={props.openPaths}
                birth={props.birth}
                dasha={props.dasha}
                opts={props.opts}
              />
            )}
          </For>
        </ul>
      </Show>
    </li>
  );
}
