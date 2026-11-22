import { For, Show } from "solid-js";
import type { JSX } from "@solidjs/web";
import type { GrahaOptions } from "../lib/types";
import { SELECT } from "../lib/ui";

/** JHora's options for the graha dashas that have them: Moola (which of the
 * lagna, Moon and Sun may seed it; the moolatrikona correction), Naisargika
 * (whose antardasas to drop) and Tara (Rath's or Parasara's definition, the
 * direction, and the dasa sesham). Unset values are JHora's defaults. */
export function GrahaOptionsPanel(p: {
  system: string;
  value: GrahaOptions;
  onChange: (o: GrahaOptions) => void;
}): JSX.Element {
  const set = (patch: Partial<GrahaOptions>) => p.onChange({ ...p.value, ...patch });
  const check = (label: string, on: boolean, patch: (v: boolean) => Partial<GrahaOptions>) => (
    <label class="col-span-2 flex items-center gap-2">
      <input type="checkbox" checked={on} onChange={(e) => set(patch(e.currentTarget.checked))} />
      <span class="text-[0.72rem] text-muted">{label}</span>
    </label>
  );
  const v = () => p.value;
  const selectClass = `w-full ${SELECT}`;
  return (
    <Show when={["Moola", "Naisargika", "Tara"].includes(p.system)}>
      <details class="mb-3">
        <summary class="cursor-pointer text-[0.72rem] font-semibold text-faint select-none">
          ⚙ {p.system} dasa options
        </summary>
        <div class="mt-2 grid grid-cols-2 gap-2 rounded-lg border border-line bg-panel-2 p-2 text-[0.72rem]">
          <Show when={p.system === "Moola"}>
            {check("Use lagna as a candidate for starting Moola dasa", v().moolaLagna ?? true, (x) => ({
              moolaLagna: x,
            }))}
            {check("Use Moon as a candidate for starting Moola dasa", v().moolaMoon ?? true, (x) => ({ moolaMoon: x }))}
            {check("Use Sun as a candidate for starting Moola dasa", v().moolaSun ?? true, (x) => ({ moolaSun: x }))}
            <label class="col-span-2 flex flex-col gap-1">
              <span class="text-[0.68rem] text-faint">
                A planet in its moolatrikona: correction subtracted from its Vimsottari years
              </span>
              <select
                class={selectClass}
                onChange={(e) => set({ moolaZeroCorrection: e.currentTarget.value === "zero" })}
              >
                <option value="twelve" selected={!v().moolaZeroCorrection}>
                  Twelve years
                </option>
                <option value="zero" selected={!!v().moolaZeroCorrection}>
                  Zero years
                </option>
              </select>
            </label>
          </Show>
          <Show when={p.system === "Naisargika"}>
            <p class="col-span-2 text-faint">
              Antardasas of planets in the 7th from the dasa lord weigh 1/7, conjoined ½, 4th/8th ¼ and 5th/9th ⅓.
            </p>
            {check("Mahadasa lord has no antardasa", v().naisargikaNoLordAntar ?? true, (x) => ({
              naisargikaNoLordAntar: x,
            }))}
            {check("Planets in 3rd and 10th from dasa lord have no antardasas", !!v().naisargikaNo310, (x) => ({
              naisargikaNo310: x,
            }))}
            {check(
              "Planets in 2nd, 6th, 11th and 12th from dasa lord have no antardasas",
              !!v().naisargikaNo261112,
              (x) => ({ naisargikaNo261112: x }),
            )}
          </Show>
          <Show when={p.system === "Tara"}>
            <label class="col-span-2 flex flex-col gap-1">
              <span class="text-[0.68rem] text-faint">Which definition of Tara dasa?</span>
              <select class={selectClass} onChange={(e) => set({ taraDefinition: e.currentTarget.value })}>
                <For
                  each={
                    [
                      ["rath", "Pt Sanjay Rath's teaching"],
                      ["parasara", "Parasara's definition"],
                    ] as const
                  }
                >
                  {([id, label]) => (
                    <option value={id} selected={(v().taraDefinition ?? "rath") === id}>
                      {label}
                    </option>
                  )}
                </For>
              </select>
            </label>
            <Show when={(v().taraDefinition ?? "rath") === "rath"}>
              {check(
                "Use nakshatra (savya/apasavya) to reckon direction, instead of sign (odd/even)",
                !!v().taraNakshatraDirection,
                (x) => ({ taraNakshatraDirection: x }),
              )}
              <label class="col-span-2 flex flex-col gap-1">
                <span class="text-[0.68rem] text-faint">How is dasa sesham applied to the first dasa?</span>
                <select class={selectClass} onChange={(e) => set({ taraSesham: e.currentTarget.value })}>
                  <For
                    each={
                      [
                        ["none", "No dasa sesham"],
                        ["moon", "Dasa sesham from Moon like in Vimsottari dasa"],
                        ["reversed", "Dasa sesham from Moon, but in reverse for apasavya nakshatras"],
                      ] as const
                    }
                  >
                    {([id, label]) => (
                      <option value={id} selected={(v().taraSesham ?? "moon") === id}>
                        {label}
                      </option>
                    )}
                  </For>
                </select>
              </label>
            </Show>
          </Show>
        </div>
      </details>
    </Show>
  );
}
