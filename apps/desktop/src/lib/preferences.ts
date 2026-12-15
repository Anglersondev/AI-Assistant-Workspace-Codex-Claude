import { DEFAULT_LANGUAGE, LANGUAGES, type Language, type LanguagePreference } from "../i18n";

/**
 * Interface-only preferences (theme, accent, sidebar and language). They hold
 * no project data. Project state lives in the backend's state.json.
 */
export type ThemePreference = "system" | "light" | "dark" | "black";
/** "default" is the app's own green; the rest are macOS accent colours. */
export type AccentPreference = "default" | "blue" | "purple" | "pink" | "red" | "orange" | "yellow" | "green" | "graphite";

export const THEMES: readonly ThemePreference[] = ["system", "light", "dark", "black"];
export const ACCENTS: readonly AccentPreference[] = ["default", "blue", "purple", "pink", "red", "orange", "yellow", "green", "graphite"];

const THEME_KEY = "aiw.theme";
const ACCENT_KEY = "aiw.accent";
const SIDEBAR_KEY = "aiw.sidebar";
const LANGUAGE_KEY = "aiw.language";

function read(key: string): string | null {
  try {
    return window.localStorage.getItem(key);
  } catch {
    return null;
  }
}

function write(key: string, value: string) {
  try {
    window.localStorage.setItem(key, value);
  } catch {
    // Storage can be unavailable; the choice then lasts for this session only.
  }
}

export function loadTheme(): ThemePreference {
  const value = read(THEME_KEY);
  return THEMES.includes(value as ThemePreference) ? (value as ThemePreference) : "system";
}

export function saveTheme(value: ThemePreference) {
  write(THEME_KEY, value);
}

export function loadAccent(): AccentPreference {
  const value = read(ACCENT_KEY);
  return ACCENTS.includes(value as AccentPreference) ? (value as AccentPreference) : "default";
}

export function saveAccent(value: AccentPreference) {
  write(ACCENT_KEY, value);
}

/** Whether the sidebar is shown. Shown unless the person hid it. */
export function loadSidebar(): boolean {
  return read(SIDEBAR_KEY) !== "hidden";
}

export function saveSidebar(shown: boolean) {
  write(SIDEBAR_KEY, shown ? "shown" : "hidden");
}

/** The look the window takes: "system" resolves to light or dark. */
export function resolvedTheme(theme: ThemePreference, systemDark: boolean): "light" | "dark" | "black" {
  if (theme === "system") return systemDark ? "dark" : "light";
  return theme;
}

/** English unless the person picked another language or "Automatic". */
export function loadLanguage(): LanguagePreference {
  const value = read(LANGUAGE_KEY);
  if (value === "auto") return "auto";
  return LANGUAGES.includes(value as Language) ? (value as Language) : DEFAULT_LANGUAGE;
}

export function saveLanguage(value: LanguagePreference) {
  write(LANGUAGE_KEY, value);
}

/** Whether the person picked a language, or the app still uses the default. */
export function languageChosen(): boolean {
  return read(LANGUAGE_KEY) !== null;
}

const PROJECT_PARENT_KEY = "aiw.projectParent";
const V1_NOTICE_KEY = "aiw.v1Notice";

/** The folder new projects go in, last chosen (or brought from version 1). */
export function loadProjectParent(): string | null {
  return read(PROJECT_PARENT_KEY) || null;
}

export function saveProjectParent(path: string) {
  write(PROJECT_PARENT_KEY, path);
}

/** Whether the Overview may still offer to import version 1's data. */
export function v1NoticeShown(): boolean {
  return read(V1_NOTICE_KEY) === null;
}

/** Stops offering it: after an import, or when the person says "Not now". */
export function hideV1Notice() {
  write(V1_NOTICE_KEY, "hidden");
}

/** Every interface preference the app stores, the terminal's included. */
export const INTERFACE_KEYS = [THEME_KEY, ACCENT_KEY, SIDEBAR_KEY, LANGUAGE_KEY, "aiw.terminal"] as const;

/**
 * Forgets the look, language and terminal choices. Projects, accounts, the
 * library and anything else kept by the backend are not touched.
 */
export function resetInterfacePrefs() {
  for (const key of INTERFACE_KEYS) {
    try {
      window.localStorage.removeItem(key);
    } catch {
      // Nothing stored, nothing to forget.
    }
  }
}
