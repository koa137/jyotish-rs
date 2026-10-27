import { Show, type JSX } from "solid-js";
import { useChart } from "../chart/ChartContext";
import { dms, dmsParts, zodiacLine } from "../lib/format";

/** A labeled key/value cell in the details grid. */
function Field(p: { label: string; value: JSX.Element }): JSX.Element {
  return (
    <div class="flex flex-col gap-[0.1rem]">
      <span class="text-[0.62rem] font-semibold uppercase tracking-[0.04em] text-faint">
        {p.label}
      </span>
      <span class="text-[0.82rem] text-fg tabular-nums">{p.value}</span>
    </div>
  );
}

/** The birth card: the edit-summary button, then a dense grid of birth details
 * — Panchanga (tithi/vara/nakshatra/yoga/karana), Janma essentials (Moon sign +
 * lagna), coordinates, and sunrise/sunset/Julian Day — plus the sidereal line.
 * All values come from the shared cast chart. Takes no per-card settings. */
export function BirthCard(p: { config: Record<string, never> }): JSX.Element {
  void p;
  const ctx = useChart();

  const d1 = () => ctx.chart()?.vargas?.[0];
  const moonSign = () => d1()?.grahas.find((g) => g.graha === "Moon")?.rashi ?? "—";
  const lagna = () => d1()?.lagna;

  const latLabel = () => {
    const b = ctx.castBirth();
    if (!b) return "—";
    const g = dmsParts(b.latitude, "lat");
    return `${g.deg}°${String(g.min).padStart(2, "0")}′ ${g.hemi}`;
  };
  const lonLabel = () => {
    const b = ctx.castBirth();
    if (!b) return "—";
    const g = dmsParts(b.longitude, "lon");
    return `${g.deg}°${String(g.min).padStart(2, "0")}′ ${g.hemi}`;
  };

  return (
    <Show when={ctx.chart()}>
      {(c) => (
        <div class="flex h-full w-full flex-col overflow-auto">
          <button
            class="group -mx-2 -mt-[0.35rem] mb-[0.7rem] flex w-full items-center justify-between gap-3 rounded-md border border-line px-2 py-[0.4rem] text-left text-[0.86rem] text-muted hover:border-accent hover:bg-panel-2 hover:text-fg"
            onClick={() => ctx.editBirth()}
            title="Edit birth data"
          >
            <span class="truncate">{ctx.birthSummary()}</span>
            <span class="shrink-0 text-[0.72rem] font-semibold text-accent">✎ Edit</span>
          </button>

          <div class="grid grid-cols-2 gap-x-4 gap-y-[0.55rem] sm:grid-cols-3">
            <Field label="Tithi" value={c().panchanga.tithi} />
            <Field label="Vara" value={`${c().panchanga.vara} · ${c().panchanga.varaLord}`} />
            <Field
              label="Nakshatra"
              value={`${c().panchanga.nakshatra} (${c().panchanga.pada})`}
            />
            <Field label="Yoga" value={c().panchanga.yoga} />
            <Field label="Karana" value={c().panchanga.karana} />
            <Field label="Janma Rashi" value={moonSign()} />
            <Show when={lagna()}>
              {(l) => <Field label="Lagna" value={`${l().rashi} ${dms(l().degreeInSign)}`} />}
            </Show>
            <Field label="Latitude" value={latLabel()} />
            <Field label="Longitude" value={lonLabel()} />
            <Field label="Sunrise" value={c().panchanga.sunrise ?? "—"} />
            <Field label="Sunset" value={c().panchanga.sunset ?? "—"} />
            <Field label="Julian Day" value={c().jdUt.toFixed(4)} />
          </div>

          <p class="mt-auto pt-[0.7rem] text-[0.72rem] text-faint tabular-nums">
            {zodiacLine(c())} · {c().ephemeris}
          </p>
          <Show when={d1() && ["Maandi", "Bhava Lagna", "Punya Sahama"].some(name => !d1()!.specialPoints.some(p => p.name === name)) || !c().panchanga.sunrise || !c().panchanga.sunset}>
            <p class="pt-2 text-[0.72rem] text-error">Some sunrise-dependent points or sahamas are unavailable at this location and date. If sunrise is unavailable, the displayed weekday uses the civil date.</p>
          </Show>
        </div>
      )}
    </Show>
  );
}
