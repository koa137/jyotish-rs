import { createSignal, Show, For } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import type { DashaSpan, DashaOpts, BirthPayload } from "../lib/types";
import { fmtDate, isActive } from "../lib/format";

/** Vimshottari level names, deepest last. A node at level `i` can be drilled
 * into while `i < DASHA_LEVELS.length - 1`. */
export const DASHA_LEVELS = ["Maha", "Antar", "Pratyantar", "Sookshma", "Prana", "Deha"];

/** A recursive dasha row that lazily fetches its sub-periods on expand. */
export function DashaNode(props: {
  node: DashaSpan;
  level: number;
  birth: BirthPayload;
  dasha: string;
  opts: DashaOpts;
}) {
  const [open, setOpen] = createSignal(false);
  const [children, setChildren] = createSignal<DashaSpan[] | null>(null);
  const canExpand = () => props.level < DASHA_LEVELS.length - 1;

  async function toggle() {
    if (!canExpand()) return;
    if (children() === null) {
      const kids = await invoke<DashaSpan[]>("expand_dasha", {
        birth: props.birth,
        dasha: props.dasha,
        opts: props.opts,
        spanStart: props.node.spanStart,
        spanEnd: props.node.spanEnd,
        lord: props.node.lord,
      });
      setChildren(kids);
    }
    setOpen(!open());
  }

  const running = () => isActive(props.node.startJd, props.node.endJd);
  return (
    <li>
      <button
        class="flex w-full items-baseline gap-2 rounded-md py-[0.32rem] px-2 text-left text-fg hover:bg-panel-2"
        classList={{ "bg-accent-soft": running() }}
        style={{ "padding-left": `${0.4 + props.level * 0.85}rem` }}
        onClick={toggle}
      >
        <span class="w-3 shrink-0 text-[0.7rem] text-faint">
          {canExpand() ? (open() ? "▾" : "▸") : "·"}
        </span>
        <span class="min-w-[4.5rem] text-[0.85rem] font-semibold" classList={{ "text-accent": running() }}>
          {props.node.lord}
          <Show when={running()}>
            <span class="ml-1.5 text-[0.6rem] font-bold text-accent">● now</span>
          </Show>
        </span>
        <span class="flex-1 whitespace-nowrap text-right text-[0.76rem] text-muted tabular-nums">
          {fmtDate(props.node.startJd)} – {fmtDate(props.node.endJd)}
        </span>
      </button>
      <Show when={open() && children()}>
        <ul>
          <For each={children()!}>
            {(child) => (
              <DashaNode
                node={child}
                level={props.level + 1}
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
