import { createSignal, Show, For, type JSX } from "solid-js";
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
  lagna: { rashi: string; degreeInRashi: number; nakshatra: string; pada: number };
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

type Tab = "rasi" | "vargas" | "dashas";
type Style = "north" | "south";

// --- formatting helpers ------------------------------------------------------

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

// --- shared views ------------------------------------------------------------

/** A divisional chart wheel beside its details table. */
function DivisionalView(props: {
  varga: VargaChart;
  ayanamsa: number;
  style: Style;
  header?: JSX.Element;
}): JSX.Element {
  return (
    <div class="chart-and-table">
      <div class="chart-pane">
        {props.header}
        <VedicChart
          planets={props.varga.planets as unknown as VedicChartProps["planets"]}
          ascendant={props.varga.ascendant}
          ayanamsa={props.ayanamsa}
          style={props.style}
          planetDisplayMode="names"
          showRetrograde={true}
          width={500}
          height={500}
        />
      </div>

      <div class="table-pane">
        <p class="lagna-line">
          <span class="tag">Lagna</span>
          {props.varga.lagna.rashi} {dms(props.varga.lagna.degreeInSign)} ·{" "}
          {props.varga.lagna.nakshatra} pada {props.varga.lagna.pada}
        </p>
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
            <For each={props.varga.grahas}>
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
      </div>
    </div>
  );
}

function App() {
  // Birth data — prefilled with a known example (New Delhi).
  const [place, setPlace] = createSignal("New Delhi, Delhi, India");
  const [date, setDate] = createSignal("1990-03-15");
  const [time, setTime] = createSignal("14:30:00");
  const [timezone, setTimezone] = createSignal("Asia/Kolkata");
  const [latitude, setLatitude] = createSignal(28.6139);
  const [longitude, setLongitude] = createSignal(77.209);

  // Display + navigation.
  const [style, setStyle] = createSignal<Style>("north");
  const [activeTab, setActiveTab] = createSignal<Tab>("rasi");
  const [varga, setVarga] = createSignal("D9");

  const [suggestions, setSuggestions] = createSignal<City[]>([]);
  const [selectedMaha, setSelectedMaha] = createSignal(0);
  const [chart, setChart] = createSignal<ChartResponse | null>(null);
  const [error, setError] = createSignal<string | null>(null);
  const [loading, setLoading] = createSignal(false);

  let searchTimer: ReturnType<typeof setTimeout> | undefined;

  const rasiChart = () => chart()?.vargas.find((v) => v.code === "D1");
  const selectedVarga = () =>
    chart()?.vargas.find((v) => v.code === varga()) ?? chart()?.vargas[0];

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
      const activeIndex = result.dashas.findIndex((m) => isActive(m.startJd, m.endJd));
      setSelectedMaha(activeIndex >= 0 ? activeIndex : 0);
    } catch (err) {
      setChart(null);
      setError(String(err));
    } finally {
      setLoading(false);
    }
  }

  return (
    <div class="layout">
      <aside class="sidebar">
        <div class="brand">
          <h1>jyotish-rs</h1>
          <span class="subtitle">Sidereal · Lahiri</span>
        </div>

        <form class="birth-form" onSubmit={cast}>
          <label class="place-field">
            <span class="field-label">Place</span>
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

          <button type="submit" disabled={loading()}>
            {loading() ? "Casting…" : "Cast chart"}
          </button>
          <Show when={error()}>
            <p class="error">{error()}</p>
          </Show>
        </form>

        <div class="sidebar-section">
          <span class="field-label">Chart style</span>
          <div class="segmented">
            <button
              type="button"
              classList={{ on: style() === "north" }}
              onClick={() => setStyle("north")}
            >
              North
            </button>
            <button
              type="button"
              classList={{ on: style() === "south" }}
              onClick={() => setStyle("south")}
            >
              South
            </button>
          </div>
        </div>
      </aside>

      <main class="workspace">
        <Show
          when={chart()}
          fallback={
            <div class="empty-state">
              <p>Enter birth details and cast a chart.</p>
            </div>
          }
        >
          {(c) => (
            <>
              <nav class="tabs">
                <button classList={{ on: activeTab() === "rasi" }} onClick={() => setActiveTab("rasi")}>
                  Rasi
                </button>
                <button classList={{ on: activeTab() === "vargas" }} onClick={() => setActiveTab("vargas")}>
                  Vargas
                </button>
                <button classList={{ on: activeTab() === "dashas" }} onClick={() => setActiveTab("dashas")}>
                  Dashas
                </button>
              </nav>

              <div class="tab-content">
                <Show when={activeTab() === "rasi" && rasiChart()}>
                  {(rasi) => <DivisionalView varga={rasi()} ayanamsa={c().ayanamsa} style={style()} />}
                </Show>

                <Show when={activeTab() === "vargas" && selectedVarga()}>
                  {(v) => (
                    <DivisionalView
                      varga={v()}
                      ayanamsa={c().ayanamsa}
                      style={style()}
                      header={
                        <div class="varga-tabs">
                          <For each={c().vargas}>
                            {(vc) => (
                              <button
                                classList={{ on: vc.code === varga() }}
                                onClick={() => setVarga(vc.code)}
                                title={vc.name}
                              >
                                {vc.code}
                              </button>
                            )}
                          </For>
                        </div>
                      }
                    />
                  )}
                </Show>

                <Show when={activeTab() === "dashas"}>
                  <div class="dasha-view">
                    <ul class="maha-list">
                      <For each={c().dashas}>
                        {(m, i) => (
                          <li>
                            <button
                              classList={{
                                on: selectedMaha() === i(),
                                running: isActive(m.startJd, m.endJd),
                              }}
                              onClick={() => setSelectedMaha(i())}
                            >
                              <span class="lord">{m.lord}</span>
                              <span class="span">
                                {fmtDate(m.startJd)} – {fmtDate(m.endJd)}
                              </span>
                            </button>
                          </li>
                        )}
                      </For>
                    </ul>

                    <Show when={c().dashas[selectedMaha()]}>
                      {(m) => (
                        <div class="antar-detail">
                          <h3>
                            {m().lord} Mahadasha
                            <span class="detail-span">
                              {fmtDate(m().startJd)} – {fmtDate(m().endJd)}
                            </span>
                          </h3>
                          <table>
                            <thead>
                              <tr>
                                <th>Antardasha</th>
                                <th>Start</th>
                                <th>End</th>
                              </tr>
                            </thead>
                            <tbody>
                              <For each={m().antardashas}>
                                {(ad) => (
                                  <tr classList={{ running: isActive(ad.startJd, ad.endJd) }}>
                                    <td class="graha">
                                      {m().lord}–{ad.lord}
                                    </td>
                                    <td class="num">{fmtDate(ad.startJd)}</td>
                                    <td class="num">{fmtDate(ad.endJd)}</td>
                                  </tr>
                                )}
                              </For>
                            </tbody>
                          </table>
                        </div>
                      )}
                    </Show>
                  </div>
                </Show>
              </div>
            </>
          )}
        </Show>
      </main>
    </div>
  );
}

export default App;
