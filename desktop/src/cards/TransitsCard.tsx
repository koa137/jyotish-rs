import { For, Show, createResource, createSignal, onCleanup, onMount, type JSX } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import { VedicChart, type VedicChartProps } from "vedic-astrology-chart-solid";
import { INPUT } from "../lib/ui";
import { useChart } from "../chart/ChartContext";
import type { TransitResponse, City } from "../lib/types";

/** Which sign anchors the wheel's 1st house. */
type Ref = "moon" | "asc" | "transit";
const REFS: { key: Ref; label: string }[] = [
  { key: "moon", label: "Moon" },
  { key: "asc", label: "Lagna" },
  { key: "transit", label: "Transit Asc" },
];

const pad = (n: number) => String(n).padStart(2, "0");

/** The current instant expressed as civil `{ date, time }` in `zone` — an IANA
 * name (via Intl) or a fixed ±HH:MM offset. Falls back to the browser's local
 * wall clock for anything unrecognised. Keeps "Now" honest when the transit
 * location's zone differs from the machine's. */
function nowInZone(zone: string): { date: string; time: string } {
  const fixed = /^([+-])(\d{1,2}):(\d{2})$/.exec(zone.trim());
  if (fixed) {
    const mins = (fixed[1] === "-" ? -1 : 1) * (Number(fixed[2]) * 60 + Number(fixed[3]));
    const shifted = new Date(Date.now() + mins * 60_000);
    return {
      date: `${shifted.getUTCFullYear()}-${pad(shifted.getUTCMonth() + 1)}-${pad(shifted.getUTCDate())}`,
      time: `${pad(shifted.getUTCHours())}:${pad(shifted.getUTCMinutes())}`,
    };
  }
  try {
    const parts = new Intl.DateTimeFormat("en-CA", {
      timeZone: zone,
      year: "numeric", month: "2-digit", day: "2-digit",
      hour: "2-digit", minute: "2-digit", hour12: false,
    }).formatToParts(new Date());
    const get = (t: string) => parts.find((p) => p.type === t)!.value;
    return { date: `${get("year")}-${get("month")}-${get("day")}`, time: `${get("hour")}:${get("minute")}` };
  } catch {
    const d = new Date();
    return {
      date: `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`,
      time: `${pad(d.getHours())}:${pad(d.getMinutes())}`,
    };
  }
}

const ORDINAL = ["1st", "2nd", "3rd", "4th", "5th", "6th", "7th", "8th", "9th", "10th", "11th", "12th"];
const fmtDeg = (d: number) => `${Math.floor(d)}°${String(Math.floor((d % 1) * 60)).padStart(2, "0")}'`;

/** Gochara (transits) at a chosen moment: each graha's transit sign, its house
 * from the natal Moon (classical reference) and lagna, the favorable/vedha
 * verdict, and the natal ashtakavarga support of the transited sign. */
