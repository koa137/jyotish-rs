import { For, Show, createSignal } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import { BTN_PRIMARY, BTN_SECONDARY, FIELD_LABEL, INPUT, PANEL, SELECT } from "./lib/ui";
import { zodiacSettingLabel } from "./lib/format";

type PlacementKind = "sign" | "degree" | "nakshatra" | "pada";
type Condition = {
  body: string; varga: string; kind: PlacementKind;
  target: string; pada: string; degreeFrom: string; degreeTo: string;
};
type EphemerisMatch = { startJd: number; endJd: number };

const PLANETS = ["Sun", "Moon", "Mars", "Mercury", "Jupiter", "Venus", "Saturn", "Rahu", "Ketu"];
const SIGNS = [
  ["Aries", "Mesha"], ["Taurus", "Vrishabha"], ["Gemini", "Mithuna"],
  ["Cancer", "Karka"], ["Leo", "Simha"], ["Virgo", "Kanya"],
  ["Libra", "Tula"], ["Scorpio", "Vrishchika"], ["Sagittarius", "Dhanu"],
  ["Capricorn", "Makara"], ["Aquarius", "Kumbha"], ["Pisces", "Meena"],
] as const;
const VARGAS = [["D1", "Rasi"], ["D2", "Hora"], ["D3", "Drekkana"], ["D4", "Chaturthamsa"],
  ["D7", "Saptamsa"], ["D9", "Navamsa"], ["D10", "Dasamsa"], ["D12", "Dwadasamsa"],
  ["D16", "Shodasamsa"], ["D20", "Vimsamsa"], ["D24", "Chaturvimsamsa"], ["D27", "Saptavimsamsa"],
  ["D30", "Trimsamsa"], ["D40", "Khavedamsa"], ["D45", "Akshavedamsa"], ["D60", "Shashtiamsa"]] as const;
const MAX_CONDITIONS = 6;

const currentYear = new Date().getFullYear();
const fmtJd = (jd: number) =>
  new Date((jd - 2440587.5) * 86_400_000).toLocaleString(undefined, {
    year: "numeric", month: "short", day: "numeric", hour: "2-digit", minute: "2-digit", second: "2-digit",
    timeZone: "UTC", timeZoneName: "short",
  });
const fmtDuration = (start: number, end: number) => {
  const hours = (end - start) * 24;
  return hours >= 48 ? `${(hours / 24).toFixed(1)} days` : hours >= 1 ? `${hours.toFixed(2)} hours` : hours >= 1 / 60 ? `${(hours * 60).toFixed(2)} minutes` : `${(hours * 3600).toFixed(1)} seconds`;
};

