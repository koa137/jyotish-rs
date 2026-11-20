/** Birth-time rectification: shift a wall-clock birth date/time by a number of
 * seconds without touching the stored birth data. The arithmetic is on the
 * local (wall) clock — the backend applies the zone, so a shift across a DST
 * change lands on the wall time you asked for, as rectifiers expect. */

const pad = (n: number, w = 2) => String(n).padStart(w, "0");

/** `date` is "YYYY-MM-DD", `time` "HH:MM" or "HH:MM:SS". Returns the shifted
 * pair in the same shapes (time always with seconds), or null when unparsable. */
export function shiftBirthTime(
  date: string,
  time: string,
  seconds: number,
): { date: string; time: string } | null {
  const [y, mo, d] = date.split("-").map(Number);
  const [h, mi, s = 0] = time.split(":").map(Number);
  if (![y, mo, d, h, mi, s].every(Number.isFinite)) return null;
  const t = new Date(0);
  // setUTCFullYear, not Date.UTC: the latter maps years 0–99 to 1900–1999.
  t.setUTCFullYear(y, mo - 1, d);
  t.setUTCHours(h, mi, s + Math.round(seconds), 0);
  return {
    date: `${pad(t.getUTCFullYear(), 4)}-${pad(t.getUTCMonth() + 1)}-${pad(t.getUTCDate())}`,
    time: `${pad(t.getUTCHours())}:${pad(t.getUTCMinutes())}:${pad(t.getUTCSeconds())}`,
  };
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
