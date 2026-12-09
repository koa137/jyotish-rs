import { createSignal, createEffect, createMemo, Show, For } from "solid-js";
import { latestOnly } from "../lib/latest";
import { rasiOverridesFor, storedRasiOverrides } from "../lib/rasiOverrides";
import type { JSX } from "@solidjs/web";
import { invoke } from "@tauri-apps/api/core";
import type {
  BirthPayload,
  DashaSpan,
  DashaOpts,
  GrahaOptions,
  RasiMahaSpan,
  RasiOverrides,
  RasiStrengths,
  HouseRule,
} from "../lib/types";
import { SELECT } from "../lib/ui";
import { useChart } from "../chart/ChartContext";
import { DashaNode, DASHA_LEVELS } from "../components/DashaNode";
import { DashaList } from "../components/DashaList";
import { flattenRasi, pageOf, type DashaRow } from "../lib/dashaList";
import { RasiDashaNode } from "../components/RasiDashaNode";
import { createOpenPaths, childPath, periodKey } from "../lib/openPaths";
import { ConditionalPanel } from "../components/ConditionalPanel";
import { RasiOptions } from "../components/RasiOptions";
import { GrahaOptionsPanel } from "../components/GrahaOptions";

/** The Jaimini rasi (sign-based) dasha systems, shown when the card is in Rasi
 * mode, grouped as JHora does. With [`OTHER_GROUPS`] this mirrors the backend
 * `list_rasi_dashas`. */
const RASI_GROUPS: { label: string; systems: string[] }[] = [
  {
    label: "Phalita (general)",
    systems: [
      "Narayana",
      "Chara",
      "Chara (K.N. Rao)",
      "Chara (Iranganti, male)",
      "Chara (Iranganti, female)",
      "Lagnamsaka",
      "Padanathamsa",
      "Sudasa",
      "Drig",
      "Lagna Kendradi",
      "AK Kendradi",
      "Paryaya (D-6)",
      "Trikona",
      "Yogardha",
      "Kalachakra",
      "Sudarsana Chakra",
    ],
  },
  {
    label: "Ayur (longevity)",
    systems: [
      "Shoola",
      "Niryana Shoola",
      "Navamsa",
      "Varnada",
      "Brahma",
      "Sthira",
      "Mandooka (D-11)",
      "Mandooka (K.N. Rao)",
    ],
  },
];

/** Dashas that are neither nakshatra- nor sign-based, shown in Other mode:
 * JHora's graha dashas and the tithi/yoga/karana ones. Annual charts add
 * Patyayini (lagna + planets by degree). They share the two-level display. */
const OTHER_GROUPS: { label: string; systems: string[] }[] = [
  {
    label: "Graha",
    systems: ["Naisargika", "Moola", "Tara", "AK Kendradi Graha", "Karaka", "Kaala", "Chakra"],
  },
  {
    label: "Tithi, yoga & karana",
    systems: ["Tithi Ashtottari", "Tithi Yogini", "Yoga Vimsottari", "Karana Chaturaseeti"],
  },
];
const ANNUAL_OTHER_GROUPS = [...OTHER_GROUPS, { label: "Annual", systems: ["Patyayini"] }];
const OTHER_SYSTEMS = new Set(ANNUAL_OTHER_GROUPS.flatMap((g) => g.systems));
/** Other dashas reckoned from time rather than a chart (no divisional chart). */
const TIME_BASED = new Set([
  "Kaala",
  "Tithi Ashtottari",
  "Tithi Yogini",
  "Yoga Vimsottari",
  "Karana Chaturaseeti",
  "Patyayini",
]);

/** A dasha panel's persisted state: the chosen scheme and its JHora-style
 * options (starting point, divisional chart, seed, antizodiacal). */
