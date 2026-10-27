/** Proleptic Gregorian date with astronomical year numbering: 0 = 1 BCE. */
export function parseCivilDate(value: string): { year: number; month: number; day: number } | null {
  const match = /^(-?\d{1,4})-(\d{2})-(\d{2})$/.exec(value.trim());
  if (!match) return null;
  const year = Number(match[1]), month = Number(match[2]), day = Number(match[3]);
  if (year < -2999 || year > 3000 || month < 1 || month > 12) return null;
  const leap = year % 4 === 0 && (year % 100 !== 0 || year % 400 === 0);
  const days = [31, leap ? 29 : 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
  if (day < 1 || day > days[month - 1]) return null;
  return { year, month, day };
}
