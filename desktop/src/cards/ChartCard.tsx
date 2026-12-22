import { createSignal, createEffect, createMemo, onSettled, Show, For } from "solid-js";
import { latestOnly } from "../lib/latest";
import type { JSX } from "@solidjs/web";
import { Portal } from "@solidjs/web";
import { invoke } from "@tauri-apps/api/core";
import { VedicChart, type VedicChartProps } from "vedic-astrology-chart-solid";
import { CHART_ROW_SPACING } from "../lib/platform";
import type { VargaChart, LagnaTransit, BhavaBody } from "../lib/types";
import { SELECT, BTN_PRIMARY, BTN_SECONDARY, FIELD_LABEL } from "../lib/ui";
import { useChart } from "../chart/ChartContext";
import { pointAbbr, pointLongitude } from "../lib/specialPoints";
import { nakshatraLabel } from "../lib/chartLabels";
import { createFetched } from "../lib/fetched";

/** Calculation → Houses → Reference, by its JHora value (0 = Lagna, 1 = Sun … 9 = Ketu). */
const CHALIT_REFS = [
  { name: "Lagna", abbr: "La" },
  { name: "Sun", abbr: "Su" },
  { name: "Moon", abbr: "Mo" },
  { name: "Mars", abbr: "Ma" },
  { name: "Mercury", abbr: "Me" },
  { name: "Jupiter", abbr: "Ju" },
  { name: "Venus", abbr: "Ve" },
  { name: "Saturn", abbr: "Sa" },
  { name: "Rahu", abbr: "Ra" },
  { name: "Ketu", abbr: "Ke" },
];

/** One divisional chart's persisted state. The resolved mixed `VargaChart` is
 * NOT part of this — it's derived from a backend call and kept in card-local
 * state (see `mixedChart` below). */
/** A chip beside the varga dropdown, the dropdown's height. */
const CHIP = "inline-flex shrink-0 items-center whitespace-nowrap rounded-[9px] px-2.5 text-[0.78rem] font-semibold";
/** One toggle in the joined Rasi | AP group. */
const TOGGLE =
  "flex items-center whitespace-nowrap px-3 text-[0.8rem] font-semibold text-muted hover:text-fg hover:bg-panel-2";
const TOGGLE_ON = "bg-accent-soft text-accent hover:bg-accent-soft hover:text-accent";

export type ChartCardConfig = {
  varga: string;
  chalit?: boolean;
  mixed?: { base: string; sub: string } | null;
  lagna?: number | null;
};

const RASHIS = [
  "Aries",
  "Taurus",
  "Gemini",
  "Cancer",
  "Leo",
  "Virgo",
  "Libra",
  "Scorpio",
  "Sagittarius",
  "Capricorn",
  "Aquarius",
  "Pisces",
];
const rashiOf = (longitude: number) => RASHIS[Math.floor((((longitude % 360) + 360) % 360) / 30)];

const fmtMinutes = (min: number) => {
  const s = Math.round(min * 60);
  const [h, m, sec] = [Math.floor(s / 3600), Math.floor((s % 3600) / 60), s % 60];
  return h > 0 ? `${h}h ${m}m` : m > 0 ? `${m}m ${sec}s` : `${sec}s`;
};

/** A self-contained divisional-chart wheel plus its controls. Driven by a
 * per-card `config` object (persisted) and the shared `ChartContext`. */