export type DashaCardConfig = {
  system?: string;
  startingPoint?: string;
  varga?: string;
  seed?: string;
  backward?: boolean;
  /** JHora's antardasa order (0..5). */
  antarOrder?: number;
  /** Reckon everything antizodiacally (Vimshottari only). */
  antizodiacal?: boolean;
  /** Consolidate the whole cycle into this many days. Normally left unset: an
   * annual chart (TP) supplies it through the chart context instead. */
  annualDays?: number | null;
  /** "nakshatra" (default), "rasi" (Jaimini sign-based dashas) or "other"
   * (graha and tithi/yoga/karana dashas). */
  mode?: "nakshatra" | "rasi" | "other";
  /** Selected dasha system in Other mode. */
  otherSystem?: string;
  /** The divisional chart rasi dashas run on (default D1). */
  rasiVarga?: string;
  /** The divisional chart the Other tab's chart-based dashas run on. */
  otherVarga?: string;
  /** JHora's Moola / Naisargika / Tara dasa options. */
  grahaOptions?: GrahaOptions;
  /** Chara dasa's seed from the tripod of life: "Lagna" (default), "Sun", "Moon". */
  charaSeed?: string;
  /** Hand-set strengths per rasi dasha system (JHora's rasi dasa options). */
  rasiOverrides?: Record<string, RasiOverrides>;
  /** Selected rasi dasha system (Narayana / Chara) when `mode` is "rasi". */
  rasiSystem?: string;
  /** How the conditional-dasha assessment reckons house-based conditions. */
  houseRule?: HouseRule;
  /** Tajaka charts: where the seed comes from — "mudda" (default; the natal
   * seed progressed one nakshatra per completed year), "natal", or "annual"
   * (the annual chart's own). Ignored elsewhere. */
  seedSource?: "mudda" | "natal" | "annual";
};

const SEED_SOURCES = [
  ["mudda", "Mudda", "Natal seed progressed one nakshatra per completed year (JHora's Mudda dasa)"],
  ["natal", "Natal", "The natal chart's seed, unprogressed"],
  ["annual", "Annual", "The annual chart's own seed"],
] as const;

/** JHora's nakshatra dasa starting points, in its order: [value, label]. */
const STARTING_POINTS: [string, string][] = [
  ["Moon", "Janma tara (Moon)"],
  ["Utpanna", "Utpanna tara (5th star)"],
  ["Kshema", "Kshema tara (4th star)"],
  ["Aadhaana", "Aadhaana tara (8th star)"],
  ["Lagna", "Lagna sphuta"],
  ["Maandi", "Maandi sphuta"],
  ["Gulika", "Gulika sphuta"],
  ["Sookshma Trisphuta", "Triphuta (sookshma)"],
  ["Sun", "Surya sphuta (Sun)"],
  ["Mars", "Kuja sphuta (Mars)"],
  ["Mercury", "Budha sphuta (Mercury)"],
  ["Jupiter", "Guru sphuta (Jupiter)"],
  ["Venus", "Sukra sphuta (Venus)"],
  ["Saturn", "Sani sphuta (Saturn)"],
  ["Rahu", "Rahu sphuta (Rahu)"],
  ["Ketu", "Ketu sphuta (Ketu)"],
  ["Bhrigu Bindu", "Bhrigu Bindu"],
  ["Indu Lagna", "Indu Lagna"],
  ["Pranapada", "Pranapada"],
];

/** JHora's antardasa orders, for mahadashas A..H and the antardasas of F. */
const ANTAR_ORDERS = [
  "F, G, H, A, B… (from the dasa lord, forward)",
  "F, E, D, C, B… (from the dasa lord, backward)",
  "G, H, A, B, C… (from the next lord, forward)",
  "G, F, E, D, C… (from the next lord, backward)",
  "E, F, G, H, A… (from the previous lord, forward)",
  "E, D, C, B, A… (from the previous lord, backward)",
];

/** The dasha card: a dasha-type selector, JHora-style options (starting point,
 * divisional chart, seed, antizodiacal), and a drill-down tree — all computed
 * for the shared chart's cast birth. Driven by a per-card `config` object
 * (persisted) and the shared `ChartContext`. */
