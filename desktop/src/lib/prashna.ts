/** Where Prashna (horary) charts are cast: remembered between sessions. */
export interface PrashnaPlace {
  place: string;
  latitude: number;
  longitude: number;
  timezone: string;
}

/** The birth fields for a Prashna cast at `now` (civil time in its place's zone). */
export function prashnaMoment(now: { date: string; time: string; seconds: string }): {
  name: string;
  date: string;
  time: string;
} {
  return { name: `Prashna ${now.date} ${now.time}`, date: now.date, time: `${now.time}:${now.seconds}` };
}

/** A saved Prashna place, or null when the settings value isn't one. */
export function parsePrashnaPlace(v: unknown): PrashnaPlace | null {
  if (!v || typeof v !== "object") return null;
  const p = v as Record<string, unknown>;
  const { place, latitude, longitude, timezone } = p;
  if (typeof place !== "string" || typeof timezone !== "string" || !timezone.trim()) return null;
  if (typeof latitude !== "number" || !Number.isFinite(latitude) || Math.abs(latitude) > 90) return null;
  if (typeof longitude !== "number" || !Number.isFinite(longitude) || Math.abs(longitude) > 180) return null;
  return { place, latitude, longitude, timezone };
}
