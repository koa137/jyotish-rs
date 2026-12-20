import { calendarOf, type Calendar } from "./calendar";
import { parseRoddenRating, type RoddenRating } from "./rodden";
import { shiftBirthTime } from "./rectify";
import type { BirthPayload } from "./types";

/** The native's sex, for the yogas that read differently for men and women;
 * null when not recorded. */
export type Sex = "Male" | "Female";
export const sexOf = (s: string | null | undefined): Sex | null => (s === "Male" || s === "Female" ? s : null);

/** One open chart's birth data: what its tab casts, saves and restores. */
export type BirthRecord = {
  name: string;
  place: string;
  /** "YYYY-MM-DD" in `calendar`. */
  date: string;
  /** "HH:MM" or "HH:MM:SS". */
  time: string;
  timezone: string;
  calendar: Calendar;
  latitude: number;
  longitude: number;
  category: string | null;
  roddenRating: RoddenRating | null;
  sex: Sex | null;
  /** The saved chart this tab is, or null while unsaved. */
  chartId: string | null;
};

/** The calculation settings every cast carries (from the menus). */
export type CastSettings = Pick<BirthPayload, "ayanamsa" | "node" | "varga_methods" | "karaka_scheme" | "calc">;

/** The wall-clock moment cast: the recorded time shifted by the rectification offset. */
export function castMoment(b: BirthRecord, offset: number): { date: string; time: string } {
  return shiftBirthTime(b.date, b.time, offset, b.calendar) ?? { date: b.date, time: b.time };
}

/** The backend payload for a birth record, or the message for input that can't be cast. */
export function birthPayload(b: BirthRecord, offset: number, s: CastSettings): BirthPayload | { error: string } {
  const m = castMoment(b, offset);
  const [year, month, day] = m.date.split("-").map(Number);
  const [hour, minute, second = 0] = m.time.split(":").map(Number);
  if (![year, month, day, hour, minute, second, b.latitude, b.longitude].every((n) => Number.isFinite(n)))
    return { error: "Please enter a valid date, time, and coordinates." };
  if (year < 1 || year > 3000) return { error: "Year must be between 1 and 3000." };
  return {
    year,
    month,
    day,
    hour,
    minute,
    second,
    timezone: b.timezone,
    latitude: b.latitude,
    longitude: b.longitude,
    calendar: b.calendar,
    ...(b.sex ? { sex: b.sex } : {}),
    ...s,
  };
}

/** A tab's label: the chart's name, else the first part of its place. */
export function tabTitle(b: BirthRecord): string {
  return b.name.trim() || b.place.split(",")[0].trim() || "Untitled";
}

/** Close tab `id`. The active tab stays unless it was the one closed; then its
 * right-hand neighbour (or, for the last tab, its left) becomes active. */
export function closeTab<T extends { id: string }>(
  tabs: T[],
  active: string | null,
  id: string,
): { tabs: T[]; active: string | null } {
  const i = tabs.findIndex((t) => t.id === id);
  if (i < 0) return { tabs, active };
  const rest = tabs.filter((t) => t.id !== id);
  if (active !== id) return { tabs: rest, active };
  return { tabs: rest, active: (rest[i] ?? rest[i - 1])?.id ?? null };
}

/** Open charts as saved in settings; anything malformed is dropped. */
export function parseOpenCharts(v: unknown): BirthRecord[] {
  if (!Array.isArray(v)) return [];
  const str = (x: unknown) => (typeof x === "string" ? x : null);
  const num = (x: unknown) => (typeof x === "number" && Number.isFinite(x) ? x : null);
  const out: BirthRecord[] = [];
  for (const r of v) {
    if (!r || typeof r !== "object") continue;
    const o = r as Record<string, unknown>;
    const [place, date, time, timezone] = [str(o.place), str(o.date), str(o.time), str(o.timezone)];
    const [latitude, longitude] = [num(o.latitude), num(o.longitude)];
    if (place === null || date === null || time === null || timezone === null) continue;
    if (latitude === null || longitude === null) continue;
    out.push({
      name: str(o.name) ?? "",
      place,
      date,
      time,
      timezone,
      calendar: calendarOf(str(o.calendar)),
      latitude,
      longitude,
      category: str(o.category),
      roddenRating: parseRoddenRating(str(o.roddenRating)),
      sex: sexOf(str(o.sex)),
      chartId: str(o.chartId),
    });
  }
  return out;
}
