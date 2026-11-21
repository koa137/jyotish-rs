/** Three-letter nakshatra abbreviations for chart labels (Parasara's Light's
 * set), by the backend's nakshatra name. */
const NAKSHATRA_ABBR: Record<string, string> = {
  Ashwini: "Asw",
  Bharani: "Bha",
  Krittika: "Kri",
  Rohini: "Roh",
  Mrigashira: "Mrg",
  Ardra: "Ard",
  Punarvasu: "Pun",
  Pushya: "Pus",
  Ashlesha: "Asl",
  Magha: "Mag",
  "Purva Phalguni": "PPh",
  "Uttara Phalguni": "UPh",
  Hasta: "Has",
  Chitra: "Cht",
  Swati: "Swa",
  Vishakha: "Vis",
  Anuradha: "Anu",
  Jyeshtha: "Jye",
  Mula: "Mul",
  "Purva Ashadha": "PSh",
  "Uttara Ashadha": "USh",
  Shravana: "Shr",
  Dhanishta: "Dha",
  Shatabhisha: "Sat",
  "Purva Bhadrapada": "PBh",
  "Uttara Bhadrapada": "UBh",
  Revati: "Rev",
};

export const nakshatraAbbr = (name: string): string => NAKSHATRA_ABBR[name] ?? name.slice(0, 3);

/** Degrees within the sign as the chart prints them, e.g. 16°28'. */
export const fmtSignDegree = (deg: number): string => {
  const whole = Math.floor(deg);
  const min = Math.floor((deg - whole) * 60);
  return `${whole}°${String(min).padStart(2, "0")}'`;
};

/** A body's label after its name in nakshatra mode, e.g. "16°28' PSh". */
export const nakshatraLabel = (degreeInSign: number, nakshatra: string): string =>
  `${fmtSignDegree(degreeInSign)} ${nakshatraAbbr(nakshatra)}`;
