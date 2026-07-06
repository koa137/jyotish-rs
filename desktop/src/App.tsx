import { createSignal, Show, For } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import { VedicChart, type VedicChartProps } from "vedic-astrology-chart-solid";
import "vedic-astrology-chart-solid/styles";
import "./App.css";

type PlanetDto = { position: number; isRetrograde: boolean };

type GrahaRow = {
  graha: string;
  longitude: number;
  rashi: string;
  degreesInRashi: number;
  nakshatra: string;
  pada: number;
  retrograde: boolean;
};

type LagnaDto = {
  longitude: number;
  rashi: string;
  degreesInRashi: number;
  nakshatra: string;
  pada: number;
};

type VargaGrahaRow = {
  graha: string;
  rashi: string;
  degreeInSign: number;
  retrograde: boolean;
  nakshatra: string;
  pada: number;
};

type VargaLagna = {
  rashi: string;
  degreeInSign: number;
  nakshatra: string;
  pada: number;
};

type VargaChart = {
  code: string;
  name: string;
  divisions: number;
  planets: Record<string, PlanetDto>;
  ascendant: number;
  grahas: VargaGrahaRow[];
  lagna: VargaLagna;
};

type DashaPeriod = { lord: string; startJd: number; endJd: number };

type MahaDasha = {
  lord: string;
  startJd: number;
  endJd: number;
  antardashas: DashaPeriod[];
};

type ChartResponse = {
  planets: Record<string, PlanetDto>;
  ascendant: number;
  ayanamsa: number;
  grahas: GrahaRow[];
  lagna: LagnaDto;
  vargas: VargaChart[];
  dashas: MahaDasha[];
  jdUt: number;
};

type City = {
  label: string;
  name: string;
  region: string;
  country: string;
  latitude: number;
  longitude: number;
  timezone: string;
};

/** Julian Day (UT) → JavaScript Date. */
function jdToDate(jd: number): Date {
  return new Date((jd - 2440587.5) * 86400000);
}

/** Format a Julian Day as a short calendar date. */
function fmtDate(jd: number): string {
  return jdToDate(jd).toLocaleDateString(undefined, {
    year: "numeric",
    month: "short",
    day: "numeric",
  });
}

/** Whether "now" falls within a Julian-Day span. */
function isActive(startJd: number, endJd: number): boolean {
  const now = Date.now();
  return now >= jdToDate(startJd).getTime() && now < jdToDate(endJd).getTime();
}

/** Format degrees-within-sign as D°MM′SS″. */
function dms(deg: number): string {
  const x = ((deg % 30) + 30) % 30;
  const d = Math.floor(x);
  const mFull = (x - d) * 60;
  const m = Math.floor(mFull);
  const s = Math.round((mFull - m) * 60);
  return `${d}°${String(m).padStart(2, "0")}′${String(s).padStart(2, "0")}″`;
}

