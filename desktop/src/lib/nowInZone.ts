const pad = (n: number) => String(n).padStart(2, "0");

/** The current instant expressed as civil `{ date, time }` in `zone` — an IANA
 * name (via Intl) or a fixed ±HH:MM offset. Falls back to the browser's local
 * wall clock for anything unrecognised. Keeps "Now" honest when a transit
 * location's zone differs from the machine's. */
export function nowInZone(zone: string): { date: string; time: string; seconds: string } {
  const fixed = /^([+-])(\d{1,2}):(\d{2})$/.exec(zone.trim());
  if (fixed) {
    const mins = (fixed[1] === "-" ? -1 : 1) * (Number(fixed[2]) * 60 + Number(fixed[3]));
    const shifted = new Date(Date.now() + mins * 60_000);
    return {
      date: `${shifted.getUTCFullYear()}-${pad(shifted.getUTCMonth() + 1)}-${pad(shifted.getUTCDate())}`,
      time: `${pad(shifted.getUTCHours())}:${pad(shifted.getUTCMinutes())}`,
      seconds: pad(shifted.getUTCSeconds()),
    };
  }
  try {
    const parts = new Intl.DateTimeFormat("en-CA", {
      timeZone: zone,
      year: "numeric",
      month: "2-digit",
      day: "2-digit",
      hour: "2-digit",
      minute: "2-digit",
      second: "2-digit",
      hourCycle: "h23",
    }).formatToParts(new Date());
    const get = (t: string) => parts.find((p) => p.type === t)!.value;
    return {
      date: `${get("year")}-${get("month")}-${get("day")}`,
      time: `${get("hour")}:${get("minute")}`,
      seconds: get("second"),
    };
  } catch {
    const d = new Date();
    return {
      date: `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`,
      time: `${pad(d.getHours())}:${pad(d.getMinutes())}`,
      seconds: pad(d.getSeconds()),
    };
  }
}
