import { For, Show, createSignal } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import type { City } from "./lib/types";
import { BTN_PRIMARY, FIELD_LABEL, INPUT, PANEL, SELECT } from "./lib/ui";

type SearchMode = "interval" | "daily";
type PlacementKind = "sign" | "nakshatra";
type EphemerisMatch = { startJd: number; endJd: number };

const PLANETS = ["Sun", "Moon", "Mars", "Mercury", "Jupiter", "Venus", "Saturn", "Rahu", "Ketu"];
const BODIES = ["Lagna", ...PLANETS];
const VARGAS = [
  ["D1", "Rasi"], ["D2", "Hora"], ["D3", "Drekkana"], ["D4", "Chaturthamsa"],
  ["D7", "Saptamsa"], ["D9", "Navamsa"], ["D10", "Dasamsa"], ["D12", "Dwadasamsa"],
  ["D16", "Shodasamsa"], ["D20", "Vimsamsa"], ["D24", "Chaturvimsamsa"],
  ["D27", "Saptavimsamsa"], ["D30", "Trimsamsa"], ["D40", "Khavedamsa"],
  ["D45", "Akshavedamsa"], ["D60", "Shashtiamsa"],
] as const;
const SIGNS = [
  ["Aries", "Mesha"], ["Taurus", "Vrishabha"], ["Gemini", "Mithuna"],
  ["Cancer", "Karka"], ["Leo", "Simha"], ["Virgo", "Kanya"],
  ["Libra", "Tula"], ["Scorpio", "Vrishchika"], ["Sagittarius", "Dhanu"],
  ["Capricorn", "Makara"], ["Aquarius", "Kumbha"], ["Pisces", "Meena"],
] as const;

const currentYear = new Date().getFullYear();
const fmtJd = (jd: number, timeZone = "UTC") =>
  new Date((jd - 2440587.5) * 86_400_000).toLocaleString(undefined, {
    year: "numeric", month: "short", day: "numeric", hour: "2-digit", minute: "2-digit",
    timeZone, timeZoneName: "short",
  });
const fmtDuration = (start: number, end: number) => {
  const hours = (end - start) * 24;
  return hours >= 48 ? `${(hours / 24).toFixed(1)} days` : `${hours.toFixed(1)} hours`;
};

type EphemerisSearchProps = {
  ayanamsa: string;
  node: string;
  nakshatras: string[];
  vargaMethods: Record<string, number>;
  place: string;
  time: string;
  timezone: string;
  latitude: number;
  longitude: number;
};

