import type { SpecialPoint } from "./types";

/** The special lagnas and upagrahas a chart can show, by the backend's name,
 * with the abbreviation drawn on the wheel. Lagnas take the conventional
 * two-letter form (HL, GL); the upagrahas three letters (Gul, Man). */
export const POINT_GROUPS: { label: string; points: [name: string, abbr: string][] }[] = [
  {
    label: "Special lagnas",
    points: [
      ["Bhava Lagna", "BL"],
      ["Hora Lagna", "HL"],
      ["Ghati Lagna", "GL"],
      ["Varnada Lagna", "VL"],
      ["Sree Lagna", "SL"],
      ["Pranapada Lagna", "PP"],
      ["Indu Lagna", "IL"],
      ["Bhrigu Bindu", "BB"],
    ],
  },
  {
    label: "Upagrahas",
    points: [
      ["Gulika", "Gul"],
      ["Maandi", "Man"],
      ["Dhooma", "Dhu"],
      ["Vyatipata", "Vya"],
      ["Parivesha", "Par"],
      ["Indra Chapa", "IC"],
      ["Upaketu", "UK"],
      ["Kaala", "Kal"],
      ["Mrityu", "Mri"],
    ],
  },
  { label: "Tajaka charts", points: [["Muntha", "Mun"]] },
];

const ABBR: Record<string, string> = Object.fromEntries(POINT_GROUPS.flatMap((g) => g.points));

/** A point's abbreviation on the wheel (an unlisted point: its first three letters). */
export const pointAbbr = (name: string): string => ABBR[name] ?? name.slice(0, 3);

const RASHIS = [
  "Aries",
  "Taurus",
  "Gemini",
  "Cancer",
  "Leo",
  "Virgo",
  "Libra",
  "Scorpio",
  "Sagittarius",
  "Capricorn",
  "Aquarius",
  "Pisces",
];

/** A special point's longitude in its chart (sign + degree within it). */
export const pointLongitude = (p: SpecialPoint): number => Math.max(0, RASHIS.indexOf(p.rashi)) * 30 + p.degreeInSign;
