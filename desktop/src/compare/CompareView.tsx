import { createSignal, For, Show, Switch, Match } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import type {
  AnalysisResponse,
  AnalysisBodyCells,
  AnalysisCell,
  AnalysisMetric,
  AnalysisVarga,
  HouseSystem,
  SortMode,
} from "../lib/types";
import { sortCells, ratioLabel, pct } from "./analysis";
import { d60DeityDescriptions } from "../lib/deities";
import { INPUT, SELECT, BTN_PRIMARY, FIELD_LABEL, PANEL } from "../lib/ui";

/** Deity name → description, for the D60-deity hover tooltip (built once). */
const DEITY_DESC = d60DeityDescriptions();

const METRICS: [AnalysisMetric, string][] = [
  ["sign", "Sign"],
  ["house", "House"],
  ["nakshatra", "Nakshatra"],
  ["conjunctions", "Conjunctions"],
  ["retrograde", "Retrograde"],
  ["d60Deity", "D60 Deity"],
];
/** Metrics derived from the D1 chart, so the varga picker doesn't apply. */
const CHART_LEVEL: AnalysisMetric[] = ["retrograde", "d60Deity"];
const SORTS: [SortMode, string][] = [
  ["over", "Over-represented"],
  ["under", "Under-represented"],
  ["raw", "Most common"],
];

/** A ranked bar list for one body (or the conjunctions list). Top 5, expandable. */
function CellList(props: {
  cells: AnalysisCell[];
  sort: SortMode;
  total: number;
  /** Optional hover text for a bucket label (e.g. a deity's meaning). */
  describe?: (bucket: string) => string | undefined;
}) {
  const [expanded, setExpanded] = createSignal(false);
  const ranked = () => sortCells(props.cells, props.sort);
  const shown = () => (expanded() ? ranked() : ranked().slice(0, 5));
  return (
    <>
      <ul class="flex flex-col gap-1">
        <For each={shown()}>
          {(c) => (
            <li
              class="grid grid-cols-[1fr_auto_auto] items-center gap-2 text-[0.8rem]"
              classList={{ "opacity-40": c.lowConfidence }}
            >
              <div class="flex items-center gap-2 min-w-0">
                {/* A real hover tooltip — WKWebView doesn't render `title`. The
                    label truncates, but the tooltip sits outside its overflow. */}
                <span class="group relative w-24 shrink-0">
                  <span
                    class="block truncate"
                    classList={{ "cursor-help": !!props.describe?.(c.bucket) }}
                  >
                    {c.bucket}
                  </span>
                  <Show when={props.describe?.(c.bucket)}>
                    {(desc) => (
                      <span class="pointer-events-none invisible absolute left-0 top-full z-50 mt-1 w-60 whitespace-normal rounded-md border border-line-strong bg-panel p-2 text-[0.72rem] leading-snug text-fg opacity-0 shadow-[var(--shadow)] group-hover:visible group-hover:opacity-100">
                        <b>{c.bucket}</b> — {desc()}
                      </span>
                    )}
                  </Show>
                </span>
                <span class="relative h-2 flex-1 rounded bg-panel-2">
                  <span class="absolute inset-y-0 left-0 rounded bg-line-strong opacity-50" style={{ width: pct(c.basePct) }} />
                  <span class="absolute inset-y-0 left-0 rounded bg-accent" style={{ width: pct(c.catPct) }} />
                </span>
              </div>
              <span class="w-10 text-right tabular-nums">{pct(c.catPct)}</span>
              <span
                class="w-24 text-right text-[0.72rem] tabular-nums"
                classList={{ "text-accent": (c.ratio ?? 0) > 1 || c.onlyInGroup, "text-faint": (c.ratio ?? 1) <= 1 }}
                title={`${c.catCount}/${props.total} in group · baseline ${pct(c.basePct)}`}
              >
                {ratioLabel(c)} · {c.catCount}/{props.total}
              </span>
            </li>
          )}
        </For>
      </ul>
      <Show when={props.cells.length > 5}>
        <button class="mt-1 text-[0.72rem] text-faint hover:text-fg" onClick={() => setExpanded(!expanded())}>
          {expanded() ? "show fewer" : `show all ${props.cells.length}`}
        </button>
      </Show>
    </>
  );
}

