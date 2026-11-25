import { For } from "solid-js";
import type { JSX } from "@solidjs/web";
import { POINT_GROUPS } from "../lib/specialPoints";
import { BTN_PRIMARY } from "../lib/ui";

/** Calculation → Special Points on Charts…: which special lagnas and
 * upagrahas every chart draws (under their abbreviations). Changes apply as
 * they're ticked. */
export function SpecialPointsDialog(p: {
  chosen: string[];
  onChange: (points: string[]) => void;
  onClose: () => void;
}): JSX.Element {
  const toggle = (name: string) =>
    p.onChange(p.chosen.includes(name) ? p.chosen.filter((n) => n !== name) : [...p.chosen, name]);
  return (
    <div
      class="fixed inset-0 z-[100] flex items-start justify-center bg-black/40 overflow-y-auto pt-[12vh] pb-[6vh]"
      onClick={(e) => {
        if (e.target === e.currentTarget) p.onClose();
      }}
    >
      <div class="flex w-[460px] max-w-[90vw] shrink-0 flex-col gap-4 rounded-2xl border border-line-strong bg-panel p-6 shadow-[var(--shadow)]">
        <div>
          <h2 class="text-[1.15rem] font-semibold">Special points on charts</h2>
          <p class="mt-1 text-[0.82rem] text-muted">
            Drawn on every chart beside the grahas, abbreviated. Right-click one to view the chart from it.
          </p>
        </div>
        <For each={POINT_GROUPS}>
          {(g) => (
            <div>
              <div class="mb-1.5 text-[0.68rem] font-semibold uppercase tracking-[0.05em] text-faint">{g.label}</div>
              <div class="grid grid-cols-2 gap-x-3 gap-y-0.5">
                <For each={g.points}>
                  {([name, abbr]) => (
                    <label class="flex cursor-pointer items-center gap-2 rounded-md px-1.5 py-1 text-[0.86rem] hover:bg-panel-2">
                      <input
                        type="checkbox"
                        class="accent-[var(--accent)]"
                        checked={p.chosen.includes(name)}
                        onChange={() => toggle(name)}
                      />
                      <span class="truncate">{name}</span>
                      <span class="ml-auto shrink-0 text-[0.74rem] font-semibold text-faint">{abbr}</span>
                    </label>
                  )}
                </For>
              </div>
            </div>
          )}
        </For>
        <div class="flex items-center justify-between border-t border-line pt-4">
          <button
            class="rounded-md px-2 py-1 text-[0.82rem] text-muted hover:bg-panel-2 hover:text-fg disabled:opacity-40"
            disabled={!p.chosen.length}
            onClick={() => p.onChange([])}
          >
            Clear all
          </button>
          <button class={BTN_PRIMARY} onClick={() => p.onClose()}>
            Done
          </button>
        </div>
      </div>
    </div>
  );
}