export function EphemerisSearch(props: { ayanamsa: string; node: string; nakshatras: string[]; vargaMethods: Record<string, number>; vargaMethodLabel: (code: string) => string }) {
  const [mode, setMode] = createSignal<"and" | "or">("and");
  const [conditions, setConditions] = createSignal<Condition[]>([{
    body: "Moon", varga: "D1", kind: "sign", target: "Aries", pada: "1", degreeFrom: "0", degreeTo: "1",
  }]);
  const [startDate, setStartDate] = createSignal(`${currentYear}-01-01`);
  const [endDate, setEndDate] = createSignal(`${currentYear}-12-31`);
  const [results, setResults] = createSignal<EphemerisMatch[] | null>(null);
  const [loading, setLoading] = createSignal(false);
  const [error, setError] = createSignal<string | null>(null);
  const [resultSummary, setResultSummary] = createSignal("");
  const [csvPath, setCsvPath] = createSignal<string | null>(null);

  const update = (index: number, patch: Partial<Condition>) =>
    setConditions(conditions().map((condition, at) => at === index ? { ...condition, ...patch } : condition));

  const changeKind = (index: number, kind: PlacementKind) =>
    update(index, { kind, target: kind === "sign" ? SIGNS[0][0] : kind === "degree" ? "*" : (props.nakshatras[0] ?? "") });

  const addCondition = () => setConditions([...conditions(), {
    body: "Sun", varga: "D1", kind: "sign", target: SIGNS[0][0], pada: "1", degreeFrom: "0", degreeTo: "1",
  }]);

  const removeCondition = (index: number) =>
    setConditions(conditions().length > 1 ? conditions().filter((_, at) => at !== index) : conditions());

  const settingsSummary = () => `${zodiacSettingLabel(props.ayanamsa)} · ${props.node} node · UTC`;
  const conditionSummary = (condition: Condition) => {
    const method = props.vargaMethodLabel(condition.varga);
    const placement = condition.kind === "degree"
      ? `${condition.target === "*" ? "any sign" : condition.target} ${condition.degreeFrom}–${condition.degreeTo}°`
      : condition.kind === "pada" ? `in ${condition.target} pada ${condition.pada}`
      : condition.kind === "nakshatra" ? `in nakshatra ${condition.target}` : `in ${condition.target}`;
    const label = `${condition.body} · ${condition.varga} ${placement}${method ? ` · ${method}` : ""}`;
    return label.replace(/,/g, ";");
  };

  async function search(e: SubmitEvent) {
    e.preventDefault();
    setLoading(true);
    setError(null);
    setResults(null);
    setCsvPath(null);
    try {
      const summary = `${conditions().map(conditionSummary).join(mode() === "and" ? " AND " : " OR ")} · ${settingsSummary()}`;
      const matches = await invoke<EphemerisMatch[]>("search_ephemeris", {
        input: {
          mode: mode(), startDate: startDate(), endDate: endDate(),
          ayanamsa: props.ayanamsa, node: props.node,
          conditions: conditions().map((condition) => ({
            body: condition.body, kind: condition.kind, target: condition.target,
            varga: condition.varga, method: props.vargaMethods[condition.varga] ?? 1,
            pada: condition.kind === "pada" ? Number(condition.pada) : null,
            degreeFrom: condition.kind === "degree" ? Number(condition.degreeFrom) : null,
            degreeTo: condition.kind === "degree" ? Number(condition.degreeTo) : null,
          })),
        },
      });
      setResults(matches);
      setResultSummary(summary);
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  }

  async function exportCsv() {
    setError(null);
    try {
      setCsvPath(await invoke<string>("export_ephemeris_csv", { summary: resultSummary(), matches: results() }));
    } catch (err) {
      setError(String(err));
    }
  }

  return (
    <section class="mx-auto flex w-full max-w-[1100px] flex-col gap-4">
      <form class={`flex flex-col gap-4 p-4 ${PANEL}`} onSubmit={search}>
        <div class="flex items-end gap-4">
          <Show when={conditions().length > 1}>
            <label>
              <span class={FIELD_LABEL}>Match</span>
              <select class={SELECT} value={mode()} onChange={(e) => setMode(e.currentTarget.value as "and" | "or")}>
                <option value="and">All conditions (AND)</option>
                <option value="or">Any condition (OR)</option>
              </select>
            </label>
          </Show>
        </div>
        <For each={conditions()}>{(condition, index) => (
          <div class="grid grid-cols-1 gap-3 rounded-lg border border-line bg-panel-2/40 p-3 sm:grid-cols-3 xl:grid-cols-6">
            <label>
              <span class={FIELD_LABEL}>Planet</span>
              <select class={SELECT} value={condition.body} onChange={(e) => update(index(), { body: e.currentTarget.value })}>
                <For each={PLANETS}>{(planet) => <option value={planet}>{planet}</option>}</For>
              </select>
            </label>
            <label>
              <span class={FIELD_LABEL}>Divisional chart</span>
              <select class={SELECT} value={condition.varga} onChange={(e) => update(index(), { varga: e.currentTarget.value })}>
                <For each={VARGAS}>{([code, name]) => <option value={code}>{code} · {name}</option>}</For>
              </select>
            </label>
            <label>
              <span class={FIELD_LABEL}>Placement</span>
              <select class={SELECT} value={condition.kind}
                onChange={(e) => changeKind(index(), e.currentTarget.value as PlacementKind)}>
                <option value="sign">Sign</option>
                <option value="degree">Degree range</option>
                <option value="nakshatra">Nakshatra</option>
                <option value="pada">Nakshatra pada</option>
              </select>
            </label>
            <label>
              <span class={FIELD_LABEL}>{condition.kind === "nakshatra" || condition.kind === "pada" ? "Nakshatra" : "Sign"}</span>
              <select class={SELECT} value={condition.target} onChange={(e) => update(index(), { target: e.currentTarget.value })}>
                <Show when={condition.kind === "sign" || condition.kind === "degree"}
                  fallback={<For each={props.nakshatras}>{(name) => <option value={name}>{name}</option>}</For>}>
                  <Show when={condition.kind === "degree"}><option value="*">Any sign</option></Show>
                  <For each={SIGNS}>{([english, sanskrit]) =>
                    <option value={english}>{english} / {sanskrit}</option>}</For>
                </Show>
              </select>
            </label>
            <Show when={condition.kind === "degree"}>
              <label><span class={FIELD_LABEL}>From degree in sign</span><input required type="number" min="0" max="29.99" step="0.01" class={INPUT} value={condition.degreeFrom} onInput={(e) => update(index(), { degreeFrom: e.currentTarget.value })} /></label>
              <label><span class={FIELD_LABEL}>Until degree in sign</span><input required type="number" min="0.01" max="30" step="0.01" class={INPUT} value={condition.degreeTo} onInput={(e) => update(index(), { degreeTo: e.currentTarget.value })} /></label>
            </Show>
            <Show when={condition.kind === "pada"}>
              <label>
                <span class={FIELD_LABEL}>Pada</span>
                <select class={SELECT} value={condition.pada} onChange={(e) => update(index(), { pada: e.currentTarget.value })}>
                  <For each={["1", "2", "3", "4"]}>{(pada) => <option value={pada}>{pada}</option>}</For>
                </select>
              </label>
            </Show>
            <button type="button" title="Remove this placement" class={`self-end ${BTN_SECONDARY}`}
              aria-label={`Remove condition ${index() + 1}`} hidden={conditions().length < 2}
              onClick={() => removeCondition(index())}>Remove</button>
          </div>
        )}</For>
        <div class="grid grid-cols-1 items-end gap-3 sm:grid-cols-3 xl:grid-cols-6">
          <Show when={conditions().length < MAX_CONDITIONS}>
            <button type="button" class={BTN_SECONDARY} onClick={addCondition}>+ Add placement</button>
          </Show>
          <label>
            <span class={FIELD_LABEL}>From</span>
            <input required type="date" class={INPUT} value={startDate()}
              onInput={(e) => setStartDate(e.currentTarget.value)} />
          </label>
          <label>
            <span class={FIELD_LABEL}>Through</span>
            <input required type="date" class={INPUT} value={endDate()}
              onInput={(e) => setEndDate(e.currentTarget.value)} />
          </label>
          <button type="submit" class={BTN_PRIMARY} disabled={loading() || conditions().some((c) => !c.target)}>
            {loading() ? "Searching..." : "Search"}
          </button>
        </div>
      </form>
      <p class="text-[0.78rem] text-muted">Placements are matched together (AND) or joined (OR) across planets and divisional charts. A nakshatra-pada placement matches the chosen quarter (1–4) of the body's divisional longitude within its nakshatra. Degrees are within the selected divisional sign; the end degree is excluded, and a range must be at least 0.01° wide. Results are limited to the selected UTC dates. Change divisional methods in View → Varga Methods.</p>

      <div class="flex items-center justify-between gap-3 text-[0.78rem] text-faint">
        <span>{results() ? resultSummary() : `${conditions().map(conditionSummary).join(mode() === "and" ? " AND " : " OR ")} · ${settingsSummary()}`}</span>
        <Show when={results()}>{(matches) => <span>{matches().length} intervals</span>}</Show>
      </div>
      <Show when={error()}>{(message) => <p class="text-[0.88rem] text-error">{message()}</p>}</Show>
      <Show when={csvPath()}>
        <p class="text-[0.78rem] text-muted">Exported CSV to <span class="break-all text-fg">{csvPath()}</span></p>
      </Show>
      <Show when={results()}>
        {(matches) => (
          <Show when={matches().length > 0}
            fallback={<p class="py-8 text-center text-muted">No matches in this range.</p>}>
            <div class={`overflow-x-auto ${PANEL}`}>
              <div class="flex items-center justify-between px-4 pt-3 text-[0.72rem] uppercase tracking-[0.04em] text-faint">
                <span>Results</span>
                <button type="button" class={`lowercase ${BTN_SECONDARY}`} onClick={exportCsv}>Export CSV</button>
              </div>
              <table class="w-full border-collapse text-left text-[0.86rem] tabular-nums">
                <thead class="bg-panel-2 text-[0.72rem] uppercase text-faint">
                  <tr>
                    <th class="border-b border-line px-4 py-2 font-semibold">From</th>
                    <th class="border-b border-line px-4 py-2 font-semibold">Until</th>
                    <th class="border-b border-line px-4 py-2 font-semibold">Duration</th>
                  </tr>
                </thead>
                <tbody>
                  <For each={matches()}>{(match) => (
                    <tr class="border-b border-line last:border-0">
                      <td class="px-4 py-2.5">{fmtJd(match.startJd)}</td>
                      <td class="px-4 py-2.5">{fmtJd(match.endJd)}</td>
                      <td class="px-4 py-2.5 text-muted">{fmtDuration(match.startJd, match.endJd)}</td>
                    </tr>
                  )}</For>
                </tbody>
              </table>
            </div>
          </Show>
        )}
      </Show>
    </section>
  );
}
