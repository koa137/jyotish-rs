// One-off parity fixture for the Rust port of the presiding deities: every
// deity-varga's result at each division edge (± 1e-7), sign boundaries, out-of-
// range longitudes and a 0.05° grid. Usage: bun scripts/deity-fixture.ts <out.json>
import { writeFileSync } from "node:fs";
import { deityFor, DEITY_VARGAS } from "../src/lib/deities";

const DIVISIONS: Record<string, number> = {
  D2: 2, D3: 3, D4: 4, D7: 7, D10: 10, D12: 12, D16: 16, D20: 20, D24: 24, D27: 27, D30: 30, D40: 40, D45: 45, D60: 60,
};
const D30_EDGES = [5, 10, 12, 18, 20, 25];
const rows: { code: string; lon: number; deity: unknown }[] = [];
for (const { code } of DEITY_VARGAS) {
  const lons = new Set<number>([-0.5, 720.25, 359.9999999, 360, -360, 0]);
  for (let s = 0; s < 12; s++) {
    lons.add(s * 30);
    lons.add(s * 30 + 29.9999999);
    const n = DIVISIONS[code];
    const edges = code === "D30" ? D30_EDGES : Array.from({ length: n }, (_, k) => (k * 30) / n);
    for (const e of [...edges, 10, 20]) for (const eps of [-1e-7, 0, 1e-7]) lons.add(s * 30 + e + eps);
  }
  for (let k = 0; k < 7200; k++) lons.add(k * 0.05);
  for (const lon of lons) rows.push({ code, lon, deity: deityFor(code, lon) });
}
writeFileSync(process.argv[2], JSON.stringify(rows));
console.log(`${rows.length} rows`);
