import { createContext, useContext, type JSX } from "solid-js";
import type { ChartResponse, BirthPayload, Style, DashaScheme, VargaChart, ArudhaMode } from "../lib/types";

export type ChartCtx = {
  chart: () => ChartResponse | null;
  castBirth: () => BirthPayload | null;
  /** The natal chart's place label, for defaulting location-aware cards. */
  place: () => string;
  style: () => Style;
  arudhaMode: () => ArudhaMode;
  setArudhaMode: (m: ArudhaMode) => void;
  vargaMethods: () => Record<string, number>;
  nakshatras: () => string[];
  dashaList: () => DashaScheme[];
  vargaByCode: (chart: ChartResponse, code: string) => VargaChart | undefined;
  vargaMethodCustom: (code: string) => boolean;
  vargaMethodLabel: (code: string) => string;
  vargaMethodAbbr: (code: string) => string;
  setError: (e: string) => void;
  editBirth: () => void;
  birthSummary: () => string;
};

const Ctx = createContext<ChartCtx>();
export const ChartProvider = (p: { value: ChartCtx; children: JSX.Element }) => (
  <Ctx.Provider value={p.value}>{p.children}</Ctx.Provider>
);
export function useChart(): ChartCtx {
  const c = useContext(Ctx);
  if (!c) throw new Error("useChart must be used within ChartProvider");
  return c;
}