export function CompareView(props: {
  categories: string[];
  settings: () => { ayanamsa: string; node: string; varga_methods: Record<string, number> };
}) {
  const [category, setCategory] = createSignal("");
  const [baselineMode, setBaselineMode] = createSignal<"allOthers" | "whole" | "category">("allOthers");
  const [baselineCategory, setBaselineCategory] = createSignal<string>("");
  const [minSupport, setMinSupport] = createSignal(3);
  const [varga, setVarga] = createSignal("D1");
  const [metric, setMetric] = createSignal<AnalysisMetric>("sign");
  const [houseSystem, setHouseSystem] = createSignal<HouseSystem>("whole");
  const [sort, setSort] = createSignal<SortMode>("over");

  // The per-body tables for the active body-metric (House honours the chalit
  // toggle). Only called for sign/house/nakshatra.
  const bodyTables = (v: AnalysisVarga): AnalysisBodyCells[] => {
    if (metric() === "house") return houseSystem() === "chalit" ? v.houseChalit : v.house;
    if (metric() === "nakshatra") return v.nakshatra;
    return v.sign;
  };
  const [result, setResult] = createSignal<AnalysisResponse | null>(null);
  const [loading, setLoading] = createSignal(false);
  const [error, setError] = createSignal<string | null>(null);

  const activeVarga = () => result()?.vargas.find((v) => v.code === varga());

  async function analyze() {
    if (!category()) return;
    setLoading(true);
    setError(null);
    try {
      const res = await invoke<AnalysisResponse>("analyze_category", {
        category: category(),
        baseline: { mode: baselineMode(), category: baselineMode() === "category" ? baselineCategory() : null },
        settings: props.settings(),
        minSupport: minSupport(),
      });
      setResult(res);
    } catch (e) {
      setError(String(e));
      setResult(null);
    } finally {
      setLoading(false);
    }
  }

  return (
    <div class="flex flex-col gap-5">
      <div class={`flex flex-wrap items-end gap-3 p-[0.9rem] ${PANEL}`}>
        <label class="block">
          <span class={FIELD_LABEL}>Compare category</span>
          <select class={`w-56 ${SELECT}`} value={category()} onChange={(e) => setCategory(e.currentTarget.value)}>
            <option value="">Select a category…</option>
            <For each={props.categories}>{(c) => <option value={c}>{c}</option>}</For>
          </select>
        </label>
        <label class="block">
          <span class={FIELD_LABEL}>Against</span>
          <select
            class={`w-48 ${SELECT}`}
            value={baselineMode()}
            onChange={(e) => setBaselineMode(e.currentTarget.value as "allOthers" | "whole" | "category")}
          >
            <option value="allOthers">All other charts</option>
            <option value="whole">Whole library</option>
            <option value="category">Another category…</option>
          </select>
        </label>
        <Show when={baselineMode() === "category"}>
          <label class="block">
            <span class={FIELD_LABEL}>Baseline category</span>
            <select class={`w-48 ${SELECT}`} value={baselineCategory()} onChange={(e) => setBaselineCategory(e.currentTarget.value)}>
              <option value="">Select…</option>
              <For each={props.categories.filter((c) => c !== category())}>{(c) => <option value={c}>{c}</option>}</For>
            </select>
          </label>
        </Show>
        <label class="block">
          <span class={FIELD_LABEL}>Min charts</span>
          <input class={`w-20 ${INPUT}`} type="number" min="1" value={minSupport()} onInput={(e) => setMinSupport(Number(e.currentTarget.value) || 1)} />
        </label>
        <button class={BTN_PRIMARY} disabled={!category() || loading()} onClick={analyze}>
          {loading() ? "Analyzing…" : "Analyze"}
        </button>
      </div>

      <Show when={error()}>
        <p class="px-2 text-[0.84rem] text-error">{error()}</p>
      </Show>

      <Show
        when={result()}
        fallback={<p class="p-4 text-[0.9rem] text-faint">Choose a category and press Analyze.</p>}
      >
        {(res) => (
          <>
            <div class="flex flex-wrap items-center gap-3 text-[0.85rem]">
              <span class="text-muted">
                <b class="text-fg">{res().category}</b> · {res().nCategory} charts vs {res().nBaseline} baseline ({res().baselineLabel})
              </span>
              <Show when={res().nCategory < 10}>
                <span class="rounded bg-accent-soft px-2 py-0.5 text-[0.72rem] text-accent">⚠ small sample — treat with caution</span>
              </Show>
            </div>

            <div class="flex flex-wrap items-center gap-3">
              {/* Chart-level metrics have no divisional chart to pick. */}
              <Show when={!CHART_LEVEL.includes(metric())}>
                <select class={SELECT} value={varga()} onChange={(e) => setVarga(e.currentTarget.value)}>
                  <For each={res().vargas}>{(v) => <option value={v.code}>{v.code} · {v.name}</option>}</For>
                </select>
              </Show>
              <div class="flex gap-1">
                <For each={METRICS}>
                  {([id, label]) => (
                    <button
                      class="rounded-md border border-line px-3 py-1 text-[0.8rem]"
                      classList={{ "bg-accent text-white border-transparent": metric() === id, "text-muted": metric() !== id }}
                      onClick={() => setMetric(id)}
                    >
                      {label}
                    </button>
                  )}
                </For>
              </div>
              <Show when={metric() === "house"}>
                <div class="flex gap-1">
                  <For each={[["whole", "Whole-sign"], ["chalit", "Bhava Chalit"]] as const}>
                    {([id, label]) => (
                      <button
                        class="rounded-md border border-line px-3 py-1 text-[0.8rem]"
                        classList={{ "bg-accent text-white border-transparent": houseSystem() === id, "text-muted": houseSystem() !== id }}
                        onClick={() => setHouseSystem(id)}
                      >
                        {label}
                      </button>
                    )}
                  </For>
                </div>
              </Show>
              <select class={`ml-auto ${SELECT}`} value={sort()} onChange={(e) => setSort(e.currentTarget.value as SortMode)}>
                <For each={SORTS}>{([id, label]) => <option value={id}>{label}</option>}</For>
              </select>
            </div>

            <Show when={activeVarga()}>
              {(v) => (
                <Switch>
                  <Match when={metric() === "conjunctions"}>
                    <section class={`p-[1.1rem] ${PANEL}`}>
                      <h3 class="mb-2 text-[0.9rem] font-semibold">Conjunctions</h3>
                      <CellList
                        cells={v().conjunctions.map((c) => ({ ...c, bucket: `${c.a} + ${c.b}` }))}
                        sort={sort()}
                        total={res().nCategory}
                      />
                    </section>
                  </Match>
                  <Match when={metric() === "retrograde"}>
                    <p class="mb-3 text-[0.72rem] text-faint">
                      Natal retrograde vs direct (Mars–Saturn); Sun/Moon never and Rahu/Ketu always
                      retrograde are excluded. A planet's retrograde state is the same in every
                      divisional chart, so there's no chart to pick.
                    </p>
                    <div class="grid grid-cols-[repeat(auto-fill,minmax(300px,1fr))] gap-4">
                      <For each={res().retrograde}>
                        {(bc) => (
                          <section class={`p-[0.9rem] ${PANEL}`}>
                            <h3 class="mb-2 text-[0.88rem] font-semibold">{bc.body}</h3>
                            <CellList cells={bc.cells} sort={sort()} total={res().nCategory} />
                          </section>
                        )}
                      </For>
                    </div>
                  </Match>
                  <Match when={metric() === "d60Deity"}>
                    <p class="mb-3 text-[0.72rem] text-faint">
                      D60 (Shashtiamsa) presiding deity per planet, from the natal chart — the same
                      in every divisional chart, so there's no chart to pick.
                    </p>
                    <div class="grid grid-cols-[repeat(auto-fill,minmax(300px,1fr))] gap-4">
                      <For each={res().d60Deities}>
                        {(bc) => (
                          <section class={`p-[0.9rem] ${PANEL}`}>
                            <h3 class="mb-2 text-[0.88rem] font-semibold">{bc.body}</h3>
                            <CellList
                              cells={bc.cells}
                              sort={sort()}
                              total={res().nCategory}
                              describe={(name) => DEITY_DESC[name]}
                            />
                          </section>
                        )}
                      </For>
                    </div>
                  </Match>
                  <Match when={true}>
                    <div class="grid grid-cols-[repeat(auto-fill,minmax(300px,1fr))] gap-4">
                      <For each={bodyTables(v())}>
                        {(bc) => (
                          <section class={`p-[0.9rem] ${PANEL}`}>
                            <h3 class="mb-2 text-[0.88rem] font-semibold">{bc.body}</h3>
                            <CellList cells={bc.cells} sort={sort()} total={res().nCategory} />
                          </section>
                        )}
                      </For>
                    </div>
                  </Match>
                </Switch>
              )}
            </Show>
          </>
        )}
      </Show>
    </div>
  );
}
