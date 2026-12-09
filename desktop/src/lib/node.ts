import { fmtSignDegree } from "./chartLabels";

/** The node name the backend takes: "Mean", "True", or "Custom:<permille>" for
 * the rectified node, per-mille of the way from the mean node (0) to the true
 * node (1000). */
export function nodeWire(node: string, blend: number): string {
  if (node !== "Custom") return node;
  return `Custom:${Math.min(1000, Math.max(0, Math.round(blend)))}`;
}

const SIGNS = ["Ari", "Tau", "Gem", "Can", "Leo", "Vir", "Lib", "Sco", "Sag", "Cap", "Aqu", "Pis"];

/** A sidereal longitude as sign + degree, as the charts show it, e.g. "Gem 29°12'". */
export function fmtLongitude(lon: number): string {
  const l = ((lon % 360) + 360) % 360;
  const sign = Math.floor(l / 30);
  return `${SIGNS[sign]} ${fmtSignDegree(l - sign * 30)}`;
}

/** A node name as people read it: "Custom:620" → "Custom 62.0%". */
export function nodeLabel(wire: string): string {
  const m = /^Custom:(\d+)$/.exec(wire);
  return m ? `Custom ${(Number(m[1]) / 10).toFixed(1)}%` : wire;
}
