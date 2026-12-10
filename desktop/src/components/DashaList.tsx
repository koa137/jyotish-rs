import { createEffect, createSignal, For, Show } from "solid-js";
import type { JSX } from "@solidjs/web";
import { useChart } from "../chart/ChartContext";
import { calendarOf } from "../lib/calendar";
import { lordToken, type DashaRow } from "../lib/dashaList";
import { ageSpan, fmtDate, fmtWeekday, isActive } from "../lib/format";
import { latestOnly } from "../lib/latest";
import { DASHA_LEVELS } from "./DashaNode";

/** Rows shown at once (one page; ↑/↓ move a page, the wheel a row). */
const PAGE = 12;
const nowJd = () => Date.now() / 86_400_000 + 2_440_587.5;
const BTN =
  "grid h-6 min-w-6 place-items-center rounded-md px-1.5 text-[0.8rem] font-semibold text-muted hover:bg-panel-2 hover:text-fg disabled:opacity-35";

/** The dasha card's List style (View → Dasha Style), after JHora's: one row
 * per period at a chosen depth — its chain of lords in their colours, the
 * weekday and the start date — opening on the running period. */
export function DashaList<S>(p: {
  /** `count` rows of `source`'s dasha at `depth` from the period containing
   * `anchorJd` (or, `backward`, the rows just before it), in time order. The
   * source is handed in so the loader reads nothing reactive itself. */
  load: (source: S, depth: number, anchorJd: number, count: number, backward: boolean) => Promise<DashaRow[]>;
  /** The deepest level this dasha has (6 for nakshatra dashas, 2 for rasi). */
  maxDepth: number;
  /** Changes whenever the dasha itself does (birth, system, options): reload. */
  source: S | null;
}): JSX.Element {
  const ctx = useChart();
  const depth = () => Math.min(Math.max(1, ctx.dashaView?.depth() ?? 3), p.maxDepth);
  const setDepth = (d: number) => ctx.dashaView?.setDepth(Math.min(Math.max(1, d), p.maxDepth));
  // The time the page starts from; the running period's to begin with.
  const [anchor, setAnchor] = createSignal(nowJd());
  const [rows, setRows] = createSignal<DashaRow[]>([]);

  const page = latestOnly();
  // While a page is loading, further wheel steps are dropped rather than
  // stacked on rows that are about to change.
  const [loading, setLoading] = createSignal(false);
  createEffect(
    () => ({ src: p.source, d: depth(), a: anchor() }),
    ({ src, d, a }) => {
      if (!src) return page.cancel();
      const isLatest = page();
      setLoading(true);
      p.load(src, d, a, PAGE, false)
        .then((r) => isLatest() && setRows(r))
        .catch(() => isLatest() && setRows([]))
        .finally(() => isLatest() && setLoading(false));
    },
  );

  // Every move goes through one guard: only the newest takes effect, so a
  // slow "earlier" lookup can't land after a later move and pull the list back.
  const nav = latestOnly();
  const later = (count = PAGE) => {
    const r = rows();
    nav.cancel();
    if (r.length === PAGE) setAnchor(count >= PAGE ? r[r.length - 1].endJd : r[count].startJd);
  };
  const earlier = (count = PAGE) => {
    const first = rows()[0];
    const src = p.source;
    if (!first || !src) return;
    const isLatest = nav();
    void p
      .load(src, depth(), first.startJd, count, true)
      .then((r) => isLatest() && r.length && setAnchor(r[0].startJd))
      .catch(() => {});
  };
  // The wheel steps a row at a time (a trackpad's many small deltas add up).
  let wheel = 0;
  const onWheel = (e: WheelEvent) => {
    // The list handles the wheel itself: nothing else (the card, the page, the
    // app's smooth-scroll shim) should scroll it away from under the pointer.
    e.preventDefault();
    e.stopPropagation();
    wheel += e.deltaY;
    if (Math.abs(wheel) < 40) return;
    const down = wheel > 0;
    wheel = 0;
    if (loading()) return;
    if (down) later(1);
    else earlier(1);
  };

  const zone = () => ctx.castBirth()?.timezone;
  const cal = () => calendarOf(ctx.castBirth()?.calendar);
  const title = (r: DashaRow) => {
    const jd = ctx.natalJd();
    const age = jd == null ? "" : ` · age ${ageSpan(jd, r.startJd, r.endJd)}`;
    return `${r.lords.join(" – ")}\n${fmtDate(r.startJd, zone(), cal())} – ${fmtDate(r.endJd, zone(), cal())}${age}`;
  };

  return (
    <div>
      <div class="mb-1.5 flex items-center gap-1">
        <button class={BTN} title="Shallower" disabled={depth() <= 1} onClick={() => setDepth(depth() - 1)}>
          −
        </button>
        <span class="min-w-[5.5rem] text-center text-[0.74rem] font-semibold text-muted">
          {DASHA_LEVELS[depth() - 1] ?? `Level ${depth()}`}
        </span>
        <button class={BTN} title="Deeper" disabled={depth() >= p.maxDepth} onClick={() => setDepth(depth() + 1)}>
          +
        </button>
        <span class="mx-1 h-4 w-px bg-line" />
        <button class={BTN} title="Earlier" onClick={() => earlier()}>
          ↑
        </button>
        <button class={BTN} title="Later" disabled={rows().length < PAGE} onClick={() => later()}>
          ↓
        </button>
        <button
          class={`${BTN} ml-auto text-[0.72rem]`}
          title="Back to the running period"
          onClick={() => setAnchor(nowJd())}
        >
          Now
        </button>
      </div>
      <Show when={rows().length > 0} fallback={<p class="px-2 py-3 text-[0.8rem] text-faint">No periods here.</p>}>
        <ol class="overflow-hidden rounded-lg border border-line" onWheel={onWheel}>
          <For each={rows()}>
            {(r) => {
              const running = () => isActive(r.startJd, r.endJd);
              return (
                <li
                  class={[
                    "grid grid-cols-[1fr_auto_auto] items-baseline gap-x-3 px-2.5 py-[0.28rem] text-[0.88rem] tabular-nums",
                    "border-b border-line last:border-b-0",
                    { "bg-accent-soft shadow-[inset_3px_0_0_var(--accent)]": running() },
                  ]}
                  title={title(r)}
                >
                  <span class="font-semibold tracking-[0.01em]">
                    <For each={r.lords}>
                      {(lord, i) => {
                        const t = lordToken(lord);
                        return (
                          <>
                            <Show when={i() > 0}>
                              <span class="text-faint">-</span>
                            </Show>
                            <span class={`dl-${t.tone}`}>{t.abbr}</span>
                          </>
                        );
                      }}
                    </For>
                  </span>
                  <span class="text-[0.8rem] text-muted">{fmtWeekday(r.startJd, zone())}</span>
                  <span class="text-right text-[0.82rem] text-fg">{fmtDate(r.startJd, zone(), cal())}</span>
                </li>
              );
            }}
          </For>
        </ol>
      </Show>
    </div>
  );
}
