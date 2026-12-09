/** The Gregorian and Julian calendars (mirrors jyotish-core's calendar
 * module). Astronomical year numbering: 1 BCE is year 0. */
export type Calendar = "Gregorian" | "Julian";

const fdiv = (a: number, b: number) => Math.floor(a / b);

/** The Julian Day Number of a calendar date. */
export function dayNumber(cal: Calendar, year: number, month: number, day: number): number {
  const a = fdiv(14 - month, 12);
  const y = year + 4800 - a;
  const m = month + 12 * a - 3;
  const base = day + fdiv(153 * m + 2, 5) + 365 * y + fdiv(y, 4);
  return cal === "Gregorian" ? base - fdiv(y, 100) + fdiv(y, 400) - 32045 : base - 32083;
}

/** The calendar date of a Julian Day Number, as [year, month, day]. */
export function dateOf(cal: Calendar, jdn: number): [number, number, number] {
  let b = 0;
  let c: number;
  if (cal === "Gregorian") {
    const a = jdn + 32044;
    b = fdiv(4 * a + 3, 146097);
    c = a - fdiv(146097 * b, 4);
  } else {
    c = jdn + 32082;
  }
  const d = fdiv(4 * c + 3, 1461);
  const e = c - fdiv(1461 * d, 4);
  const m = fdiv(5 * e + 2, 153);
  return [100 * b + d - 4800 + fdiv(m, 10), m + 3 - 12 * fdiv(m, 10), e - fdiv(153 * m + 2, 5) + 1];
}

/** The same day in another calendar, or null when `from` has no such date. */
export function convertDate(
  from: Calendar,
  to: Calendar,
  year: number,
  month: number,
  day: number,
): [number, number, number] | null {
  if (![year, month, day].every(Number.isInteger) || month < 1 || month > 12 || day < 1 || day > 31) return null;
  const jdn = dayNumber(from, year, month, day);
  const [y, m, d] = dateOf(from, jdn);
  return y === year && m === month && d === day ? dateOf(to, jdn) : null;
}

/** A chart's calendar from its stored value; anything but "Julian" is Gregorian. */
export const calendarOf = (v: string | null | undefined): Calendar => (v === "Julian" ? "Julian" : "Gregorian");

/** A Gregorian "YYYY-MM-DD" written in `cal` (unchanged for Gregorian or
 * anything unparsable). */
export function inCalendar(gregorian: string, cal: Calendar): string {
  if (cal === "Gregorian") return gregorian;
  const m = /^(-?\d+)-(\d{1,2})-(\d{1,2})$/.exec(gregorian);
  const c = m && convertDate("Gregorian", cal, Number(m[1]), Number(m[2]), Number(m[3]));
  if (!c) return gregorian;
  const pad = (n: number, w = 2) => String(n).padStart(w, "0");
  return `${pad(c[0], 4)}-${pad(c[1])}-${pad(c[2])}`;
}

/** Whether `<input type="date">` can hold `date`: the browser empties any
 * value that isn't a padded, real Gregorian YYYY-MM-DD, which would hide the
 * date still being cast. */
export function pickerCanShow(date: string): boolean {
  if (date === "") return true;
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(date);
  return !!m && convertDate("Gregorian", "Gregorian", Number(m[1]), Number(m[2]), Number(m[3])) !== null;
}
