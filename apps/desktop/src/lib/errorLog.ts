/**
 * Errors the backend returned since the app opened, newest last. Kept in
 * memory only, for the Diagnostics page and its report; never written to
 * disk or sent anywhere.
 */
export interface LoggedError {
  /** Local time with its offset, such as 2026-12-14T20:10:05-03:00. */
  at: string;
  code: string;
  detail: string;
}

export const ERROR_LOG_LIMIT = 50;

let entries: LoggedError[] = [];
const listeners = new Set<() => void>();

/** ISO 8601 in local time with the offset, so a report reads like the clock on the wall. */
export function localIso(date: Date = new Date()): string {
  const pad = (n: number) => String(Math.abs(n)).padStart(2, "0");
  const offset = -date.getTimezoneOffset();
  const sign = offset >= 0 ? "+" : "-";
  return (
    `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}` +
    `T${pad(date.getHours())}:${pad(date.getMinutes())}:${pad(date.getSeconds())}` +
    `${sign}${pad(Math.trunc(offset / 60))}:${pad(offset % 60)}`
  );
}

/** Records a backend error (an object with `code`); anything else is ignored. */
export function recordError(command: string, error: unknown, now: Date = new Date()) {
  if (typeof error !== "object" || error === null || !("code" in error)) return;
  const { code, detail } = error as { code: unknown; detail?: unknown };
  entries = [...entries, { at: localIso(now), code: String(code), detail: `${command}: ${String(detail ?? "")}` }].slice(-ERROR_LOG_LIMIT);
  listeners.forEach((listener) => listener());
}

export function recentErrors(): LoggedError[] {
  return entries;
}

export function clearErrors() {
  entries = [];
  listeners.forEach((listener) => listener());
}

export function subscribeErrors(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}