export function ChartCard(p: { config: ChartCardConfig; onConfig: (c: ChartCardConfig) => void }): JSX.Element {
  const ctx = useChart();

  // Size the (square) wheel to fill the available card space, remeasured on
  // resize. The container is often much larger than the old fixed 400px.
  let wheelWrap!: HTMLDivElement;
  const [wheelSize, setWheelSize] = createSignal(400);
  onSettled(() => {
    const ro = new ResizeObserver(() => {
      const s = Math.max(220, Math.min(wheelWrap.clientWidth, wheelWrap.clientHeight));
      setWheelSize(Math.round(s));
    });
    ro.observe(wheelWrap);
    return () => ro.disconnect();
  });

  // The resolved sub-divisional (mixed) chart, derived from `config.mixed` via a
  // backend call — card-local, never persisted in config.
  const [mixedChart, setMixedChart] = createSignal<VargaChart | null>(null);
  // Overlay open state (card-local, not config).
  const [mixedOpen, setMixedOpen] = createSignal(false);
  // Show the bhava arudhas (A1..A12) as markers on the wheel (card-local).
  const [showArudhas, setShowArudhas] = createSignal(false);

  // The dialog's picks, following the card's saved mixed chart until edited.
  const [mixedBase, setMixedBase] = createSignal(() => p.config.mixed?.base ?? "D9");
  const [mixedSub, setMixedSub] = createSignal(() => p.config.mixed?.sub ?? "D10");
  const [lagnaMenu, setLagnaMenu] = createSignal<{
    x: number;
    y: number;
    code: string;
    base?: string;
    result?: LagnaTransit | "loading";
  } | null>(null);

  // (Re)generate the mixed chart whenever `config.mixed` (or the underlying
  // birth/chart) changes. Clearing `config.mixed` drops the resolved chart.
  const mixedSpec = createMemo<{ base: string; sub: string } | null>(() => p.config.mixed ?? null, {
    equals: (a, b) => a?.base === b?.base && a?.sub === b?.sub,
  });
  const mixedReq = latestOnly();
  createEffect(
    () => [mixedSpec(), ctx.castBirth(), ctx.chart()] as const,
    ([spec, birth]) => {
      if (!spec || !birth) {
        mixedReq.cancel();
        setMixedChart(null);
        return;
      }
      const isLatest = mixedReq();
      invoke<VargaChart>("mixed_chart", { birth, base: spec.base, sub: spec.sub })
        .then((c) => isLatest() && setMixedChart(c))
        .catch((e) => {
          if (!isLatest()) return;
          ctx.setError(String(e));
          setMixedChart(null);
        });
    },
  );

  // Effective chart: the resolved mixed chart overrides the plain varga.
  const vc = () => (p.config.mixed ? mixedChart() : undefined) ?? ctx.vargaByCode(ctx.chart()!, p.config.varga);

  // The body the chalit houses are counted from (Calculation → Houses → Reference).
  const chalitRef = () => CHALIT_REFS[Math.min(ctx.calcPrefs().BhavaChartRef ?? 0, 9)] ?? CHALIT_REFS[0];
  // Bhava (chalit) chakra: each body's sign by house, from the backend (JHora's
  // reference, house system and lagna-in-middle options). Mixed charts keep the
  // wheel's own equal-house placement.
  const chalitOn = () => !!p.config.chalit && !p.config.mixed;
  // Each fetch is tagged with its varga. While the next one loads, the wheel
  // keeps the last placements for that varga, as when rectifying.
  const bhavaFetch = createFetched(
    () => {
      const birth = ctx.castBirth();
      return chalitOn() && birth ? { birth, varga: p.config.varga } : null;
    },
    (req) =>
      invoke<BhavaBody[]>("get_bhava_chalit", req)
        .catch(() => null)
        .then((bodies) => ({ varga: req.varga, bodies })),
  );
  // Derived, not written by an effect: switching Chalit off (or to a mixed
  // chart) drops the placements in the same update, with no stale frame.
  const bhava = createMemo(() => {
    const f = bhavaFetch();
    return chalitOn() && f?.varga === p.config.varga ? f.bodies : null;
  });
  // A longitude moved into the given sign, keeping its degree.
  const inSign = (lon: number, sign: number) => sign * 30 + (((lon % 30) + 30) % 30);
  const bhavaSign = (body: string) => bhava()?.find((b) => b.body === body)?.sign;
  const shownPlanets = (c: VargaChart) => {
    // Uranus, Neptune and Pluto join the grahas when the View menu asks.
    const grahas = ctx.outerPlanets()
      ? {
          ...c.planets,
          ...Object.fromEntries(
            (c.outer ?? []).map((o) => [o.name, { position: o.position, isRetrograde: o.isRetrograde }]),
          ),
        }
      : c.planets;
    // The special lagnas / upagrahas chosen in the Calculation menu, drawn as
    // bodies under their abbreviation.
    const chosen = new Set(ctx.specialPoints());
    const points = Object.fromEntries(
      (c.specialPoints ?? [])
        .filter((sp) => chosen.has(sp.name))
        .map((sp) => [pointAbbr(sp.name), { position: pointLongitude(sp), isRetrograde: false }]),
    );
    return { ...grahas, ...points };
  };
  // Bhava chalit: the sign whose house each body is drawn in, where it differs
  // from its own. The wheel keeps each body's own sign and degree in its label.
  const placements = (c: VargaChart): Record<string, number> | undefined => {
    if (!bhava()) return undefined;
    const out: Record<string, number> = {};
    for (const [name, pl] of Object.entries(shownPlanets(c))) {
      const s = bhavaSign(name);
      if (s !== undefined && s !== Math.floor((((pl.position % 360) + 360) % 360) / 30)) out[name] = s;
    }
    return out;
  };
  // Label text (View menu): each body's nakshatra in place of its sign, and its
  // chara karaka as a superscript. Keys match the bodies passed to the wheel.
  const labelDetails = (c: VargaChart): Record<string, string> | undefined => {
    if (!ctx.chartNakshatras()) return undefined;
    const out: Record<string, string> = {};
    for (const g of c.grahas) out[g.graha] = nakshatraLabel(g.degreeInSign, g.nakshatra);
    for (const o of c.outer ?? []) out[o.name] = nakshatraLabel(o.degreeInSign, o.nakshatra);
    for (const sp of c.specialPoints ?? []) out[pointAbbr(sp.name)] = nakshatraLabel(sp.degreeInSign, sp.nakshatra);
    return out;
  };
  const labelTags = (c: VargaChart): Record<string, string> | undefined =>
    ctx.chartKarakas()
      ? Object.fromEntries(c.grahas.filter((g) => g.karaka).map((g) => [g.graha, g.karaka!]))
      : undefined;
  const shownAscendant = (c: VargaChart) => {
    const s = bhavaSign("Lagna");
    return s === undefined ? c.ascendant : inSign(c.ascendant, s);
  };

  const selectValue = () => (p.config.mixed ? "__mixed__" : p.config.varga);

  async function computeLagnaTransit() {
    const menu = lagnaMenu();
    const birth = ctx.castBirth();
    if (!menu || !birth) return;
    setLagnaMenu({ ...menu, result: "loading" });
    try {
      const r = await invoke<LagnaTransit>("lagna_transit", {
        birth,
        varga: menu.code,
        base: menu.base,
      });
      setLagnaMenu((prev) => (prev ? { ...prev, result: r } : null));
    } catch (e) {
      ctx.setError(String(e));
      setLagnaMenu(null);
    }
  }

  function generateMixed() {
    // Persist the spec; the effect above resolves the chart via the backend.
    p.onConfig({ ...p.config, mixed: { base: mixedBase(), sub: mixedSub() } });
    setMixedOpen(false);
  }

  return (
    <Show when={ctx.chart()}>
      <Show when={vc()}>
        {(vcAcc) => (
          <div
            class="flex h-full w-full flex-col items-center"
            onContextMenu={(e) => {
              // Planet/house right-clicks are the chart's own (rotate); only the
              // background opens this menu.
              const t = e.target as Element;
              if (t.closest?.(".planet-text, .house-label, .ascendant-text")) return;
              e.preventDefault();
              const mx = p.config.mixed;
              setLagnaMenu({
                x: e.clientX,
                y: e.clientY,
                code: mx ? mx.sub : p.config.varga,
                base: mx?.base,
              });
            }}
          >
            <div class="mb-3 flex w-full items-stretch justify-start gap-2">
              <select
                class={`${SELECT} min-w-0 shrink`}
                value={selectValue()}
                onChange={(e) => {
                  const val = e.currentTarget.value;
                  if (val === "__custom__") {
                    setMixedOpen(true);
                  } else if (val !== "__mixed__") {
                    // A varga switch changes the longitudes, so drop the mixed
                    // override and the lagna rotation.
                    p.onConfig({ ...p.config, varga: val, mixed: null, lagna: null });
                  }
                }}
              >
                <For each={ctx.chart()!.vargas}>
                  {(o) => (
                    <option value={o.code} selected={o.code === selectValue()}>
                      {o.code} · {o.name}
                    </option>
                  )}
                </For>
                <Show when={p.config.mixed}>
                  {(m) => (
                    <option value="__mixed__" selected>
                      {mixedChart()?.code ?? m().sub}
                    </option>
                  )}
                </Show>
                <option value="__custom__">＋ Sub-division…</option>
              </select>
              {/* Chips about this chart, the dropdown's height: a non-default
                  varga method, and the rotated-lagna reset. */}
              <Show when={!p.config.mixed && ctx.vargaMethodCustom(p.config.varga)}>
                <span
                  class={`${CHIP} bg-accent-soft text-accent`}
                  title={`${ctx.vargaMethodLabel(p.config.varga)} (change in Calculation → Varga Methods)`}
                >
                  {ctx.vargaMethodAbbr(p.config.varga)}
                </span>
              </Show>
              <Show when={p.config.lagna != null}>
                <button
                  class={`${CHIP} bg-accent-soft text-accent hover:brightness-110`}
                  title={`Reset to natal lagna (${rashiOf(vcAcc().ascendant)})`}
                  onClick={() => p.onConfig({ ...p.config, lagna: null })}
                >
                  ⟲ {rashiOf(vcAcc().ascendant)} lagna
                </button>
              </Show>
              {/* Display toggles, joined as one group at the row's end. */}
              <div class="ml-auto flex shrink-0 overflow-hidden rounded-[9px] border border-line-strong bg-panel shadow-[0_1px_2px_rgba(0,0,0,0.06)]">
                {/* The circular wheel is whole-sign with bodies at their degrees,
                    so Bhava Chalit doesn't apply to it. */}
                <Show when={ctx.style() !== "circle"}>
                  <button
                    class={[TOGGLE, { [TOGGLE_ON]: p.config.chalit ?? false }]}
                    aria-pressed={p.config.chalit ? "true" : "false"}
                    title={`Toggle Bhava Chalit (house-cusp placement). Houses counted from the ${chalitRef().name} — change in Calculation → Houses → Reference.`}
                    onClick={() => p.onConfig({ ...p.config, chalit: !p.config.chalit })}
                  >
                    {p.config.chalit ? `Chalit · ${chalitRef().abbr}` : "Rasi"}
                  </button>
                </Show>
                <button
                  class={[TOGGLE, "border-l border-line-strong first:border-l-0", { [TOGGLE_ON]: showArudhas() }]}
                  aria-pressed={showArudhas() ? "true" : "false"}
                  title="Show bhava arudhas (A1..A12) on the wheel"
                  onClick={() => setShowArudhas(!showArudhas())}
                >
                  AP
                </button>
              </div>
            </div>
            <div ref={wheelWrap} class="flex min-h-0 w-full flex-1 items-center justify-center overflow-hidden">
              <VedicChart
                planets={shownPlanets(vcAcc()) as unknown as VedicChartProps["planets"]}
                ascendant={p.config.lagna ?? shownAscendant(vcAcc())}
                // ASC marker always sits at the real natal ascendant, even when the
                // chart is rotated to another lagna.
                lagnaMarker={shownAscendant(vcAcc())}
                ayanamsa={ctx.chart()!.ayanamsa}
                style={ctx.style()}
                planetDisplayMode={ctx.planetSymbols() ? "symbols" : "names"}
                showRetrograde={true}
                // Honor the Ketu position we compute per varga (nodes aren't always
                // opposite in divisional charts) instead of forcing Ketu = Rahu + 180°.
                allowKetuOverride={true}
                // Right-click a planet or house number to re-cast the chart from it
                // (view-from-any-lagna technique).
                onSelectLagna={(lon) => p.onConfig({ ...p.config, lagna: lon })}
                // Bhava Chalit: placed by the backend (above); the wheel's own
                // equal-house placement only for mixed charts.
                bhavaChalit={(p.config.chalit ?? false) && !bhava()}
                placements={placements(vcAcc())}
                details={labelDetails(vcAcc())}
                tags={labelTags(vcAcc())}
                rowSpacing={CHART_ROW_SPACING}
                ascendantDetails={
                  ctx.chartNakshatras()
                    ? nakshatraLabel(vcAcc().lagna.degreeInSign, vcAcc().lagna.nakshatra)
                    : undefined
                }
                // Bhava arudhas (A1..A12) as extra labelled markers on the wheel.
                customMarkers={
                  showArudhas()
                    ? (vcAcc().arudhas ?? []).map((a) => ({
                        label: a.name,
                        position:
                          ctx.arudhaMode() === "sign"
                            ? a.signLongitude
                            : ctx.arudhaMode() === "rao"
                              ? a.raoLongitude
                              : a.longitude,
                      }))
                    : undefined
                }
                width={wheelSize()}
                height={wheelSize()}
              />
            </div>

            {/* Right-click "when will lagna change sign" menu / result popover. */}
            <Portal>
              <Show when={lagnaMenu()}>
                {(m) => (
                  <>
                    <div class="fixed inset-0 z-[90]" onClick={() => setLagnaMenu(null)} />
                    <div
                      class="fixed z-[95] w-[260px] max-w-[80vw] rounded-lg border border-line-strong bg-panel p-3 text-[0.82rem] shadow-[var(--shadow)]"
                      style={{
                        left: `${Math.min(m().x, window.innerWidth - 280)}px`,
                        top: `${m().y}px`,
                      }}
                    >
                      <Show when={!m().result}>
                        <button
                          class="w-full rounded-md px-2 py-1 text-left font-semibold text-fg hover:bg-panel-2"
                          onClick={computeLagnaTransit}
                        >
                          ⏱ When will the {m().base ? `${m().code} of ${m().base}` : m().code} lagna change sign?
                        </button>
                      </Show>
                      <Show when={m().result === "loading"}>
                        <div class="px-2 py-1 text-muted">Computing…</div>
                      </Show>
                      <Show when={typeof m().result === "object"}>
                        {(() => {
                          const r = m().result as LagnaTransit;
                          return (
                            <div class="flex flex-col gap-1.5">
                              <div class="font-semibold text-accent">
                                {r.currentSign} lagna · {r.varga}
                              </div>
                              <div class="text-muted">
                                Entered <b class="text-fg">{fmtMinutes(r.minutesBefore)}</b> ago (from {r.prevSign})
                              </div>
                              <div class="text-muted">
                                → {r.nextSign} in <b class="text-fg">{fmtMinutes(r.minutesAfter)}</b>
                              </div>
                            </div>
                          );
                        })()}
                      </Show>
                    </div>
                  </>
                )}
              </Show>
            </Portal>

            {/* Custom sub-divisional (mixed) chart modal. */}
            <Portal>
              <Show when={mixedOpen()}>
                <div class="fixed inset-0 z-[100] flex items-start justify-center bg-black/40 overflow-y-auto pt-[12vh] pb-[6vh]">
                  <div class="flex w-[420px] max-w-[90vw] shrink-0 flex-col gap-[0.9rem] rounded-2xl border border-line-strong bg-panel p-6 shadow-[var(--shadow)]">
                    <h2 class="mb-1 text-[1.15rem] font-semibold">Custom sub-divisional chart</h2>
                    <p class="text-[0.82rem] text-muted">
                      Generate one divisional chart from another — e.g. the D10 of the D9.
                    </p>
                    <label class="block">
                      <span class={FIELD_LABEL}>Base chart</span>
                      <select class={`w-full ${SELECT}`} onChange={(e) => setMixedBase(e.currentTarget.value)}>
                        <For each={ctx.chart()?.vargas ?? []}>
                          {(o) => (
                            <option value={o.code} selected={o.code === mixedBase()}>
                              {o.code} · {o.name}
                            </option>
                          )}
                        </For>
                      </select>
                    </label>
                    <label class="block">
                      <span class={FIELD_LABEL}>Sub-division to generate</span>
                      <select class={`w-full ${SELECT}`} onChange={(e) => setMixedSub(e.currentTarget.value)}>
                        <For each={ctx.chart()?.vargas ?? []}>
                          {(o) => (
                            <option value={o.code} selected={o.code === mixedSub()}>
                              {o.code} · {o.name}
                            </option>
                          )}
                        </For>
                      </select>
                    </label>
                    <p class="text-[0.8rem] font-semibold text-accent">
                      {mixedSub()} of {mixedBase()}
                    </p>
                    <div class="mt-[0.4rem] flex justify-end gap-[0.65rem]">
                      <button type="button" class={BTN_SECONDARY} onClick={() => setMixedOpen(false)}>
                        Cancel
                      </button>
                      <button type="button" class={BTN_PRIMARY} onClick={generateMixed}>
                        Generate
                      </button>
                    </div>
                  </div>
                </div>
              </Show>
            </Portal>
          </div>
        )}
      </Show>
    </Show>
  );
}
