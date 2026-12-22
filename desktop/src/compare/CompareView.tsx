import { createSignal, createMemo, For, Show, Switch, Match } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import type {
  AnalysisResponse,
  AnalysisBodyCells,
  AnalysisCell,
  AnalysisMetric,
  AnalysisVarga,
  ChartRef,
  Deity,
  DeityOptions,
  HouseSystem,
  SortMode,
} from "../lib/types";
import { sortCells, ratioLabel, pct, deityBodyCells, memberKey } from "./analysis";
import { createFetched } from "../lib/fetched";
import { INPUT, SELECT, SELECT_FIELD, BTN_PRIMARY, FIELD_LABEL, PANEL } from "../lib/ui";

const METRICS: [AnalysisMetric, string][] = [
  ["sign", "Sign"],
  ["element", "Element"],
  ["house", "House"],
  ["nakshatra", "Nakshatra"],
  ["shift", "Shift"],
  ["conjunctions", "Conjunctions"],
  ["retrograde", "Retrograde"],
  ["deity", "Deity"],
];
/** Metrics with no divisional chart to pick from the main varga selector
 * (retrograde is chart-level; deity has its own deity-varga selector). */
const CHART_LEVEL: AnalysisMetric[] = ["retrograde", "deity"];
/** The Shift metric's vargottama bucket — matches `shift_label` in the backend.
 * It's the one bucket that carries a sign breakdown on hover. */