export function TransitsCard(): JSX.Element {
  const ctx = useChart();
  // Location for the transit: defaults to the natal chart's place/coords/zone.
  // The zone reads the entered date/time; the coords give the transit ascendant.
  const b0 = ctx.castBirth();
  const [placeLabel, setPlaceLabel] = createSignal(ctx.place());
  const [lat, setLat] = createSignal(b0?.latitude ?? 0);
  const [lon, setLon] = createSignal(b0?.longitude ?? 0);
  const [zone, setZone] = createSignal(b0?.timezone ?? "+00:00");
  const init = nowInZone(zone());
  const [date, setDate] = createSignal(init.date);
  const [time, setTime] = createSignal(init.time);
  const [suggestions, setSuggestions] = createSignal<City[]>([]);
  const [ref, setRef] = createSignal<Ref>("moon");

  // Size the (square) wheel to the card width, lightly capped so the table
  // still fits below (the card scrolls if not).
  let wheelWrap!: HTMLDivElement;
  const [wheelSize, setWheelSize] = createSignal(360);
  onMount(() => {
    const ro = new ResizeObserver(() => {
      setWheelSize(Math.round(Math.max(240, Math.min(wheelWrap.clientWidth, 620))));
    });
    ro.observe(wheelWrap);
    onCleanup(() => ro.disconnect());
  });

  const refLongitude = (d: TransitResponse): number =>
    ref() === "asc" ? d.natalLagnaLongitude : ref() === "transit" ? d.transitLagnaLongitude : d.natalMoonLongitude;

  let searchTimer: ReturnType<typeof setTimeout> | undefined;
  const onPlaceInput = (v: string) => {
    setPlaceLabel(v);
    clearTimeout(searchTimer);
    if (v.trim().length < 2) return setSuggestions([]);
    searchTimer = setTimeout(async () => {
      setSuggestions(await invoke<City[]>("search_cities", { query: v, limit: 8 }));
    }, 180);
  };
  const selectCity = (c: City) => {
    setPlaceLabel(c.label);
    setLat(c.latitude);
    setLon(c.longitude);
    setZone(c.timezone);
    setSuggestions([]);
  };

  const now = () => {
    const n = nowInZone(zone());
    setDate(n.date);
    setTime(n.time);
  };

  const [data] = createResource(
    () => {
      const b = ctx.castBirth();
      return b ? { b, date: date(), time: time(), zone: zone(), lat: lat(), lon: lon() } : null;
    },
    async ({ b, date, time, zone, lat, lon }) => {
      const [year, month, day] = date.split("-").map(Number);
      const [hour, minute] = time.split(":").map(Number);
      if (![year, month, day, hour, minute].every(Number.isFinite)) return null;
      return await invoke<TransitResponse>("transit_chart", {
        natal: b,
        at: { year, month, day, hour, minute, second: 0, timezone: zone, latitude: lat, longitude: lon },
      });
    },
  );

  return (
    <div class="flex h-full w-full flex-col overflow-auto">
      <div class="relative mb-2">
        <input
          class={`${INPUT} w-full`}
          type="text"
          value={placeLabel()}
          placeholder="Transit location (city)"
          onInput={(e) => onPlaceInput(e.currentTarget.value)}
        />
        <Show when={suggestions().length}>
          <div class="absolute z-10 mt-1 max-h-48 w-full overflow-auto rounded-md border border-line-strong bg-panel shadow-[var(--shadow)]">
            <For each={suggestions()}>
              {(c) => (
                <button
                  class="flex w-full items-center justify-between gap-2 px-2.5 py-1.5 text-left text-[0.78rem] hover:bg-panel-2"
                  onClick={() => selectCity(c)}
                >
                  <span class="truncate">{c.label}</span>
                  <span class="whitespace-nowrap text-[0.68rem] text-faint">{c.timezone}</span>
                </button>
              )}
            </For>
          </div>
        </Show>
      </div>
      <div class="mb-2 flex flex-wrap items-center gap-2">
        <input class={`${INPUT} w-[9rem]`} type="date" value={date()} onInput={(e) => setDate(e.currentTarget.value)} />
        <input class={`${INPUT} w-[6rem]`} type="time" value={time()} onInput={(e) => setTime(e.currentTarget.value)} />
        <button
          class="rounded-md border border-line px-2 py-1 text-[0.78rem] text-fg hover:border-accent hover:text-accent"
          onClick={now}
        >
          Now
        </button>
        <Show when={data()}>
          {(d) => (
            <span class="text-[0.66rem] text-faint">
              Transit Asc {d().transitLagnaRashi} {fmtDeg(d().transitLagnaDegree)} · from natal Moon in{" "}
              {d().natalMoonRashi}
            </span>
          )}
        </Show>
      </div>
      <Show when={data()}>
        {(d) => (
          <div class="mb-2 flex flex-col items-center gap-1.5">
            {/* Which sign anchors the wheel's 1st house. */}
            <div class="flex overflow-hidden rounded-md border border-line-strong text-[0.72rem]">
              <For each={REFS}>
                {(r, i) => (
                  <button
                    class="px-2.5 py-0.5"
                    classList={{
                      "bg-accent text-white": ref() === r.key,
                      "text-muted": ref() !== r.key,
                      "border-l border-line-strong": i() > 0,
                    }}
                    title={`Wheel from the ${r.label}`}
                    onClick={() => setRef(r.key)}
                  >
                    {r.label}
                  </button>
                )}
              </For>
            </div>
            <div ref={wheelWrap} class="flex w-full justify-center">
              <VedicChart
                planets={d().planets as unknown as VedicChartProps["planets"]}
                ascendant={refLongitude(d())}
                lagnaMarker={refLongitude(d())}
                ayanamsa={d().ayanamsa}
                style={ctx.style()}
                planetDisplayMode="names"
                showRetrograde={true}
                allowKetuOverride={true}
                width={wheelSize()}
                height={wheelSize()}
              />
            </div>
          </div>
        )}
      </Show>
      <Show when={data()} fallback={<p class="p-2 text-[0.78rem] text-faint">Cast a chart to see transits.</p>}>
        {(d) => (
          <table class="w-full border-collapse text-[0.74rem]">
            <thead>
              <tr class="[&>th]:px-1.5 [&>th]:py-1 [&>th]:text-left [&>th]:font-semibold [&>th]:text-faint">
                <th>Graha</th>
                <th>Sign</th>
                <th title="House from the natal Moon">Moon</th>
                <th title="House from the natal lagna">Asc</th>
                <th>Gochara</th>
                <th title="Sarvashtakavarga bindus of the transited sign">SAV</th>
                <th title="This graha's own bindus in the transited sign">BAV</th>
              </tr>
            </thead>
            <tbody>
              <For each={d().rows}>
                {(r) => (
                  <tr class="[&>td]:border-t [&>td]:border-line [&>td]:px-1.5 [&>td]:py-1 hover:bg-panel-2">
                    <td class="font-semibold text-muted">
                      {r.graha}
                      <Show when={r.retrograde}><span class="text-accent"> ℞</span></Show>
                    </td>
                    <td class="whitespace-nowrap tabular-nums">{r.rashi} {fmtDeg(r.degreeInSign)}</td>
                    <td class="tabular-nums text-muted">{ORDINAL[r.houseFromMoon - 1]}</td>
                    <td class="tabular-nums text-muted">{ORDINAL[r.houseFromLagna - 1]}</td>
                    <td>
                      <span
                        classList={{
                          "text-emerald-500": r.favorable && !r.obstructed,
                          "text-faint": !r.favorable,
                          "line-through": r.obstructed,
                        }}
                      >
                        {r.favorable ? "favorable" : "unfavorable"}
                      </span>
                      <Show when={r.obstructed}>
                        <span class="text-faint"> vedha</span>
                      </Show>
                    </td>
                    <td class="tabular-nums" classList={{ "font-semibold text-accent": r.sav >= 30, "text-faint": r.sav <= 22 }}>
                      {r.sav}
                    </td>
                    <td class="tabular-nums" classList={{ "font-semibold": (r.bav ?? 0) >= 5, "text-faint": r.bav != null && r.bav <= 1 }}>
                      {r.bav ?? "—"}
                    </td>
                  </tr>
                )}
              </For>
            </tbody>
          </table>
        )}
      </Show>
    </div>
  );
}
