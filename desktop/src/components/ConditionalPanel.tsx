import { createSignal, createEffect, Show, For } from "solid-js";
import { latestOnly } from "../lib/latest";
import { invoke } from "@tauri-apps/api/core";
import type { BirthPayload, ConditionalAssessment, HouseRule, StrengthFactor } from "../lib/types";
import { CONTROL } from "../lib/ui";

const HOUSE_RULES: [HouseRule, string][] = [
  ["rao", "Sign, checked by degree (Rao)"],
  ["either", "Sign or chalit"],
  ["sign", "Whole sign only"],
  ["chalit", "Chalit only"],
];

const fmt = (n: number) => (n > 0 ? `+${n}` : `${n}`);

/** The labelled factors behind a score, one per line. */
function Factors(p: { factors: StrengthFactor[] }) {
  return (
    <ul class="mt-1 mb-1.5 ml-5 text-[0.72rem] leading-snug text-muted">
      <For each={p.factors}>
        {(f) => (
          <li class="flex justify-between gap-3">
            <span>{f.label}</span>
            <span class={["tabular-nums", { "text-accent": f.weight > 0, "text-error": f.weight < 0 }]}>
              {fmt(f.weight)}
            </span>
          </li>
        )}
      </For>
    </ul>
  );
}

/** Which conditional nakshatra dashas apply in the card's chart and how strong
 * their controlling planets are (PVR Rao's method), with the best seed. A
 * judgement aid: every score shows the factors it was built from. `onUse`
 * switches the card to the recommended dasha and seed. */
export function ConditionalPanel(p: {
  birth: BirthPayload;
  varga: string;
  houseRule: HouseRule;
  onHouseRule: (r: HouseRule) => void;
  onUse: (dasha: string, seed: string) => void;
}) {
  const [a, setA] = createSignal<ConditionalAssessment | null>(null);
  const latest = latestOnly();

  createEffect(
    () => [p.birth, p.varga, p.houseRule] as const,
    ([birth, varga, houseRule]) => {
      const isLatest = latest();
      invoke<ConditionalAssessment>("assess_conditional_dashas", { birth, varga, houseRule })
        .catch(() => null)
        .then((r) => isLatest() && setA(r));
    },
  );

  return (
    <Show when={a()}>
      {(r) => (
        <details class="mb-3 rounded-lg border border-line bg-panel-2 px-2.5 py-2">
          <summary class="cursor-pointer text-[0.74rem] font-semibold text-muted select-none">
            Conditional dashas ({p.varga}): <span class="text-accent">{r().recommended}</span>
            <span class="text-faint"> · from {r().recommendedSeed}</span>
          </summary>

          <div class="mt-2 mb-2 flex flex-wrap items-center gap-2">
            <select
              class={`cursor-pointer px-2 py-1 text-[0.72rem] ${CONTROL}`}
              title="How houses are reckoned, for the conditions and for kendras/trines from the Moon, lagna and Sun"
              onChange={(e) => p.onHouseRule(e.currentTarget.value as HouseRule)}
            >
              <For each={HOUSE_RULES}>
                {([id, label]) => (
                  <option value={id} selected={id === p.houseRule}>
                    {label}
                  </option>
                )}
              </For>
            </select>
            <button
              class="rounded-md bg-accent px-2.5 py-1 text-[0.72rem] font-semibold text-on-accent"
              onClick={() => p.onUse(r().recommended, r().recommendedSeed)}
            >
              Use {r().recommended} from {r().recommendedSeed}
            </button>
          </div>

          <p
            role="note"
            class="mb-2 rounded-md border border-line bg-accent/10 px-2 py-1.5 text-[0.7rem] leading-snug text-fg"
          >
            <b>Use your own judgement.</b> The strength scores for the controlling planets and the dasha seed are
            automated and can get it wrong. Read the factors and weigh the chart yourself before relying on the
            suggestion.
          </p>

          <p class="mb-1.5 text-[0.68rem] leading-snug text-faint">
            ✓ = condition met. A conditional dasha overrides Vimshottari when its controlling planet scores{" "}
            {r().threshold} or more. Click a row for the factors.
          </p>
          <ul>
            <For each={r().checks}>
              {(k) => (
                <li class={{ "opacity-55": !k.applies }}>
                  <details>
                    <summary
                      class={[
                        "flex cursor-pointer items-baseline gap-2 rounded px-1 py-[3px] text-[0.76rem] select-none hover:bg-panel",
                        { "ring-1 ring-accent": k.dasha === r().recommended },
                      ]}
                    >
                      <span class="w-3 text-accent">{k.applies ? "✓" : ""}</span>
                      <span class="flex-1 font-semibold text-fg">{k.dasha}</span>
                      <span class="text-faint">{k.controller}</span>
                      <span
                        class={[
                          "w-10 text-right font-semibold tabular-nums",
                          {
                            "text-accent": k.strength >= r().threshold,
                            "text-muted": k.strength < r().threshold,
                          },
                        ]}
                      >
                        {k.strength.toFixed(1)}
                      </span>
                    </summary>
                    <p class="mt-0.5 ml-5 text-[0.72rem] text-fg">{k.reason}</p>
                    <Factors factors={k.factors} />
                  </details>
                </li>
              )}
            </For>
          </ul>

          <p class="mt-2 mb-1 text-[0.7rem] font-semibold text-faint">Dasha seed</p>
          <ul>
            <For each={r().seeds}>
              {(s) => (
                <li>
                  <details>
                    <summary
                      class={[
                        "flex cursor-pointer items-baseline gap-2 rounded px-1 py-[3px] text-[0.76rem] select-none hover:bg-panel",
                        { "ring-1 ring-accent": s.seed === r().recommendedSeed },
                      ]}
                    >
                      <span class="flex-1 font-semibold text-fg">{s.seed}</span>
                      <span class="w-10 text-right font-semibold tabular-nums text-muted">{s.score.toFixed(1)}</span>
                    </summary>
                    <Factors factors={s.factors} />
                  </details>
                </li>
              )}
            </For>
          </ul>
        </details>
      )}
    </Show>
  );
}
