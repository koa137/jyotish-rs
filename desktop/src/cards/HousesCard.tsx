import { createEffect, createSignal, For, Show } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import { useChart } from "../chart/ChartContext";
import { dms } from "../lib/format";
import { SELECT } from "../lib/ui";
import { HOUSE_SYSTEMS } from "../lib/houses";

type Houses = { cusps: number[]; ascendant: number; midheaven: number; armc: number; vertex: number };
const signs = ["Aries", "Taurus", "Gemini", "Cancer", "Leo", "Virgo", "Libra", "Scorpio", "Sagittarius", "Capricorn", "Aquarius", "Pisces"];
const position = (lon: number) => `${signs[Math.floor(((lon % 360) + 360) % 360 / 30)]} ${dms(lon)}`;

export function HousesCard(p: { config: { system?: string }; onConfig: (c: { system?: string }) => void }) {
  void p;
  const ctx = useChart();
  const [data, setData] = createSignal<Houses | null>(null);
  const [error, setError] = createSignal("");
  let request = 0;
  createEffect(() => {
    const birth = ctx.castBirth();
    const system = ctx.houseSystem();
    const id = ++request;
    setData(null); setError("");
    if (!birth) return;
    invoke<Houses>("natal_house_cusps", { birth, system }).then((h) => {
      if (id === request) setData(h);
    }).catch((e) => { if (id === request) setError(String(e)); });
  });
  return <div class="flex h-full flex-col gap-2 overflow-auto text-[0.78rem]">
    <select class={SELECT} value={ctx.houseSystem()} onChange={(e) => ctx.setHouseSystem(e.currentTarget.value)}>
      <For each={HOUSE_SYSTEMS}>{([id, name]) => <option value={id}>{name}</option>}</For>
    </select>
    <p class="text-faint">Natal D1 cusps. The selected system also applies to D1 chart and comparison placements; divisional charts use whole sign or equal-chalit.</p>
    <Show when={error()}><p class="text-error">{error()}</p></Show>
    <Show when={data()}>{(h) => <>
      <div class="grid grid-cols-2 gap-1"><For each={h().cusps}>{(cusp, i) => <div>{i() + 1}. {position(cusp)}</div>}</For></div>
      <div class="border-t border-line pt-2">Ascendant: {position(h().ascendant)}<br />Midheaven: {position(h().midheaven)}<br />Vertex: {position(h().vertex)}<br />ARMC: {h().armc.toFixed(4)}° (right ascension)</div>
    </>}</Show>
  </div>;
}