export function EphemerisSearch(props: EphemerisSearchProps) {
  const [mode, setMode] = createSignal<SearchMode>("interval");
  const [body, setBody] = createSignal("Moon");
  const [varga, setVarga] = createSignal("D1");
  const [kind, setKind] = createSignal<PlacementKind>("sign");
  const [target, setTarget] = createSignal("Aries");
  const [startDate, setStartDate] = createSignal(`${currentYear}-01-01`);
  const [endDate, setEndDate] = createSignal(`${currentYear}-12-31`);
  const [place, setPlace] = createSignal(props.place);
  const [time, setTime] = createSignal(props.time);
  const [timezone, setTimezone] = createSignal(props.timezone);
  const [latitude, setLatitude] = createSignal(props.latitude);
  const [longitude, setLongitude] = createSignal(props.longitude);
  const [suggestions, setSuggestions] = createSignal<City[]>([]);
  const [intervals, setIntervals] = createSignal<EphemerisMatch[] | null>(null);
  const [dates, setDates] = createSignal<number[] | null>(null);
  const [loading, setLoading] = createSignal(false);
  const [error, setError] = createSignal<string | null>(null);
  let cityTimer: ReturnType<typeof setTimeout> | undefined;

  const clearResults = () => {
    setIntervals(null);
    setDates(null);
  };
  const changeMode = (next: SearchMode) => {
    if (next === "interval" && body() === "Lagna") setBody("Moon");
    setMode(next);
    clearResults();
  };
  const changeKind = (next: PlacementKind) => {
    setKind(next);
    setTarget(next === "sign" ? SIGNS[0][0] : (props.nakshatras[0] ?? ""));
    clearResults();
  };
  const onPlaceInput = (value: string) => {
    setPlace(value);
    if (cityTimer) clearTimeout(cityTimer);
    if (value.trim().length < 2) {
      setSuggestions([]);
      return;
    }
    cityTimer = setTimeout(async () => {
      try {
        setSuggestions(await invoke<City[]>("search_cities", { query: value, limit: 8 }));
      } catch {
        setSuggestions([]);
      }
    }, 180);
  };
  const selectCity = (city: City) => {
    setPlace(city.label);
    setTimezone(city.timezone);
    setLatitude(city.latitude);
    setLongitude(city.longitude);
    setSuggestions([]);
  };

  async function search(e: SubmitEvent) {
    e.preventDefault();
    setLoading(true);
    setError(null);
    clearResults();
    try {
      if (mode() === "interval") {
        setIntervals(await invoke<EphemerisMatch[]>("search_ephemeris", {
          input: {
            body: body(), kind: kind(), target: target(), startDate: startDate(), endDate: endDate(),
            ayanamsa: props.ayanamsa, node: props.node,
          },
        }));
      } else {
        setDates(await invoke<number[]>("search_chart_dates", {
          input: {
            body: body(), kind: kind(), target: target(), varga: varga(),
            vargaMethod: props.vargaMethods[varga()] ?? 1,
            startDate: startDate(), endDate: endDate(), time: time(), timezone: timezone(),
            latitude: latitude(), longitude: longitude(), ayanamsa: props.ayanamsa, node: props.node,
          },
        }));
      }
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  }

  return (
    <section class="mx-auto flex w-full max-w-[1180px] flex-col gap-4">
      <form class={`grid grid-cols-1 gap-3 p-4 sm:grid-cols-2 lg:grid-cols-4 xl:grid-cols-7 ${PANEL}`} onSubmit={search}>
        <label>
          <span class={FIELD_LABEL}>Search</span>
          <select class={`w-full ${SELECT}`} value={mode()}
            onChange={(e) => changeMode(e.currentTarget.value as SearchMode)}>
            <option value="interval">Exact intervals</option>
            <option value="daily">Daily chart</option>
          </select>
        </label>
        <label>
          <span class={FIELD_LABEL}>Body</span>
          <select class={`w-full ${SELECT}`} value={body()} onChange={(e) => setBody(e.currentTarget.value)}>
            <For each={mode() === "daily" ? BODIES : PLANETS}>{(name) => <option value={name}>{name}</option>}</For>
          </select>
        </label>
        <Show when={mode() === "daily"}>
          <label>
            <span class={FIELD_LABEL}>Chart</span>
            <select class={`w-full ${SELECT}`} value={varga()} onChange={(e) => setVarga(e.currentTarget.value)}>
              <For each={VARGAS}>{([code, name]) => <option value={code}>{code} {name}</option>}</For>
            </select>
          </label>
        </Show>
        <label>
          <span class={FIELD_LABEL}>Placement</span>
          <select class={`w-full ${SELECT}`} value={kind()}
            onChange={(e) => changeKind(e.currentTarget.value as PlacementKind)}>
            <option value="sign">Sign</option>
            <option value="nakshatra">Nakshatra</option>
          </select>
        </label>
        <label>
          <span class={FIELD_LABEL}>{kind() === "sign" ? "Sign" : "Nakshatra"}</span>
          <select class={`w-full ${SELECT}`} value={target()} onChange={(e) => setTarget(e.currentTarget.value)}>
            <Show when={kind() === "sign"}
              fallback={<For each={props.nakshatras}>{(name) => <option value={name}>{name}</option>}</For>}>
              <For each={SIGNS}>{([english, sanskrit]) =>
                <option value={english}>{english} / {sanskrit}</option>}</For>
            </Show>
          </select>
        </label>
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
        <Show when={mode() === "daily"}>
          <label class="relative sm:col-span-2">
            <span class={FIELD_LABEL}>Place</span>
            <input required class={INPUT} type="text" value={place()}
              onInput={(e) => onPlaceInput(e.currentTarget.value)} autocomplete="off" />
            <Show when={suggestions().length > 0}>
              <ul class="absolute inset-x-0 top-full z-20 mt-1 max-h-[240px] overflow-y-auto rounded-lg border border-line-strong bg-panel p-1 shadow-[var(--shadow)]">
                <For each={suggestions()}>{(city) => (
                  <li>
                    <button type="button"
                      class="flex w-full cursor-pointer items-baseline justify-between gap-3 rounded-md px-2 py-1.5 text-left text-[0.84rem] hover:bg-panel-2"
                      onClick={() => selectCity(city)}>
                      <span>{city.label}</span>
                      <span class="whitespace-nowrap text-[0.72rem] text-muted">{city.timezone}</span>
                    </button>
                  </li>
                )}</For>
              </ul>
            </Show>
          </label>
          <label>
            <span class={FIELD_LABEL}>Local time</span>
            <input required type="time" step="1" class={INPUT} value={time()}
              onInput={(e) => setTime(e.currentTarget.value)} />
          </label>
          <label>
            <span class={FIELD_LABEL}>Time zone</span>
            <input required class={INPUT} value={timezone()} onInput={(e) => setTimezone(e.currentTarget.value)} />
          </label>
          <label>
            <span class={FIELD_LABEL}>Latitude</span>
            <input required type="number" min="-90" max="90" step="any" class={INPUT} value={latitude()}
              onInput={(e) => setLatitude(e.currentTarget.valueAsNumber)} />
          </label>
          <label>
            <span class={FIELD_LABEL}>Longitude</span>
            <input required type="number" min="-180" max="180" step="any" class={INPUT} value={longitude()}
              onInput={(e) => setLongitude(e.currentTarget.valueAsNumber)} />
          </label>
        </Show>
        <button type="submit" class={`${BTN_PRIMARY} self-end`} disabled={loading() || !target()}>
          {loading() ? "Searching..." : "Search"}
        </button>
      </form>

      <div class="flex flex-wrap items-center justify-between gap-3 text-[0.78rem] text-faint">
        <span>
          {props.ayanamsa} ayanamsa / {props.node} node / {mode() === "interval" ? "UTC" : `${varga()} at ${time()} ${timezone()} / ${place()}`}
        </span>
        <Show when={mode() === "interval" ? intervals() : dates()}>{(matches) =>
          <span>{matches().length} {mode() === "interval" ? "intervals" : "dates"}</span>}
        </Show>
      </div>
      <Show when={error()}>{(message) => <p class="text-[0.88rem] text-error">{message()}</p>}</Show>
      <Show when={mode() === "interval" && intervals()}>
        <Show when={intervals()!.length > 0}
          fallback={<p class="py-8 text-center text-muted">No matches in this range.</p>}>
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
                <For each={intervals()!}>{(match) => (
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
      </Show>
      <Show when={mode() === "daily" && dates()}>
        <Show when={dates()!.length > 0}
          fallback={<p class="py-8 text-center text-muted">No matches in this range.</p>}>
          <div class={PANEL}>
            <table class="w-full border-collapse text-left text-[0.86rem] tabular-nums">
              <thead class="bg-panel-2 text-[0.72rem] uppercase text-faint">
                <tr><th class="border-b border-line px-4 py-2 font-semibold">Local date and time</th></tr>
              </thead>
              <tbody>
                <For each={dates()!}>{(jd) => (
                  <tr class="border-b border-line last:border-0">
                    <td class="px-4 py-2.5">{fmtJd(jd, timezone())}</td>
                  </tr>
                )}</For>
              </tbody>
            </table>
          </div>
        </Show>
      </Show>
    </section>
  );
}
