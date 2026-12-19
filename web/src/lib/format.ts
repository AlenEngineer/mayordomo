/** Spanish words and dates, and the small helpers every page shares. */

export const MONTHS = ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"];

export function monthName(month: number): string {
  return MONTHS[month - 1] ?? String(month);
}

/** "octubre de 2026 a septiembre de 2027" for church year 2026 starting in October. */
export function churchYearSpan(year: number, starts: number): string {
  if (starts === 1) return `enero a diciembre de ${year}`;
  return `${monthName(starts)} de ${year} a ${monthName(starts - 1)} de ${year + 1}`;
}

const longFormat = new Intl.DateTimeFormat("es", { dateStyle: "long", timeZone: "UTC" });
const dayFormat = new Intl.DateTimeFormat("es", { weekday: "long", day: "numeric", month: "long", timeZone: "UTC" });
const dayMonthFormat = new Intl.DateTimeFormat("es", { day: "numeric", month: "long", timeZone: "UTC" });
const shortDay = new Intl.DateTimeFormat("es", { weekday: "short", timeZone: "UTC" });
const conjunction = new Intl.ListFormat("es", { type: "conjunction" });

const utc = (iso: string) => new Date(`${iso.slice(0, 10)}T00:00:00Z`);
const capital = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);

/** "22 de noviembre de 2026" for "2026-11-22". */
export function longDate(iso: string): string {
  return longFormat.format(utc(iso));
}

/** "Martes 8 de diciembre" for "2026-12-08". */
export function dayDate(iso: string): string {
  return capital(dayFormat.format(utc(iso)).replace(",", ""));
}

/** "1 de diciembre". */
export function dayMonth(iso: string): string {
  return dayMonthFormat.format(utc(iso));
}

/** The stacked date of a row: "Mar" over 8. */
export function dateMark(iso: string): { day: string; n: number } {
  return { day: capital(shortDay.format(utc(iso)).replace(".", "")), n: utc(iso).getUTCDate() };
}

/** Today as `YYYY-MM-DD`, in UTC like the server's church year. */
export function today(): string {
  return new Date().toISOString().slice(0, 10);
}

export function addDays(iso: string, days: number): string {
  const d = utc(iso);
  d.setUTCDate(d.getUTCDate() + days);
  return d.toISOString().slice(0, 10);
}

/** "Anciano y Tesorero". */
export function andList(items: string[]): string {
  return conjunction.format(items);
}

/** "1 punto", "3 puntos". */
export function count(n: number, one: string, many: string): string {
  return n === 1 ? `1 ${one}` : `${n} ${many}`;
}

/** Lowercase with accents removed, so a search for "jovenes" finds "Jóvenes". */
export function fold(text: string): string {
  return text.normalize("NFD").replace(/\p{Diacritic}/gu, "").toLowerCase();
}

/**
 * An attachment that hides an element unless the text it shows, with `extra`,
 * holds `query`, accents and case ignored: a search finds what the reader sees.
 */
export function matching(query: string, extra = "") {
  return (node: HTMLElement) => {
    node.hidden = query !== "" && !fold(`${node.textContent} ${extra}`).includes(fold(query));
  };
}

/** Storage that may be missing (private windows, blocked site data). */
export const saved = {
  get<T>(key: string): T | null {
    try {
      const text = localStorage.getItem(key);
      return text ? (JSON.parse(text) as T) : null;
    } catch {
      return null;
    }
  },
  set(key: string, value: unknown) {
    try {
      localStorage.setItem(key, JSON.stringify(value));
    } catch {
      // The draft only lives on screen, then.
    }
  },
  remove(key: string) {
    try {
      localStorage.removeItem(key);
    } catch {
      // Nothing was stored.
    }
  },
};
