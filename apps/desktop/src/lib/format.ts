/** Formatting shared by the project screens. Uses the browser's Intl data, so all ten languages work without extra files. */

/**
 * Bytes in the reader's language, in decimal steps (1 kB = 1000 bytes), as
 * Finder shows sizes and as the unit names say.
 */
export function formatBytes(bytes: number, language: string): string {
  const units = ["byte", "kilobyte", "megabyte", "gigabyte"] as const;
  let value = bytes;
  let unit = 0;
  while (value >= 1000 && unit < units.length - 1) {
    value /= 1000;
    unit += 1;
  }
  const digits = unit === 0 || value >= 100 ? 0 : 1;
  try {
    return new Intl.NumberFormat(language, { style: "unit", unit: units[unit], unitDisplay: "short", maximumFractionDigits: digits }).format(value);
  } catch {
    return `${value.toFixed(digits)} ${["B", "KB", "MB", "GB"][unit]}`;
  }
}

export function formatNumber(value: number, language: string): string {
  try {
    return new Intl.NumberFormat(language).format(value);
  } catch {
    return String(value);
  }
}

/**
 * Rough token count of text loaded into a session: about four bytes per
 * token for English and code. Shown only as an estimate; the real count
 * depends on the model's tokenizer and the language.
 */
export function estimateTokens(bytes: number): number {
  return Math.ceil(bytes / 4);
}

/** "3 days ago", "in 2 hours"… from seconds since 1970. */
export function relativeTime(seconds: number, language: string, now = Date.now()): string {
  const diff = seconds * 1000 - now;
  const steps: [Intl.RelativeTimeFormatUnit, number][] = [
    ["year", 365 * 24 * 3600 * 1000],
    ["month", 30 * 24 * 3600 * 1000],
    ["week", 7 * 24 * 3600 * 1000],
    ["day", 24 * 3600 * 1000],
    ["hour", 3600 * 1000],
    ["minute", 60 * 1000],
  ];
  const format = new Intl.RelativeTimeFormat(language, { numeric: "auto" });
  for (const [unit, size] of steps) {
    if (Math.abs(diff) >= size) return format.format(Math.round(diff / size), unit);
  }
  return format.format(0, "minute");
}

export function formatDate(seconds: number, language: string): string {
  try {
    return new Intl.DateTimeFormat(language, { dateStyle: "medium", timeStyle: "short" }).format(new Date(seconds * 1000));
  } catch {
    return new Date(seconds * 1000).toISOString();
  }
}

/** An ISO date from a file in the reader's format; text that is not a date is shown as written. */
export function formatIsoDate(iso: string, language: string): string {
  const ms = Date.parse(iso);
  return Number.isNaN(ms) ? iso : formatDate(ms / 1000, language);
}

const pad = (n: number) => String(n).padStart(2, "0");

/**
 * Local date and time to the minute, with the UTC offset, as the progress
 * file stores it: `2026-12-14T18:55-03:00`.
 */
export function localIsoMinute(date: Date): string {
  const offset = -date.getTimezoneOffset();
  const sign = offset >= 0 ? "+" : "-";
  const abs = Math.abs(offset);
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}${sign}${pad(Math.floor(abs / 60))}:${pad(abs % 60)}`;
}

/** Last component of a path, for lists and titles. */
export function baseName(path: string): string {
  return path.split(/[\\/]/).filter(Boolean).at(-1) ?? path;
}

/** Folder that contains `path`. */
export function parentOf(path: string): string {
  const trimmed = path.replace(/[\\/]+$/, "");
  const index = Math.max(trimmed.lastIndexOf("/"), trimmed.lastIndexOf("\\"));
  return index > 0 ? trimmed.slice(0, index) : trimmed;
}
