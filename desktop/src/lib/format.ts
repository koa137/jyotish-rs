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
  const hemi = dec < 0 ? (axis === "lat" ? "S" : "W") : axis === "lat" ? "N" : "E";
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
