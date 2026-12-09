import { convertDate, dayNumber, type Calendar } from "./calendar";

// --- formatting helpers ------------------------------------------------------

function jdToDate(jd: number): Date {
  return new Date((jd - 2440587.5) * 86400000);
}

/** The calendar date of a Julian Day (UT) in a chart's time zone: an IANA
 * name (its historical offsets and DST apply) or a fixed offset such as
 * "+05:30". An unknown zone falls back to UTC. */
export function zonedYmd(
  jd: number,
  zone: string,
  calendar: Calendar = "Gregorian",
): { year: number; month: number; day: number } {
  const g = gregorianYmd(jd, zone);
  if (calendar === "Gregorian") return g;
  const c = convertDate("Gregorian", calendar, g.year, g.month, g.day);
  return c ? { year: c[0], month: c[1], day: c[2] } : g; // NaN in, NaN out
}

function gregorianYmd(jd: number, zone: string): { year: number; month: number; day: number } {
  // Fixed offsets in the forms the backend accepts: an optional UTC/GMT
  // prefix, then ±H or ±H:MM.
  const fixed = /^\s*[A-Za-z]*\s*([+-]?)\s*(\d{1,2})(?::(\d{2}))?\s*$/.exec(zone);
  if (fixed) {
    const minutes = (fixed[1] === "-" ? -1 : 1) * (Number(fixed[2]) * 60 + Number(fixed[3] ?? 0));
    const d = jdToDate(jd + minutes / 1440);
    return { year: d.getUTCFullYear(), month: d.getUTCMonth() + 1, day: d.getUTCDate() };
  }
  let fmt: Intl.DateTimeFormat;
  try {
    fmt = new Intl.DateTimeFormat("en-US", { timeZone: zone, year: "numeric", month: "numeric", day: "numeric" });
  } catch {
    return gregorianYmd(jd, "+00:00");
  }
  const part = (t: string) => Number(fmt.formatToParts(jdToDate(jd)).find((p) => p.type === t)?.value);
  return { year: part("year"), month: part("month"), day: part("day") };
}

/** A date for display (in the user's locale), as the calendar date in the
 * chart's `zone` — not the computer's — so a period starting late in the UT
 * day shows the day it starts where the chart is. Without a zone, UTC. */
export function fmtDate(
  jd: number,
  zone = "+00:00",
  calendar: Calendar = "Gregorian",
  locale: string | undefined = undefined,
): string {
  const { year, month, day } = zonedYmd(jd, zone, calendar);
  // Laid out by the locale on a stand-in day in leap year 2000 (Date can't
  // hold Julian-only days such as 29 Feb 1500), with the real year put back.
  const d = new Date(Date.UTC(2000, month - 1, day));
  // `calendar: "gregory"`: a locale whose own calendar differs (Persian,
  // Hijri, Buddhist, Japanese eras) would otherwise lay out *its* day and month
  // around our year. The year is written in the locale's digits, ungrouped.
  const opts = { year: "numeric", month: "short", day: "numeric", timeZone: "UTC", calendar: "gregory" } as const;
  const yearText = new Intl.NumberFormat(locale, { useGrouping: false }).format(year);
  return new Intl.DateTimeFormat(locale, opts)
    .formatToParts(d)
    .filter((p) => p.type !== "era")
    .map((p) => (p.type === "year" ? yearText : p.value))
    .join("");
}

/** The native's age over a period, in whole years from the natal birth: "23–39",
 * or a single "23" when the period starts and ends in the same year of life.
 * A period that begins before birth (a dasha balance) counts from 0. */
export function ageSpan(birthJd: number, startJd: number, endJd: number): string {
  const years = (jd: number) => Math.max(0, Math.floor((jd - birthJd) / 365.2425));
  const a = years(startJd);
  const b = years(endJd);
  return a === b ? `${a}` : `${a}–${b}`;
}

export function isActive(startJd: number, endJd: number): boolean {
  const now = Date.now();
  return now >= jdToDate(startJd).getTime() && now < jdToDate(endJd).getTime();
}

/** Format degrees-within-sign as D°MM′SS″, truncating (not rounding) each
 * component — matching how Vedic software shows "completed" degrees. */
export function dms(deg: number): string {
  const x = ((deg % 30) + 30) % 30;
  const d = Math.floor(x);
  const mFull = (x - d) * 60;
  const m = Math.floor(mFull);
  const s = Math.floor((mFull - m) * 60);
  return `${d}°${String(m).padStart(2, "0")}′${String(s).padStart(2, "0")}″`;
}

/** Decimal degrees → {deg, min, sec, hemisphere} for a latitude/longitude axis. */
export function dmsParts(dec: number, axis: "lat" | "lon") {
  // -0 counts as south/west: it is what fromDms gives for 0° with S/W chosen,
  // and reading it as N/E would flip the hemisphere while the user types.
  const south = dec < 0 || Object.is(dec, -0);
  const hemi = south ? (axis === "lat" ? "S" : "W") : axis === "lat" ? "N" : "E";
  const total = Math.round(Math.abs(dec || 0) * 3600);
  return {
    deg: Math.floor(total / 3600),
    min: Math.floor((total % 3600) / 60),
    sec: total % 60,
    hemi,
  };
}
export function fromDms(deg: number, min: number, sec: number, hemi: string): number {
  const v = Math.abs(deg) + min / 60 + sec / 3600;
  return hemi === "S" || hemi === "W" ? -v : v;
}

/** The zodiac a chart was cast in, for the footer: the sidereal ayanamsa and
 * its value, or "Tropical" — plus the nakshatras' own zodiac when they are
 * reckoned apart from the signs (tropical signs, sidereal nakshatras). */
export function zodiacLine(c: {
  ayanamsaName: string;
  ayanamsa: number;
  nakshatraAyanamsaName?: string | null;
  nakshatraAyanamsa?: number | null;
}): string {
  if (c.ayanamsaName !== "Tropical") return `Sidereal · ${c.ayanamsaName} ${c.ayanamsa.toFixed(4)}°`;
  if (!c.nakshatraAyanamsaName) return "Tropical";
  return `Tropical · nakshatras: ${c.nakshatraAyanamsaName} ${(c.nakshatraAyanamsa ?? 0).toFixed(4)}°`;
}

/** A readable label for the Calculation → Ayanamsa setting (its menu id). */
export function zodiacSettingLabel(setting: string): string {
  if (setting === "Tropical") return "Tropical zodiac";
  if (setting === "TropicalSpica") return "Tropical zodiac, Spica nakshatras";
  return `${setting} ayanamsa`;
}

/** The short weekday of a Julian Day (UT) where the chart is (`zone`). The
 * same in either calendar: a Julian date and its Gregorian twin are one day. */
export function fmtWeekday(jd: number, zone = "+00:00", locale: string | undefined = undefined): string {
  const { year, month, day } = zonedYmd(jd, zone);
  const sunday0 = (dayNumber("Gregorian", year, month, day) + 1) % 7;
  // Any week will do for the name: 2 Jan 2000 was a Sunday.
  return new Intl.DateTimeFormat(locale, { weekday: "short", timeZone: "UTC" }).format(
    new Date(Date.UTC(2000, 0, 2 + sunday0)),
  );
}