const VARGOTTAMA_BUCKET = "1st (vargottama)";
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
  /** Optional category charts behind a bucket; when a bucket has any, its row
   * opens to list them. */
  members?: (bucket: string) => ChartRef[] | undefined;
}) {
  const [expanded, setExpanded] = createSignal(false);
  const [openBucket, setOpenBucket] = createSignal<string | null>(null);
  const ranked = () => sortCells(props.cells, props.sort);
  const shown = () => (expanded() ? ranked() : ranked().slice(0, 5));
  const membersOf = (bucket: string) => {
    const m = props.members?.(bucket);
    return m && m.length ? m : undefined;
  };
  const toggle = (bucket: string) => setOpenBucket(openBucket() === bucket ? null : bucket);
  return (
    <>
      <ul class="flex flex-col gap-1">
        <For each={shown()}>
          {(c) => (
            <li class={{ "opacity-40": c.lowConfidence }}>
              <div
                class={[
                  "grid grid-cols-[1fr_auto_auto] items-center gap-2 text-[0.8rem]",
                  { "cursor-pointer": !!membersOf(c.bucket) },
                ]}
                onClick={() => membersOf(c.bucket) && toggle(c.bucket)}
              >
                <div class="flex items-center gap-2 min-w-0">
                  {/* A real hover tooltip — WKWebView doesn't render `title`. The
                    label truncates, but the tooltip sits outside its overflow. */}
                  <span class="group relative w-24 shrink-0">
                    <span class={["block truncate", { "cursor-help": !!props.describe?.(c.bucket) }]}>{c.bucket}</span>
                    <Show when={props.describe?.(c.bucket)}>
                      {(desc) => (
                        <span class="pointer-events-none invisible absolute left-0 top-full z-50 mt-1 w-60 whitespace-normal rounded-md border border-line-strong bg-panel p-2 text-[0.72rem] leading-snug text-fg opacity-0 shadow-[var(--shadow)] group-hover:visible group-hover:opacity-100">
                          <b>{c.bucket}</b> — {desc()}
                        </span>
                      )}
                    </Show>
                  </span>
                  <span class="relative h-2 flex-1 rounded bg-panel-2">
                    <span
                      class="absolute inset-y-0 left-0 rounded bg-line-strong opacity-50"
                      style={{ width: pct(c.basePct) }}
                    />
                    <span class="absolute inset-y-0 left-0 rounded bg-accent" style={{ width: pct(c.catPct) }} />
                  </span>
                </div>
                <span class="w-10 text-right tabular-nums">{pct(c.catPct)}</span>
                <span
                  class={[
                    "w-24 text-right text-[0.72rem] tabular-nums",
                    { "text-accent": (c.ratio ?? 0) > 1 || c.onlyInGroup, "text-faint": (c.ratio ?? 1) <= 1 },
                  ]}
                  title={`${c.catCount}/${props.total} in group · baseline ${pct(c.basePct)}`}
                >
                  {ratioLabel(c)} · {c.catCount}/{props.total}
                </span>
              </div>
              <Show when={openBucket() === c.bucket && membersOf(c.bucket)}>
                {(charts) => (
                  <ul class="mt-1 mb-2 max-h-56 overflow-y-auto rounded-md border border-line bg-panel-2 px-2 py-1.5">
                    <For each={charts()}>
                      {(chart) => (
                        <li class="flex flex-wrap items-baseline gap-x-2 py-0.5 text-[0.72rem] leading-snug">
                          <span class="font-medium text-fg">{chart.name}</span>
                          <span class="tabular-nums text-muted">
                            {chart.date} {chart.time}
                          </span>
                          <span class="min-w-0 truncate text-faint">{chart.place}</span>
                        </li>
                      )}
                    </For>
                  </ul>
                )}
              </Show>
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
  settings: () => {
    ayanamsa: string;
    node: string;
    varga_methods: Record<string, number>;
    calc: Record<string, number>;
  };
}) {
  const [category, setCategory] = createSignal("");
  const [baselineMode, setBaselineMode] = createSignal<"allOthers" | "whole" | "category">("allOthers");
  const [baselineCategory, setBaselineCategory] = createSignal<string>("");
  const [minSupport, setMinSupport] = createSignal(3);
  const [varga, setVarga] = createSignal("D1");
  const [metric, setMetric] = createSignal<AnalysisMetric>("sign");
  const [houseSystem, setHouseSystem] = createSignal<HouseSystem>("whole");
  const [deityVarga, setDeityVarga] = createSignal("D60");
  const [sort, setSort] = createSignal<SortMode>("over");
  const [result, setResult] = createSignal<AnalysisResponse | null>(null);
  const [loading, setLoading] = createSignal(false);
  const [error, setError] = createSignal<string | null>(null);

  // Presiding deities for the selected deity-varga: the engine's deity for
  // every sent longitude, fetched in one call when the result or varga changes.
  const deityOptions = createFetched(
    () => true,
    () => invoke<DeityOptions>("deity_options"),
  );
  const deityLookup = createFetched(
    () => {
      const r = result();
      return r ? { r, varga: deityVarga() } : null;
    },
    async ({ r, varga }) => {
      const longitudes = [...r.catLongitudes.flat(), ...r.baseLongitudes.flat()];
      const found = await invoke<(Deity | null)[]>("deities_for", { varga, longitudes });
      const byLon = new Map<number, Deity | null>();
      longitudes.forEach((lon, i) => byLon.set(lon, found[i]));
      return { r, varga, byLon };
    },
  );
  const deityData = createMemo(() => {
    const r = result();
    const f = deityLookup();
    return r && f && f.r === r && f.varga === deityVarga()
      ? deityBodyCells(r, (lon) => f.byLon.get(lon) ?? null)
      : {
          bodies: [] as AnalysisBodyCells[],
          desc: {} as Record<string, string>,
          members: {} as Record<string, ChartRef[]>,
        };
  });

  // The per-body tables for the active body-metric (House honours the chalit
  // toggle). Only called for sign/element/house/nakshatra/shift.
  const bodyTables = (v: AnalysisVarga): AnalysisBodyCells[] => {
    if (metric() === "house") return houseSystem() === "chalit" ? v.houseChalit : v.house;
    if (metric() === "nakshatra") return v.nakshatra;
    if (metric() === "shift") return v.shift;
    if (metric() === "element") return v.element;
    return v.sign;
  };

  // The vargottama bucket explains itself on hover: which signs a body's
  // vargottama placements actually fell in, commonest first. Only that bucket,
  // and only under the Shift metric — every other bucket has nothing to break
  // down.
  const vargottamaSigns = (v: AnalysisVarga, body: string) => (bucket: string) => {
    if (metric() !== "shift" || bucket !== VARGOTTAMA_BUCKET) return undefined;
    const cells = v.vargottamaSigns.find((b) => b.body === body)?.cells ?? [];
    const present = cells.filter((c) => c.catCount > 0).sort((a, b) => b.catCount - a.catCount);
    if (!present.length) return undefined;
    return present.map((c) => `${c.bucket} ${c.catCount}`).join(" · ");
  };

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
          <select
            class={`w-56 ${SELECT_FIELD}`}
            value={category()}
            onChange={(e) => setCategory(e.currentTarget.value)}
          >
            <option value="">Select a category…</option>
            <For each={props.categories}>{(c) => <option value={c}>{c}</option>}</For>
          </select>
        </label>
        <label class="block">
          <span class={FIELD_LABEL}>Against</span>
          <select
            class={`w-48 ${SELECT_FIELD}`}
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
            <select
              class={`w-48 ${SELECT_FIELD}`}
              value={baselineCategory()}
              onChange={(e) => setBaselineCategory(e.currentTarget.value)}
            >
              <option value="">Select…</option>
              <For each={props.categories.filter((c) => c !== category())}>{(c) => <option value={c}>{c}</option>}</For>
            </select>
          </label>
        </Show>
        <label class="block">
          <span class={FIELD_LABEL}>Min charts</span>
          <input
            class={`w-20 ${INPUT}`}
            type="number"
            min="1"
            value={minSupport()}
            onInput={(e) => setMinSupport(Number(e.currentTarget.value) || 1)}
          />
        </label>
        <button class={BTN_PRIMARY} disabled={!category() || loading()} onClick={analyze}>
          {loading() ? "Analyzing…" : "Analyze"}
        </button>
      </div>

      <Show when={error()}>
        <p class="px-2 text-[0.84rem] text-error">{error()}</p>
      </Show>

      <Show when={result()} fallback={<p class="p-4 text-[0.9rem] text-faint">Choose a category and press Analyze.</p>}>
        {(res) => (
          <>
            <div class="flex flex-wrap items-center gap-3 text-[0.85rem]">
              <span class="text-muted">
                <b class="text-fg">{res().category}</b> · {res().nCategory} charts vs {res().nBaseline} baseline (
                {res().baselineLabel})
              </span>
              <Show when={res().nCategory < 10}>
                <span class="rounded bg-accent-soft px-2 py-0.5 text-[0.72rem] text-accent">
                  ⚠ small sample — treat with caution
                </span>
              </Show>
            </div>

            <div class="flex flex-wrap items-center gap-3">
              {/* Chart-level metrics have no divisional chart to pick. */}
              <Show when={!CHART_LEVEL.includes(metric())}>
                <select class={SELECT} value={varga()} onChange={(e) => setVarga(e.currentTarget.value)}>
                  <For each={res().vargas}>
                    {(v) => (
                      <option value={v.code}>
                        {v.code} · {v.name}
                      </option>
                    )}
                  </For>
                </select>
              </Show>
              <div class="flex gap-1">
                <For each={METRICS}>
                  {([id, label]) => (
                    <button
                      class={[
                        "rounded-md border border-line px-3 py-1 text-[0.8rem]",
                        {
                          "bg-accent text-on-accent border-transparent": metric() === id,
                          "text-muted": metric() !== id,
                        },
                      ]}
                      onClick={() => setMetric(id)}
                    >
                      {label}
                    </button>
                  )}
                </For>
              </div>
              <Show when={metric() === "house"}>
                <div class="flex gap-1">
                  <For
                    each={
                      [
                        ["whole", "Whole-sign"],
                        ["chalit", "Bhava Chalit"],
                      ] as const
                    }
                  >
                    {([id, label]) => (
                      <button
                        class={[
                          "rounded-md border border-line px-3 py-1 text-[0.8rem]",
                          {
                            "bg-accent text-on-accent border-transparent": houseSystem() === id,
                            "text-muted": houseSystem() !== id,
                          },
                        ]}
                        onClick={() => setHouseSystem(id)}
                      >
                        {label}
                      </button>
                    )}
                  </For>
                </div>
              </Show>
              <Show when={metric() === "deity"}>
                <select
                  class={SELECT}
                  title="Divisional chart whose presiding deities are shown"
                  value={deityVarga()}
                  onChange={(e) => setDeityVarga(e.currentTarget.value)}
                >
                  <For each={deityOptions()?.vargas ?? []}>
                    {(o) => (
                      <option value={o.code}>
                        {o.code} · {o.name}
                      </option>
                    )}
                  </For>
                </select>
              </Show>
              <select
                class={`ml-auto ${SELECT}`}
                value={sort()}
                onChange={(e) => setSort(e.currentTarget.value as SortMode)}
              >
                <For each={SORTS}>{([id, label]) => <option value={id}>{label}</option>}</For>
              </select>
            </div>

            <Show when={activeVarga()}>
              {(v) => (
                <Switch>
                  <Match when={metric() === "conjunctions"}>
                    {/* A single ranked list, unlike the per-body grids below —
                        cap it at a readable width instead of letting the bars
                        stretch the full canvas. */}
                    <section class={`max-w-[640px] p-[1.1rem] ${PANEL}`}>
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
                      Natal retrograde vs direct (Mars–Saturn); Sun/Moon never and Rahu/Ketu always retrograde are
                      excluded. A planet's retrograde state is the same in every divisional chart, so there's no chart
                      to pick.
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
                  <Match when={metric() === "deity"}>
                    <p class="mb-3 text-[0.72rem] text-faint">
                      Presiding deity per body for the selected divisional chart. Hover a deity for its meaning, or
                      click a row to list the {res().category} charts with that placement.
                    </p>
                    <div class="grid grid-cols-[repeat(auto-fill,minmax(300px,1fr))] gap-4">
                      <For each={deityData().bodies}>
                        {(bc) => (
                          <section class={`p-[0.9rem] ${PANEL}`}>
                            <h3 class="mb-2 text-[0.88rem] font-semibold">{bc.body}</h3>
                            <CellList
                              cells={bc.cells}
                              sort={sort()}
                              total={res().nCategory}
                              describe={(name) => deityData().desc[name]}
                              members={(name) => deityData().members[memberKey(bc.body, name)]}
                            />
                          </section>
                        )}
                      </For>
                    </div>
                  </Match>
                  <Match when={true}>
                    <Show when={metric() === "shift"}>
                      <p class="mb-3 text-[0.72rem] text-faint">
                        How far each body moved from its rasi (D1) sign into the selected divisional chart, counted
                        classically from the D1 sign — the 1st is the same sign (vargottama), the 7th is the opposite
                        one.
                        <Show when={varga() === "D1"}>
                          {" "}
                          D1 is its own reference, so every body is vargottama here — pick another divisional chart.
                        </Show>{" "}
                        Hover a vargottama row for the signs it happened in.
                      </p>
                    </Show>
                    <div class="grid grid-cols-[repeat(auto-fill,minmax(300px,1fr))] gap-4">
                      <For each={bodyTables(v())}>
                        {(bc) => (
                          <section class={`p-[0.9rem] ${PANEL}`}>
                            <h3 class="mb-2 text-[0.88rem] font-semibold">{bc.body}</h3>
                            <CellList
                              cells={bc.cells}
                              sort={sort()}
                              total={res().nCategory}
                              describe={vargottamaSigns(v(), bc.body)}
                            />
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
