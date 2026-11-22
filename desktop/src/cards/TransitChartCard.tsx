import { For, Show, createSignal, onSettled } from "solid-js";
import type { JSX } from "@solidjs/web";
import { VedicChart, type VedicChartProps } from "vedic-astrology-chart-solid";
import { CHART_ROW_SPACING } from "../lib/platform";
import { useChart } from "../chart/ChartContext";
import type { TransitResponse } from "../lib/types";

/** Which sign anchors the wheel's 1st house. */
type Ref = "moon" | "asc" | "transit";
const REFS: { key: Ref; label: string }[] = [
  { key: "moon", label: "Moon" },
  { key: "asc", label: "Lagna" },
  { key: "transit", label: "Transit Asc" },
];

/** The Transit chart: the shared gochara state (edited in the Transit table
 * card) rendered as a wheel, with a Moon / Lagna / Transit-Asc toggle for which
 * sign anchors the 1st house. Defaults to the natal Moon (Chandra lagna). */
export function TransitChartCard(): JSX.Element {
  const ctx = useChart();
  const [ref, setRef] = createSignal<Ref>("moon");

  // Size the (square) wheel to fill the card.
  let wheelWrap!: HTMLDivElement;
  const [wheelSize, setWheelSize] = createSignal(360);
  onSettled(() => {
    const ro = new ResizeObserver(() => {
      const s = Math.max(220, Math.min(wheelWrap.clientWidth, wheelWrap.clientHeight));
      setWheelSize(Math.round(s));
    });
    ro.observe(wheelWrap);
    return () => ro.disconnect();
  });

  const refLongitude = (d: TransitResponse): number =>
    ref() === "asc" ? d.natalLagnaLongitude : ref() === "transit" ? d.transitLagnaLongitude : d.natalMoonLongitude;

  return (
    <div class="flex h-full w-full flex-col items-center">
      <Show
        when={ctx.transit.data()}
        fallback={<p class="p-2 text-[0.78rem] text-faint">Cast a chart to see transits.</p>}
      >
        {(d) => (
          <>
            <div class="mb-2 flex overflow-hidden rounded-md border border-line-strong text-[0.72rem]">
              <For each={REFS}>
                {(r, i) => (
                  <button
                    class={[
                      "px-2.5 py-0.5",
                      {
                        "bg-accent text-white": ref() === r.key,
                        "text-muted": ref() !== r.key,
                        "border-l border-line-strong": i() > 0,
                      },
                    ]}
                    title={`Wheel from the ${r.label}`}
                    onClick={() => setRef(r.key)}
                  >
                    {r.label}
                  </button>
                )}
              </For>
            </div>
            <div ref={wheelWrap} class="flex min-h-0 w-full flex-1 items-center justify-center overflow-hidden">
              <VedicChart
                planets={
                  (ctx.outerPlanets()
                    ? {
                        ...d().planets,
                        ...Object.fromEntries(
                          (d().outer ?? []).map((o) => [
                            o.name,
                            { position: o.position, isRetrograde: o.isRetrograde },
                          ]),
                        ),
                      }
                    : d().planets) as unknown as VedicChartProps["planets"]
                }
                ascendant={refLongitude(d())}
                lagnaMarker={refLongitude(d())}
                ayanamsa={d().ayanamsa}
                style={ctx.style()}
                planetDisplayMode={ctx.planetSymbols() ? "symbols" : "names"}
                showRetrograde={true}
                allowKetuOverride={true}
                rowSpacing={CHART_ROW_SPACING}
                width={wheelSize()}
                height={wheelSize()}
              />
            </div>
          </>
        )}
      </Show>
    </div>
  );
}
