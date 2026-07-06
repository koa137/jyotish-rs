import { createSignal, onMount, Show, For } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { VedicChart, type VedicChartProps } from "vedic-astrology-chart-solid";
import "vedic-astrology-chart-solid/styles";
import "./App.css";

type PlanetDto = { position: number; isRetrograde: boolean };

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
  ayanamsa: number;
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

type Style = "north" | "south";

// --- formatting helpers ------------------------------------------------------

function jdToDate(jd: number): Date {
  return new Date((jd - 2440587.5) * 86400000);
}

function fmtDate(jd: number): string {
  return jdToDate(jd).toLocaleDateString(undefined, {
    year: "numeric",
    month: "short",
    day: "numeric",
  });
}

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
  // Birth data.
  const [place, setPlace] = createSignal("New Delhi, Delhi, India");
  const [date, setDate] = createSignal("1990-03-15");
  const [time, setTime] = createSignal("14:30:00");
  const [timezone, setTimezone] = createSignal("Asia/Kolkata");
  const [latitude, setLatitude] = createSignal(28.6139);
  const [longitude, setLongitude] = createSignal(77.209);

  // Display + navigation.
  const [style, setStyle] = createSignal<Style>("north");
  const [panelVargas, setPanelVargas] = createSignal<string[]>(["D1", "D9", "D10"]);
  const [infoVarga, setInfoVarga] = createSignal("D1");
  const [selectedMaha, setSelectedMaha] = createSignal(0);

  const [sheetOpen, setSheetOpen] = createSignal(false);
  const [suggestions, setSuggestions] = createSignal<City[]>([]);
  const [chart, setChart] = createSignal<ChartResponse | null>(null);
  const [error, setError] = createSignal<string | null>(null);
  const [loading, setLoading] = createSignal(false);

  let searchTimer: ReturnType<typeof setTimeout> | undefined;

  const vargaByCode = (code: string): VargaChart | undefined =>
    chart()?.vargas.find((v) => v.code === code);

  function setPanelVarga(index: number, code: string) {
    setPanelVargas(panelVargas().map((c, i) => (i === index ? code : c)));
  }

  function onPlaceInput(value: string) {
    setPlace(value);
    if (searchTimer) clearTimeout(searchTimer);
    if (value.trim().length < 2) {
      setSuggestions([]);
      return;
    }
    searchTimer = setTimeout(async () => {
      try {
        setSuggestions(await invoke<City[]>("search_cities", { query: value, limit: 8 }));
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

  async function castChart() {
    setError(null);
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
      const activeIndex = result.dashas.findIndex((m) => isActive(m.startJd, m.endJd));
      setSelectedMaha(activeIndex >= 0 ? activeIndex : 0);
      setSheetOpen(false);
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  }

  onMount(() => {
    // Show the confirmed example immediately so the dashboard isn't empty.
    castChart();
    // Native menu-bar actions.
    listen("menu-new-chart", () => setSheetOpen(true));
    listen<string>("menu-style", (e) => setStyle(e.payload as Style));
  });

  const birthSummary = () => `${place()} · ${date()} ${time()} · ${timezone()}`;

  return (
    <div class="app">
      <Show
        when={chart()}
        fallback={
          <div class="empty-state">
            <p>{loading() ? "Casting…" : "No chart yet."}</p>
            <button onClick={() => setSheetOpen(true)}>New chart</button>
            <Show when={error()}>
              <p class="error">{error()}</p>
            </Show>
          </div>
        }
      >
        {(c) => (
          <div class="dashboard">
            <div class="chart-row">
              <For each={panelVargas()}>
                {(code, i) => {
                  const v = () => vargaByCode(code);
                  return (
                    <Show when={v()}>
                      {(vc) => (
                        <div class="chart-panel">
                          <div class="panel-head">
                            <select
                              value={code}
                              onChange={(e) => setPanelVarga(i(), e.currentTarget.value)}
                            >
                              <For each={c().vargas}>
                                {(o) => (
                                  <option value={o.code}>
                                    {o.code} · {o.name}
                                  </option>
                                )}
                              </For>
                            </select>
                          </div>
                          <VedicChart
                            planets={vc().planets as unknown as VedicChartProps["planets"]}
                            ascendant={vc().ascendant}
                            ayanamsa={c().ayanamsa}
                            style={style()}
                            planetDisplayMode="names"
                            showRetrograde={true}
                            width={400}
                            height={400}
                          />
                        </div>
                      )}
                    </Show>
                  );
                }}
              </For>
            </div>

            <div class="panel-row">
              {/* Info panel: birth summary + varga picker + positions table. */}
              <section class="info-panel">
                <button class="birth-summary" onClick={() => setSheetOpen(true)} title="Edit birth data">
                  {birthSummary()}
                </button>
                <Show when={vargaByCode(infoVarga())}>
                  {(v) => (
                    <>
                      <div class="info-head">
                        <select value={infoVarga()} onChange={(e) => setInfoVarga(e.currentTarget.value)}>
                          <For each={c().vargas}>
                            {(o) => (
                              <option value={o.code}>
                                {o.code} · {o.name}
                              </option>
                            )}
                          </For>
                        </select>
                        <span class="lagna">
                          <span class="tag">Lagna</span>
                          {v().lagna.rashi} {dms(v().lagna.degreeInSign)}
                        </span>
                      </div>
                      <table>
                        <thead>
                          <tr>
                            <th>Graha</th>
                            <th>Rashi</th>
                            <th class="num">Degree</th>
                            <th>Nakshatra</th>
                            <th class="num">Pada</th>
                            <th></th>
                          </tr>
                        </thead>
                        <tbody>
                          <For each={v().grahas}>
                            {(g) => (
                              <tr>
                                <td class="graha">{g.graha}</td>
                                <td>{g.rashi}</td>
                                <td class="num">{dms(g.degreeInSign)}</td>
                                <td>{g.nakshatra}</td>
                                <td class="num">{g.pada}</td>
                                <td class="retro">{g.retrograde ? "℞" : ""}</td>
                              </tr>
                            )}
                          </For>
                        </tbody>
                      </table>
                    </>
                  )}
                </Show>
              </section>

              {/* Vimshottari panel. */}
              <section class="vimshottari-panel">
                <h3>Vimshottari</h3>
                <ul class="maha-list">
                  <For each={c().dashas}>
                    {(m, i) => (
                      <li>
                        <button
                          classList={{
                            on: selectedMaha() === i(),
                            running: isActive(m.startJd, m.endJd),
                          }}
                          onClick={() => setSelectedMaha(selectedMaha() === i() ? -1 : i())}
                        >
                          <span class="lord">{m.lord}</span>
                          <span class="span">
                            {fmtDate(m.startJd)} – {fmtDate(m.endJd)}
                          </span>
                        </button>
                        <Show when={selectedMaha() === i()}>
                          <ul class="antar-list">
                            <For each={m.antardashas}>
                              {(ad) => (
                                <li classList={{ running: isActive(ad.startJd, ad.endJd) }}>
                                  <span class="lord">
                                    {m.lord}–{ad.lord}
                                  </span>
                                  <span class="span">{fmtDate(ad.startJd)}</span>
                                </li>
                              )}
                            </For>
                          </ul>
                        </Show>
                      </li>
                    )}
                  </For>
                </ul>
              </section>
            </div>
          </div>
        )}
      </Show>

      {/* Birth-data sheet. */}
      <Show when={sheetOpen()}>
        <div class="sheet-backdrop" onClick={() => setSheetOpen(false)}>
          <form
            class="sheet"
            onClick={(e) => e.stopPropagation()}
            onSubmit={(e) => {
              e.preventDefault();
              castChart();
            }}
          >
            <h2>Birth data</h2>

            <label class="place-field">
              <span class="field-label">Place</span>
              <input
                type="text"
                value={place()}
                onInput={(e) => onPlaceInput(e.currentTarget.value)}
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

            <div class="field-row">
              <label>
                <span class="field-label">Date</span>
                <input type="date" value={date()} onInput={(e) => setDate(e.currentTarget.value)} />
              </label>
              <label>
                <span class="field-label">Time</span>
                <input type="time" step="1" value={time()} onInput={(e) => setTime(e.currentTarget.value)} />
              </label>
            </div>

            <label>
              <span class="field-label">Time zone</span>
              <input type="text" value={timezone()} onInput={(e) => setTimezone(e.currentTarget.value)} />
            </label>

            <div class="field-row">
              <label>
                <span class="field-label">Latitude</span>
                <input
                  type="number"
                  step="any"
                  value={latitude()}
                  onInput={(e) => setLatitude(parseFloat(e.currentTarget.value))}
                />
              </label>
              <label>
                <span class="field-label">Longitude</span>
                <input
                  type="number"
                  step="any"
                  value={longitude()}
                  onInput={(e) => setLongitude(parseFloat(e.currentTarget.value))}
                />
              </label>
            </div>

            <Show when={error()}>
              <p class="error">{error()}</p>
            </Show>

            <div class="sheet-actions">
              <button type="button" class="secondary" onClick={() => setSheetOpen(false)}>
                Cancel
              </button>
              <button type="submit" disabled={loading()}>
                {loading() ? "Casting…" : "Cast chart"}
              </button>
            </div>
          </form>
        </div>
      </Show>
    </div>
  );
}

export default App;
