import en from "../i18n/en.json";
import type { MessageKey } from "../i18n";
import { OutsideAppError, type CommandError } from "./ipc";

type Translate = (key: MessageKey, values?: Record<string, string | number>) => string;

/**
 * A backend error as a sentence in the reader's language. Known codes have
 * their own text; anything else shows the backend's detail as it is.
 */
export function describeError(t: Translate, error: unknown): string {
  if (error instanceof OutsideAppError) return t("err.outside_app");
  if (typeof error === "object" && error && "code" in error) {
    const { code, detail } = error as CommandError;
    const key = `err.${code}`;
    if (key in en) return t(key as MessageKey, { detail: String(detail ?? "") });
    return t("err.generic", { detail: String(detail ?? code) });
  }
  return t("err.generic", { detail: String(error) });
}
