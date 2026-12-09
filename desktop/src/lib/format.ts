// --- formatting helpers ------------------------------------------------------

function jdToDate(jd: number): Date {
  return new Date((jd - 2440587.5) * 86400000);
}

export function fmtDate(jd: number): string {
  return jdToDate(jd).toLocaleDateString(undefined, {
    year: "numeric",
    month: "short",
    day: "numeric",
  });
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
