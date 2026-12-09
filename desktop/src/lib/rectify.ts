import { convertDate, type Calendar } from "./calendar";

/** Birth-time rectification: shift a wall-clock birth date/time by a number of
 * seconds without touching the stored birth data. The arithmetic is on the
 * local (wall) clock — the backend applies the zone, so a shift across a DST
 * change lands on the wall time you asked for, as rectifiers expect. */

const pad = (n: number, w = 2) => String(n).padStart(w, "0");

/** `date` is "YYYY-MM-DD" in `calendar`, `time` "HH:MM" or "HH:MM:SS".
 * Returns the shifted pair in the same shapes and calendar (time always with
 * seconds), or null when unparsable or not a date in that calendar. */
export function shiftBirthTime(
  date: string,
  time: string,
  seconds: number,
  calendar: Calendar = "Gregorian",
): { date: string; time: string } | null {
  const [y0, mo0, d0] = parseYmd(date) ?? [NaN, NaN, NaN];
  const [h, mi, s = 0] = time.split(":").map(Number);
  if (![y0, mo0, d0, h, mi, s].every(Number.isFinite)) return null;
  // Shift on the Gregorian day (what Date counts in), then write it back in
  // the chart's calendar, so a Julian chart rolls over on Julian dates.
  const g = convertDate(calendar, "Gregorian", y0, mo0, d0);
  if (!g) return null;
  const t = new Date(0);
  // setUTCFullYear, not Date.UTC: the latter maps years 0–99 to 1900–1999.
  t.setUTCFullYear(g[0], g[1] - 1, g[2]);
  t.setUTCHours(h, mi, s + Math.round(seconds), 0);
  const [y, mo, d] = convertDate("Gregorian", calendar, t.getUTCFullYear(), t.getUTCMonth() + 1, t.getUTCDate())!;
  return {
    date: `${pad(y, 4)}-${pad(mo)}-${pad(d)}`,
    time: `${pad(t.getUTCHours())}:${pad(t.getUTCMinutes())}:${pad(t.getUTCSeconds())}`,
  };
}

/** "YYYY-MM-DD" (the year may be negative) as numbers, or null. */
export function parseYmd(date: string): [number, number, number] | null {
  const m = /^\s*(-?\d+)-(\d{1,2})-(\d{1,2})\s*$/.exec(date);
  return m ? [Number(m[1]), Number(m[2]), Number(m[3])] : null;
}

/** A signed offset as "+1m 30s", "−45s", "+2h 05m", or "±0s". */
export function formatOffset(seconds: number): string {
  if (seconds === 0) return "±0s";
  const sign = seconds > 0 ? "+" : "−";
  let r = Math.abs(seconds);
  const h = Math.floor(r / 3600);
  r -= h * 3600;
  const m = Math.floor(r / 60);
  const s = r - m * 60;
  if (h) return `${sign}${h}h ${pad(m)}m${s ? ` ${pad(s)}s` : ""}`;
  if (m) return `${sign}${m}m${s ? ` ${pad(s)}s` : ""}`;
  return `${sign}${s}s`;
}