function App() {
  // Prefilled with a known example (New Delhi) for immediate feedback.
  const [place, setPlace] = createSignal("New Delhi, Delhi, India");
  const [date, setDate] = createSignal("1990-03-15");
  const [time, setTime] = createSignal("14:30:00");
  const [timezone, setTimezone] = createSignal("Asia/Kolkata");
  const [latitude, setLatitude] = createSignal(28.6139);
  const [longitude, setLongitude] = createSignal(77.209);
  const [style, setStyle] = createSignal<"north" | "south">("north");
  const [varga, setVarga] = createSignal("D1");

  const [suggestions, setSuggestions] = createSignal<City[]>([]);
  const [openMaha, setOpenMaha] = createSignal<number | null>(null);
  const [chart, setChart] = createSignal<ChartResponse | null>(null);
  const [error, setError] = createSignal<string | null>(null);
  const [loading, setLoading] = createSignal(false);

  let searchTimer: ReturnType<typeof setTimeout> | undefined;

  function onPlaceInput(value: string) {
    setPlace(value);
    if (searchTimer) clearTimeout(searchTimer);
    if (value.trim().length < 2) {
      setSuggestions([]);
      return;
    }
    searchTimer = setTimeout(async () => {
      try {
        const results = await invoke<City[]>("search_cities", { query: value, limit: 8 });
        setSuggestions(results);
      } catch {
        setSuggestions([]);
      }
    }, 180);
  }

  function selectCity(c: City) {
    setPlace(c.label);
    setLatitude(c.latitude);
    setLongitude(c.longitude);
    setTimezone(c.timezone);
    setSuggestions([]);
  }

  async function cast(e: Event) {
    e.preventDefault();
    setError(null);
    setSuggestions([]);
    setLoading(true);
    try {
      const [year, month, day] = date().split("-").map(Number);
      const [hour, minute, second = 0] = time().split(":").map(Number);
      const result = await invoke<ChartResponse>("cast_chart", {
        birth: {
          year,
          month,
          day,
          hour,
          minute,
          second,
          timezone: timezone(),
          latitude: latitude(),
          longitude: longitude(),
        },
      });
      setChart(result);
      // Expand the mahadasha running today, if any.
      const activeIndex = result.dashas.findIndex((m) => isActive(m.startJd, m.endJd));
      setOpenMaha(activeIndex >= 0 ? activeIndex : null);
    } catch (err) {
      setChart(null);
      setError(String(err));
    } finally {
      setLoading(false);
    }
  }

  return (
    <main class="app">
      <header class="app-header">
        <h1>jyotish-rs</h1>
        <span class="subtitle">Sidereal chart · Lahiri ayanamsa</span>
      </header>

      <form class="birth-form" onSubmit={cast}>
        <label class="place-field">
          Place
          <input
            type="text"
            value={place()}
            onInput={(e) => onPlaceInput(e.currentTarget.value)}
            onBlur={() => setTimeout(() => setSuggestions([]), 150)}
            placeholder="Search a city…"
            autocomplete="off"
          />
          <Show when={suggestions().length > 0}>
            <ul class="suggestions">
              <For each={suggestions()}>
                {(c) => (
                  <li onMouseDown={() => selectCity(c)}>
                    <span>{c.label}</span>
                    <span class="tz">{c.timezone}</span>
                  </li>
                )}
              </For>
            </ul>
          </Show>
        </label>

        <label>
          Date
          <input type="date" value={date()} onInput={(e) => setDate(e.currentTarget.value)} />
        </label>
        <label>
          Time
          <input type="time" step="1" value={time()} onInput={(e) => setTime(e.currentTarget.value)} />
        </label>
        <label>
          Time zone
          <input type="text" value={timezone()} onInput={(e) => setTimezone(e.currentTarget.value)} />
        </label>
        <label>
          Latitude
          <input
            type="number"
            step="any"
            value={latitude()}
            onInput={(e) => setLatitude(parseFloat(e.currentTarget.value))}
          />
        </label>
        <label>
          Longitude
          <input
            type="number"
            step="any"
            value={longitude()}
            onInput={(e) => setLongitude(parseFloat(e.currentTarget.value))}
          />
        </label>
        <label>
          Style
          <select value={style()} onChange={(e) => setStyle(e.currentTarget.value as "north" | "south")}>
            <option value="north">North Indian</option>
            <option value="south">South Indian</option>
          </select>
        </label>
        <button type="submit" disabled={loading()}>
          {loading() ? "Casting…" : "Cast chart"}
        </button>
      </form>

      <Show when={error()}>
        <p class="error">{error()}</p>
      </Show>

      <Show when={chart()}>
        {(c) => {
          const selectedVarga = () =>
            c().vargas.find((v) => v.code === varga()) ?? c().vargas[0];
          return (
          <section class="results">
            <div class="chart-pane">
              <div class="chart-head">
                <select value={varga()} onChange={(e) => setVarga(e.currentTarget.value)}>
                  <For each={c().vargas}>
                    {(v) => (
                      <option value={v.code}>
                        {v.code} · {v.name}
                      </option>
                    )}
                  </For>
                </select>
              </div>
              <VedicChart
                planets={selectedVarga().planets as unknown as VedicChartProps["planets"]}
                ascendant={selectedVarga().ascendant}
                ayanamsa={c().ayanamsa}
                style={style()}
                planetDisplayMode="names"
                showRetrograde={true}
                width={560}
                height={560}
              />
            </div>

            <div class="table-pane">
              <p class="meta">
                <strong>{selectedVarga().code} · {selectedVarga().name}</strong> — Lagna:{" "}
                {selectedVarga().lagna.rashi} {dms(selectedVarga().lagna.degreeInSign)} ·{" "}
                {selectedVarga().lagna.nakshatra} pada {selectedVarga().lagna.pada}
              </p>
              <table>
                <thead>
                  <tr>
                    <th>Graha</th>
                    <th>Rashi</th>
                    <th>Degree</th>
                    <th>Nakshatra</th>
                    <th class="num">Pada</th>
                    <th></th>
                  </tr>
                </thead>
                <tbody>
                  <For each={selectedVarga().grahas}>
                    {(g) => (
                      <tr>
                        <td>{g.graha}</td>
                        <td>{g.rashi}</td>
                        <td class="num">{dms(g.degreeInSign)}</td>
                        <td>{g.nakshatra}</td>
                        <td class="num">{g.pada}</td>
                        <td>{g.retrograde ? "℞" : ""}</td>
                      </tr>
                    )}
                  </For>
                </tbody>
              </table>
            </div>

            <div class="dasha-pane">
              <h2>Vimshottari Dasha</h2>
              <ul class="dasha-list">
                <For each={c().dashas}>
                  {(maha, i) => (
                    <li classList={{ active: isActive(maha.startJd, maha.endJd) }}>
                      <button
                        type="button"
                        class="dasha-row maha"
                        onClick={() => setOpenMaha(openMaha() === i() ? null : i())}
                      >
                        <span class="lord">{maha.lord}</span>
                        <span class="span">
                          {fmtDate(maha.startJd)} – {fmtDate(maha.endJd)}
                        </span>
                        <span class="caret">{openMaha() === i() ? "▾" : "▸"}</span>
                      </button>
                      <Show when={openMaha() === i()}>
                        <ul class="antardasha-list">
                          <For each={maha.antardashas}>
                            {(ad) => (
                              <li
                                class="dasha-row antar"
                                classList={{ active: isActive(ad.startJd, ad.endJd) }}
                              >
                                <span class="lord">
                                  {maha.lord}–{ad.lord}
                                </span>
                                <span class="span">
                                  {fmtDate(ad.startJd)} – {fmtDate(ad.endJd)}
                                </span>
                              </li>
                            )}
                          </For>
                        </ul>
                      </Show>
                    </li>
                  )}
                </For>
              </ul>
            </div>
          </section>
          );
        }}
      </Show>
    </main>
  );
}

export default App;