export function DashaCard(p: { config: DashaCardConfig; onConfig: (c: DashaCardConfig) => void }): JSX.Element {
  const ctx = useChart();

  const forType = (name: string) => ctx.dashaList().find((d) => d.name === name);
  const dashaType = createMemo(() => p.config.system ?? "Vimshottari");
  const start = createMemo(() => p.config.startingPoint ?? "Moon");
  const varga = createMemo(() => p.config.varga ?? "D1");
  const seed = createMemo(() => p.config.seed ?? forType(dashaType())?.seed ?? "Ashwini");
  // The scheme's own counting direction (Dwadasottari counts back).
  const backward = createMemo(() => forType(dashaType())?.backward ?? false);
  const antarOrder = createMemo(() => p.config.antarOrder ?? 0);
  const antizodiacal = createMemo(() => dashaType() === "Vimshottari" && (p.config.antizodiacal ?? false));

  // Expanded rows, kept across recomputes so rectifying doesn't collapse the tree.
  const openNakshatra = createOpenPaths();
  const openRasi = createOpenPaths();
  // The mahadashas with the request that produced them. Open rows expand their
  // sub-periods with this request, never the card's newer one: while a changed
  // dasha type is still loading, the old rows must not ask the new scheme to
  // expand a lord it doesn't have.
  const [nakshatraDasha, setNakshatraDasha] = createSignal<{
    req: { birth: BirthPayload; dasha: string; opts: DashaOpts };
    mahas: DashaSpan[];
  } | null>(null);
  const mahadashas = () => nakshatraDasha()?.mahas ?? [];
  const [rasiMahas, setRasiMahas] = createSignal<RasiMahaSpan[]>([]);

  // Cards saved before the Other tab kept these systems under Rasi.
  const savedOther = () => p.config.mode === "rasi" && OTHER_SYSTEMS.has(p.config.rasiSystem ?? "");
  const mode = createMemo(() => (savedOther() ? "other" : (p.config.mode ?? "nakshatra")));
  const rasiSystem = createMemo(() =>
    p.config.rasiSystem && !OTHER_SYSTEMS.has(p.config.rasiSystem) ? p.config.rasiSystem : "Narayana",
  );
  const otherSystem = createMemo(() => p.config.otherSystem ?? (savedOther() ? p.config.rasiSystem! : "Naisargika"));
  // The system shown by the two-level (rasi/other) display.
  const signSystem = () => (mode() === "other" ? otherSystem() : rasiSystem());
  // Hand-set strengths apply to the Rasi tab's dashas only.
  const overrides = (): RasiOverrides | undefined => {
    if (mode() !== "rasi") return undefined;
    return rasiOverridesFor(p.config.rasiOverrides?.[rasiSystem()], rasiSystem(), p.config.charaSeed);
  };
  // The chart the two-level display runs on: the Rasi tab's choice, or the
  // Other tab's for its chart-based dashas.
  const rasiVarga = () =>
    mode() === "rasi"
      ? (p.config.rasiVarga ?? "D1")
      : TIME_BASED.has(otherSystem())
        ? "D1"
        : (p.config.otherVarga ?? "D1");
  const grahaOptions = () => (mode() === "other" ? (p.config.grahaOptions ?? {}) : {});
  const [strengths, setStrengths] = createSignal<RasiStrengths | null>(null);
  const strengthsReq = latestOnly();
  createEffect(
    () => [ctx.castBirth(), mode(), rasiSystem(), rasiVarga()] as const,
    ([birth, m, system, varga]) => {
      if (!birth || m !== "rasi") return strengthsReq.cancel();
      const isLatest = strengthsReq();
      invoke<RasiStrengths>("rasi_dasha_strengths", { birth, system, varga })
        .catch(() => null)
        .then((s) => isLatest() && setStrengths(s));
    },
  );

  const seedSource = () => (ctx.mudda?.() ? (p.config.seedSource ?? "mudda") : "annual");
  const opts = (): DashaOpts => {
    const m = ctx.mudda?.();
    const src = seedSource();
    return {
      startingPoint: start(),
      varga: varga(),
      seed: seed(),
      backward: backward(),
      antarOrder: antarOrder(),
      antizodiacal: antizodiacal(),
      annualDays: p.config.annualDays ?? ctx.annualDays?.() ?? null,
      seedBirth: m && src !== "annual" ? m.natal : null,
      seedShift: m && src === "mudda" ? m.years : 0,
    };
  };
  const condition = () => forType(dashaType())?.condition ?? "";

  // The backend requests, built where the reads are tracked; the effects
  // below only send them.
  const nakshatraRequest = () => {
    const birth = ctx.castBirth();
    return birth ? { birth, dasha: dashaType(), opts: opts() } : null;
  };
  const rasiRequest = () => {
    const birth = ctx.castBirth();
    if (!birth || mode() === "nakshatra") return null;
    const annualDays = ctx.annualDays?.() ?? null;
    return signSystem() === "Patyayini"
      ? { cmd: "get_patyayini", args: { birth, annualDays } }
      : {
          cmd: "get_rasi_dasha",
          args: {
            birth,
            system: signSystem(),
            annualDays,
            overrides: overrides() ?? null,
            varga: rasiVarga(),
            grahaOptions: grahaOptions(),
          },
        };
  };

  function selectDasha(name: string, startingPoint?: string) {
    const d = forType(name);
    p.onConfig({
      ...p.config,
      system: name,
      seed: d?.seed ?? seed(),
      backward: d?.backward ?? backward(),
      ...(startingPoint ? { startingPoint } : {}),
    });
  }

  // Recompute the rasi dasha when the chart or the selected system changes.
  const rasiReq = latestOnly();
  createEffect(rasiRequest, (req) => {
    if (!req) return rasiReq.cancel();
    const isLatest = rasiReq();
    invoke<RasiMahaSpan[]>(req.cmd, req.args)
      .catch(() => [])
      .then((m) => isLatest() && setRasiMahas(m));
  });

  // Recompute whenever the birth (chart) or any dasha option changes —
  // including the initial load.
  const nakshatraReq = latestOnly();
  createEffect(nakshatraRequest, (req) => {
    if (!req) return nakshatraReq.cancel();
    const isLatest = nakshatraReq();
    invoke<DashaSpan[]>("get_dasha", req)
      .catch(() => [])
      .then((mahas) => isLatest() && setNakshatraDasha({ req, mahas }));
  });
  // If the scheme list arrives after mount, sync the seed/backward for the
  // current type (only if the card hasn't stored explicit values yet).
  const filledConfig = createMemo(() => {
    const d = forType(dashaType());
    if (!d || (p.config.seed !== undefined && p.config.backward !== undefined)) return null;
    return { ...p.config, seed: p.config.seed ?? d.seed, backward: p.config.backward ?? d.backward };
  });
  createEffect(
    filledConfig,
    (c) => {
      if (c) p.onConfig(c);
    },
    { defer: true },
  );

  return (
    <Show when={ctx.castBirth()}>
      {(birth) => (
        <section class="px-1.5 pt-1.5 pb-3">
          {/* Nakshatra / Rasi (Jaimini) / Other dasha mode — segmented pill toggle. */}
          <div class="mb-3 flex justify-center">
            <div class="inline-flex rounded-full border border-line bg-panel-2 p-[3px]">
              <For
                each={
                  [
                    ["nakshatra", "Nakshatra"],
                    ["rasi", "Rasi"],
                    ["other", "Other"],
                  ] as const
                }
              >
                {([id, label]) => (
                  <button
                    class={[
                      "rounded-full px-4 py-1 text-[0.78rem] font-semibold transition-colors duration-150",
                      {
                        "bg-accent text-white shadow-[var(--shadow)]": mode() === id,
                        "text-muted hover:text-fg": mode() !== id,
                      },
                    ]}
                    onClick={() =>
                      p.onConfig({
                        ...p.config,
                        mode: id,
                        // Settle a pre-Other card's system into the right tab.
                        ...(savedOther() ? { otherSystem: otherSystem(), rasiSystem: rasiSystem() } : {}),
                      })
                    }
                  >
                    {label}
                  </button>
                )}
              </For>
            </div>
          </div>

          <Show
            when={mode() === "nakshatra"}
            fallback={
              <>
                <div class="mb-3 flex flex-wrap items-center gap-2">
                  <select
                    class={`font-semibold ${SELECT}`}
                    onChange={(e) =>
                      p.onConfig(
                        mode() === "other"
                          ? { ...p.config, mode: "other", otherSystem: e.currentTarget.value }
                          : { ...p.config, rasiSystem: e.currentTarget.value },
                      )
                    }
                  >
                    <For
                      each={
                        mode() === "other" ? (ctx.annualDays?.() ? ANNUAL_OTHER_GROUPS : OTHER_GROUPS) : RASI_GROUPS
                      }
                    >
                      {(g) => (
                        <optgroup label={g.label}>
                          <For each={g.systems}>
                            {(s) => (
                              <option value={s} selected={s === signSystem()}>
                                {s}
                              </option>
                            )}
                          </For>
                        </optgroup>
                      )}
                    </For>
                  </select>
                  <Show
                    when={
                      (mode() === "rasi" && strengths()?.anyChart) ||
                      (mode() === "other" && !TIME_BASED.has(otherSystem()))
                    }
                  >
                    <select
                      class={SELECT}
                      title="The divisional chart the dasha runs on"
                      onChange={(e) =>
                        p.onConfig(
                          mode() === "other"
                            ? { ...p.config, mode: "other", otherVarga: e.currentTarget.value }
                            : { ...p.config, rasiVarga: e.currentTarget.value },
                        )
                      }
                    >
                      <For each={ctx.chart()?.vargas ?? []}>
                        {(o) => (
                          <option value={o.code} selected={o.code === rasiVarga()}>
                            {o.code} · {o.name}
                          </option>
                        )}
                      </For>
                    </select>
                  </Show>
                  <span class="text-[0.7rem] text-faint">click a maha to drill down</span>
                </div>
                <Show when={mode() === "rasi" && strengths()}>
                  {(s) => (
                    <RasiOptions
                      system={rasiSystem()}
                      charaSeed={p.config.charaSeed}
                      onCharaSeed={(charaSeed) => p.onConfig({ ...p.config, charaSeed })}
                      computed={s()}
                      value={rasiOverridesFor(p.config.rasiOverrides?.[rasiSystem()], rasiSystem(), undefined) ?? {}}
                      onChange={(o) =>
                        p.onConfig({
                          ...p.config,
                          rasiOverrides: { ...p.config.rasiOverrides, [rasiSystem()]: storedRasiOverrides(o) },
                        })
                      }
                    />
                  )}
                </Show>
                <Show when={mode() === "other"}>
                  <GrahaOptionsPanel
                    system={otherSystem()}
                    value={p.config.grahaOptions ?? {}}
                    onChange={(grahaOptions) => p.onConfig({ ...p.config, mode: "other", grahaOptions })}
                  />
                </Show>
                <Show
                  when={ctx.dashaView?.style() === "list"}
                  fallback={
                    <ul>
                      <For each={rasiMahas()} keyed={periodKey}>
                        {(m, i) => (
                          <RasiDashaNode
                            node={m()}
                            level={0}
                            path={childPath("", i(), m().lord)}
                            openPaths={openRasi}
                          />
                        )}
                      </For>
                    </ul>
                  }
                >
                  <DashaList
                    maxDepth={2}
                    source={rasiMahas().length ? rasiMahas() : null}
                    load={async (depth, anchorJd, count, backward) =>
                      pageOf(flattenRasi(rasiMahas(), depth), anchorJd, count, backward)
                    }
                  />
                </Show>
              </>
            }
          >
            <div class="mb-3 flex flex-wrap items-center gap-2">
              <select class={`font-semibold ${SELECT}`} onChange={(e) => selectDasha(e.currentTarget.value)}>
                <For each={ctx.dashaList()}>
                  {(d) => (
                    <option value={d.name} selected={d.name === dashaType()}>
                      {d.name}
                    </option>
                  )}
                </For>
              </select>
              <span
                class="rounded-md bg-accent-soft px-2 py-1 text-[0.72rem] font-semibold text-accent"
                title="Divisional chart used for this dasha (change in options below)"
              >
                {varga()}
                {start() !== "Moon" ? ` · from ${start()}` : ""}
              </span>
              {/* Flag when this dasha's varga uses a non-default calculation method. */}
              <Show when={ctx.vargaMethodCustom(varga())}>
                <span
                  class="rounded-md bg-accent-soft px-2 py-1 text-[0.72rem] font-semibold text-accent"
                  title={`${ctx.vargaMethodLabel(varga())} (change in Calculation → Varga Methods)`}
                >
                  {ctx.vargaMethodAbbr(varga())}
                </span>
              </Show>
              <span class="text-[0.7rem] text-faint">click to drill down</span>
            </div>
            {/* Tajaka: where the seed comes from (Mudda by default). */}
            <Show when={ctx.mudda?.()}>
              <div class="mb-3 flex items-center gap-2">
                <span class="text-[0.68rem] text-faint">Seed</span>
                <div class="inline-flex rounded-lg border border-line bg-panel-2 p-[2px]">
                  <For each={SEED_SOURCES}>
                    {([id, label, title]) => (
                      <button
                        class={[
                          "rounded-md px-2.5 py-0.5 text-[0.74rem] font-semibold",
                          {
                            "bg-accent text-white": seedSource() === id,
                            "text-muted hover:text-fg": seedSource() !== id,
                          },
                        ]}
                        title={title}
                        onClick={() => p.onConfig({ ...p.config, seedSource: id })}
                      >
                        {label}
                      </button>
                    )}
                  </For>
                </div>
              </div>
            </Show>
            <Show when={condition()}>
              <p class="mt-[-0.35rem] mb-[0.85rem] text-[0.78rem] leading-snug text-muted">{condition()}</p>
            </Show>
            <ConditionalPanel
              birth={birth()}
              varga={varga()}
              houseRule={p.config.houseRule ?? "rao"}
              onHouseRule={(houseRule) => p.onConfig({ ...p.config, houseRule })}
              onUse={(dasha, seedPoint) => selectDasha(dasha, seedPoint)}
            />

            <details class="mb-3">
              <summary class="cursor-pointer text-[0.72rem] font-semibold text-faint select-none">
                ⚙ Nakshatra dasha options
              </summary>
              <div class="mt-2 grid grid-cols-2 gap-2 rounded-lg border border-line bg-panel-2 p-2">
                <label class="flex flex-col gap-1">
                  <span class="text-[0.68rem] text-faint">Starting point</span>
                  <select
                    class={`w-full ${SELECT}`}
                    onChange={(e) => p.onConfig({ ...p.config, startingPoint: e.currentTarget.value })}
                  >
                    <For each={STARTING_POINTS}>
                      {([value, label]) => (
                        <option value={value} selected={value === start()}>
                          {label}
                        </option>
                      )}
                    </For>
                  </select>
                </label>
                <label class="flex flex-col gap-1">
                  <span class="text-[0.68rem] text-faint">Divisional chart</span>
                  <select
                    class={`w-full ${SELECT}`}
                    onChange={(e) => p.onConfig({ ...p.config, varga: e.currentTarget.value })}
                  >
                    <For each={ctx.chart()?.vargas ?? []}>
                      {(o) => (
                        <option value={o.code} selected={o.code === varga()}>
                          {o.code} · {o.name}
                        </option>
                      )}
                    </For>
                  </select>
                </label>
                <label class="flex flex-col gap-1">
                  <span class="text-[0.68rem] text-faint">Seed nakshatra</span>
                  <select
                    class={`w-full ${SELECT}`}
                    onChange={(e) => p.onConfig({ ...p.config, seed: e.currentTarget.value })}
                  >
                    <For each={ctx.nakshatras()}>
                      {(n) => (
                        <option value={n} selected={n === seed()}>
                          {n}
                        </option>
                      )}
                    </For>
                  </select>
                </label>
                <label class="col-span-2 flex flex-col gap-1">
                  <span class="text-[0.68rem] text-faint">Antardasa order (antardasas of F, mahadashas A..H)</span>
                  <select
                    class={`w-full ${SELECT}`}
                    onChange={(e) => p.onConfig({ ...p.config, antarOrder: Number(e.currentTarget.value) })}
                  >
                    <For each={ANTAR_ORDERS}>
                      {(label, i) => (
                        <option value={i()} selected={i() === antarOrder()}>
                          {label}
                        </option>
                      )}
                    </For>
                  </select>
                </label>
                <label
                  class={["col-span-2 flex items-center gap-2", { "opacity-50": dashaType() !== "Vimshottari" }]}
                  title="JHora applies this to Vimshottari only"
                >
                  <input
                    type="checkbox"
                    checked={antizodiacal()}
                    disabled={dashaType() !== "Vimshottari"}
                    onChange={(e) => p.onConfig({ ...p.config, antizodiacal: e.currentTarget.checked })}
                  />
                  <span class="text-[0.72rem] text-muted">Reckon everything antizodiacally (Vimshottari only)</span>
                </label>
              </div>
            </details>
            <Show
              when={ctx.dashaView?.style() === "list"}
              fallback={
                <ul>
                  <For each={mahadashas()} keyed={periodKey}>
                    {(m, i) => (
                      <DashaNode
                        node={m()}
                        level={0}
                        path={childPath("", i(), m().lord)}
                        openPaths={openNakshatra}
                        birth={nakshatraDasha()!.req.birth}
                        dasha={nakshatraDasha()!.req.dasha}
                        opts={nakshatraDasha()!.req.opts}
                      />
                    )}
                  </For>
                </ul>
              }
            >
              <DashaList
                maxDepth={DASHA_LEVELS.length}
                source={nakshatraDasha()?.req ?? null}
                load={(depth, anchorJd, count, backward) => {
                  const r = nakshatraDasha()!.req;
                  return invoke<DashaRow[]>("dasha_window", {
                    birth: r.birth,
                    dasha: r.dasha,
                    opts: r.opts,
                    depth,
                    anchorJd,
                    count,
                    backward,
                  });
                }}
              />
            </Show>
          </Show>
        </section>
      )}
    </Show>
  );
}
