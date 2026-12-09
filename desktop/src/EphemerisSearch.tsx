import { nodeLabel } from "./lib/node";
import { For, Show, createSignal } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import { BTN_PRIMARY, FIELD_LABEL, INPUT, PANEL, SELECT_FIELD } from "./lib/ui";
import { zodiacSettingLabel } from "./lib/format";

type PlacementKind = "sign" | "nakshatra";
type EphemerisMatch = { startJd: number; endJd: number };

const PLANETS = ["Sun", "Moon", "Mars", "Mercury", "Jupiter", "Venus", "Saturn", "Rahu", "Ketu"];
const SIGNS = [
  ["Aries", "Mesha"],
  ["Taurus", "Vrishabha"],
  ["Gemini", "Mithuna"],
  ["Cancer", "Karka"],
  ["Leo", "Simha"],
  ["Virgo", "Kanya"],
  ["Libra", "Tula"],
  ["Scorpio", "Vrishchika"],
  ["Sagittarius", "Dhanu"],
  ["Capricorn", "Makara"],
  ["Aquarius", "Kumbha"],
  ["Pisces", "Meena"],
] as const;

const currentYear = new Date().getFullYear();
const fmtJd = (jd: number) =>
  new Date((jd - 2440587.5) * 86_400_000).toLocaleString(undefined, {
    year: "numeric",
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
    timeZone: "UTC",
    timeZoneName: "short",
  });
const fmtDuration = (start: number, end: number) => {
  const hours = (end - start) * 24;
  return hours >= 48 ? `${(hours / 24).toFixed(1)} days` : `${hours.toFixed(1)} hours`;
};

export function EphemerisSearch(props: {
  ayanamsa: string;
  node: string;
  nakshatras: string[];
  /** The Calculation menu's preferences, so results match a chart cast then. */
  calc: Record<string, number>;
  /** The open chart's place, the observer for topocentric positions/refraction. */
  place: { latitude: number; longitude: number } | null;
}) {
  const [body, setBody] = createSignal("Moon");
  const [kind, setKind] = createSignal<PlacementKind>("sign");
  const [target, setTarget] = createSignal("Aries");
  const [startDate, setStartDate] = createSignal(`${currentYear}-01-01`);
  const [endDate, setEndDate] = createSignal(`${currentYear}-12-31`);
  const [results, setResults] = createSignal<EphemerisMatch[] | null>(null);
  const [loading, setLoading] = createSignal(false);
  const [error, setError] = createSignal<string | null>(null);

  const changeKind = (next: PlacementKind) => {
    setKind(next);
    setTarget(next === "sign" ? SIGNS[0][0] : (props.nakshatras[0] ?? ""));
  };

  async function search(e: SubmitEvent) {
    e.preventDefault();
    setLoading(true);
    setError(null);
    setResults(null);
    try {
      setResults(
        await invoke<EphemerisMatch[]>("search_ephemeris", {
          input: {
            body: body(),
            kind: kind(),
            target: target(),
            startDate: startDate(),
            endDate: endDate(),
            ayanamsa: props.ayanamsa,
            node: props.node,
            calc: props.calc,
            latitude: props.place?.latitude ?? null,
            longitude: props.place?.longitude ?? null,
          },
        }),
      );
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  }

  return (
    <section class="mx-auto flex w-full max-w-[1100px] flex-col gap-4">
      <form class={`grid grid-cols-1 gap-3 p-4 sm:grid-cols-2 lg:grid-cols-6 ${PANEL}`} onSubmit={search}>
        <label>
          <span class={FIELD_LABEL}>Planet</span>
          <select class={`w-full ${SELECT_FIELD}`} value={body()} onChange={(e) => setBody(e.currentTarget.value)}>
            <For each={PLANETS}>{(planet) => <option value={planet}>{planet}</option>}</For>
          </select>
        </label>
        <label>
          <span class={FIELD_LABEL}>Placement</span>
          <select
            class={`w-full ${SELECT_FIELD}`}
            value={kind()}
            onChange={(e) => changeKind(e.currentTarget.value as PlacementKind)}
          >
            <option value="sign">Sign</option>
            <option value="nakshatra">Nakshatra</option>
          </select>
        </label>
        <label>
          <span class={FIELD_LABEL}>{kind() === "sign" ? "Sign" : "Nakshatra"}</span>
          <select class={`w-full ${SELECT_FIELD}`} value={target()} onChange={(e) => setTarget(e.currentTarget.value)}>
            <Show
              when={kind() === "sign"}
              fallback={<For each={props.nakshatras}>{(name) => <option value={name}>{name}</option>}</For>}
            >
              <For each={SIGNS}>
                {([english, sanskrit]) => (
                  <option value={english}>
                    {english} / {sanskrit}
                  </option>
                )}
              </For>
            </Show>
          </select>
        </label>
        <label>
          <span class={FIELD_LABEL}>From</span>
          <input
            required
            type="date"
            class={INPUT}
            value={startDate()}
            onInput={(e) => setStartDate(e.currentTarget.value)}
          />
        </label>
        <label>
          <span class={FIELD_LABEL}>Through</span>
          <input
            required
            type="date"
            class={INPUT}
            value={endDate()}
            onInput={(e) => setEndDate(e.currentTarget.value)}
          />
        </label>
        <button type="submit" class={`${BTN_PRIMARY} self-end`} disabled={loading() || !target()}>
          {loading() ? "Searching..." : "Search"}
        </button>
      </form>

      <div class="flex items-center justify-between gap-3 text-[0.78rem] text-faint">
        <span>
          {zodiacSettingLabel(props.ayanamsa)} / {nodeLabel(props.node)} node / UTC
        </span>
        <Show when={results()}>{(matches) => <span>{matches().length} intervals</span>}</Show>
      </div>
      <Show when={error()}>{(message) => <p class="text-[0.88rem] text-error">{message()}</p>}</Show>
      <Show when={results()}>
        {(matches) => (
          <Show
            when={matches().length > 0}
            fallback={<p class="py-8 text-center text-muted">No matches in this range.</p>}
          >
            <div class={`overflow-x-auto ${PANEL}`}>
              <table class="w-full border-collapse text-left text-[0.86rem] tabular-nums">
                <thead class="bg-panel-2 text-[0.72rem] uppercase text-faint">
                  <tr>
                    <th class="border-b border-line px-4 py-2 font-semibold">From</th>
                    <th class="border-b border-line px-4 py-2 font-semibold">Until</th>
                    <th class="border-b border-line px-4 py-2 font-semibold">Duration</th>
                  </tr>
                </thead>
                <tbody>
                  <For each={matches()}>
                    {(match) => (
                      <tr class="border-b border-line last:border-0">
                        <td class="px-4 py-2.5">{fmtJd(match.startJd)}</td>
                        <td class="px-4 py-2.5">{fmtJd(match.endJd)}</td>
                        <td class="px-4 py-2.5 text-muted">{fmtDuration(match.startJd, match.endJd)}</td>
                      </tr>
                    )}
                  </For>
                </tbody>
              </table>
            </div>
          </Show>
        )}
      </Show>
    </section>
  );
}
