/** Zero-based house by zodiacal cusp intervals. Boundary belongs to the new house. */
export function houseFromCusps(longitude: number, cusps: readonly number[]): number {
  if (cusps.length !== 12 || !Number.isFinite(longitude) || cusps.some(c => !Number.isFinite(c))) {
    throw new Error("Invalid house cusps");
  }
  const norm = (v: number) => ((v % 360) + 360) % 360;
  const widths = cusps.map((c, i) => norm(cusps[(i + 1) % 12] - c));
  if (widths.some(w => w <= 0) || Math.abs(widths.reduce((a, b) => a + b, 0) - 360) > 1e-7) {
    throw new Error("House cusps are not in zodiacal order; this polar chart cannot use cusp placement");
  }
  for (let i = 0; i < 12; i++) {
    const span = widths[i];
    if (span > 0 && norm(longitude - cusps[i]) < span) return i;
  }
  throw new Error("House cusps do not form valid intervals");
}

export const HOUSE_SYSTEMS = [["whole", "Whole sign"], ["equal", "Equal from ascendant"], ["placidus", "Placidus"],
  ["koch", "Koch"], ["porphyry", "Porphyry"], ["regiomontanus", "Regiomontanus"], ["campanus", "Campanus"],
  ["alcabitius", "Alcabitius"], ["morinus", "Morinus"], ["topocentric", "Topocentric"], ["vehlow", "Vehlow"]] as const;
