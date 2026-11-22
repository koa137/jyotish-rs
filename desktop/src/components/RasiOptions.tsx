import { For, Show } from "solid-js";
import type { JSX } from "@solidjs/web";
import type { RasiOverrides, RasiStrengths } from "../lib/types";
import { SELECT } from "../lib/ui";

const SIGNS = [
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
const SHORT = ["Ar", "Ta", "Ge", "Cn", "Le", "Vi", "Li", "Sc", "Sg", "Cp", "Aq", "Pi"];
const EXCEPTIONS: [string, string][] = [
  ["none", "No exception"],
  ["saturn", "Saturn exception"],
  ["ketu", "Ketu exception"],
];
const exceptionLabel = (e: string) => EXCEPTIONS.find(([v]) => v === e)?.[1] ?? e;

/** JHora's rasi dasa options: the rulers of Aquarius and Scorpio, the sign the
 * dasas start from, and for each pair of opposite signs the stronger one and
 * its Saturn/Ketu exception. "Computed" keeps the chart's own value. */
export function RasiOptions(p: {
  system: string;
  /** Chara dasa's seed from the tripod of life (kept apart from the strengths). */
  charaSeed?: string;
  onCharaSeed: (seed: string | undefined) => void;
  computed: RasiStrengths;
  value: RasiOverrides;
  onChange: (o: RasiOverrides) => void;
}): JSX.Element {
  const set = (patch: Partial<RasiOverrides>) => p.onChange({ ...p.value, ...patch });
  const pairAt = <T,>(list: (T | null)[] | undefined, i: number): T | null => list?.[i] ?? null;
  const withPair = <T,>(list: (T | null)[] | undefined, i: number, v: T | null) => {
    const out: (T | null)[] = Array.from({ length: 6 }, (_, k) => list?.[k] ?? null);
    out[i] = v;
    return out;
  };
  const changed = () =>
    Object.values(p.value).some((v) => (Array.isArray(v) ? v.some((x) => x !== null) : v !== undefined && v !== null));
  // The pair's stronger sign as it stands (chosen or computed).
  const strongerOf = (i: number) => pairAt(p.value.stronger, i) ?? p.computed.stronger[i];

  const selectClass = `w-full ${SELECT}`;
  return (
    <details class="mb-3">
      <summary class="cursor-pointer text-[0.72rem] font-semibold text-faint select-none">
        ⚙ Rasi dasa options{changed() ? " (changed)" : ""}
      </summary>
      <div class="mt-2 grid grid-cols-2 gap-2 rounded-lg border border-line bg-panel-2 p-2 text-[0.72rem]">
        <Show when={p.system === "Chara"}>
          <label class="col-span-2 flex flex-col gap-1">
            <span class="text-[0.68rem] text-faint">Choose the dasa seed from the tripod of life</span>
            <select
              class={selectClass}
              onChange={(e) => p.onCharaSeed(e.currentTarget.value === "Lagna" ? undefined : e.currentTarget.value)}
            >
              <For each={["Lagna", "Sun", "Moon"]}>
                {(b) => (
                  <option value={b} selected={(p.charaSeed ?? "Lagna") === b}>
                    {b}
                  </option>
                )}
              </For>
            </select>
          </label>
        </Show>
        <label class="flex flex-col gap-1">
          <span class="text-[0.68rem] text-faint">Lord of Aquarius</span>
          <select class={selectClass} onChange={(e) => set({ aquariusLord: e.currentTarget.value || undefined })}>
            <option value="" selected={!p.value.aquariusLord}>
              Computed ({p.computed.aquariusLord})
            </option>
            <For each={["Saturn", "Rahu"]}>
              {(g) => (
                <option value={g} selected={p.value.aquariusLord === g}>
                  {g}
                </option>
              )}
            </For>
          </select>
        </label>
        <label class="flex flex-col gap-1">
          <span class="text-[0.68rem] text-faint">Lord of Scorpio</span>
          <select class={selectClass} onChange={(e) => set({ scorpioLord: e.currentTarget.value || undefined })}>
            <option value="" selected={!p.value.scorpioLord}>
              Computed ({p.computed.scorpioLord})
            </option>
            <For each={["Mars", "Ketu"]}>
              {(g) => (
                <option value={g} selected={p.value.scorpioLord === g}>
                  {g}
                </option>
              )}
            </For>
          </select>
        </label>
        <Show when={p.computed.startable}>
          <label class="flex flex-col gap-1">
            <span class="text-[0.68rem] text-faint">Start dasas from</span>
            <select
              class={selectClass}
              onChange={(e) => {
                const v = e.currentTarget.value;
                set(v === "" ? { start: undefined, startException: undefined } : { start: Number(v) });
              }}
            >
              <option value="" selected={p.value.start === undefined}>
                The default
              </option>
              <For each={SIGNS}>
                {(s, i) => (
                  <option value={i()} selected={p.value.start === i()}>
                    {s}
                  </option>
                )}
              </For>
            </select>
          </label>
          <label class={["flex flex-col gap-1", { "opacity-50": p.value.start === undefined }]}>
            <span class="text-[0.68rem] text-faint">Does Saturn or Ketu exception apply?</span>
            <select
              class={selectClass}
              disabled={p.value.start === undefined}
              onChange={(e) => set({ startException: e.currentTarget.value || undefined })}
            >
              <option value="" selected={!p.value.startException}>
                <Show when={p.value.start !== undefined} fallback="Computed">
                  Computed ({exceptionLabel(p.computed.exceptions[p.value.start!])})
                </Show>
              </option>
              <For each={EXCEPTIONS}>
                {([v, label]) => (
                  <option value={v} selected={p.value.startException === v}>
                    {label}
                  </option>
                )}
              </For>
            </select>
          </label>
        </Show>
        <For each={[0, 1, 2, 3, 4, 5]}>
          {(i) => (
            <div class="col-span-2 grid grid-cols-[6.5rem_1fr_1fr] items-center gap-2">
              <span class="text-[0.68rem] text-faint">
                Stronger of {SHORT[i]} &amp; {SHORT[i + 6]}
              </span>
              <select
                class={selectClass}
                onChange={(e) => {
                  const v = e.currentTarget.value;
                  set({ stronger: withPair(p.value.stronger, i, v === "" ? null : Number(v)) });
                }}
              >
                <option value="" selected={pairAt(p.value.stronger, i) === null}>
                  Computed ({SIGNS[p.computed.stronger[i]]})
                </option>
                <For each={[i, i + 6]}>
                  {(s) => (
                    <option value={s} selected={pairAt(p.value.stronger, i) === s}>
                      {SIGNS[s]}
                    </option>
                  )}
                </For>
              </select>
              <select
                class={selectClass}
                title={`Exception of ${SIGNS[strongerOf(i)]}`}
                onChange={(e) => {
                  const v = e.currentTarget.value;
                  set({ exceptions: withPair(p.value.exceptions, i, v === "" ? null : v) });
                }}
              >
                <option value="" selected={pairAt(p.value.exceptions, i) === null}>
                  Computed ({exceptionLabel(p.computed.exceptions[strongerOf(i)])})
                </option>
                <For each={EXCEPTIONS}>
                  {([v, label]) => (
                    <option value={v} selected={pairAt(p.value.exceptions, i) === v}>
                      {label}
                    </option>
                  )}
                </For>
              </select>
            </div>
          )}
        </For>
        <div class="col-span-2 flex justify-end">
          <button
            class="rounded-md border border-line px-2 py-0.5 text-[0.7rem] text-muted hover:text-fg disabled:opacity-40"
            disabled={!changed()}
            onClick={() => p.onChange({})}
          >
            Reset to computed
          </button>
        </div>
      </div>
    </details>
  );
}
