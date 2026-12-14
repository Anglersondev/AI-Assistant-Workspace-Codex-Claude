import { createContext, useCallback, useContext, useEffect, useMemo, useState, type ReactNode } from "react";
import en from "./en.json";

/** English is the default and the reference every other dictionary must match. */
export const DEFAULT_LANGUAGE = "en";
export const LANGUAGES = ["en", "pt-BR", "es", "fr", "de", "it", "zh-CN", "ja", "ko", "ru"] as const;
export type Language = (typeof LANGUAGES)[number];
export type LanguagePreference = Language | "auto";
export type MessageKey = keyof typeof en;
export type Dictionary = Record<MessageKey, string>;

/**
 * English ships in the main bundle; every other language is a separate file
 * loaded only when chosen, so the app does not carry nine unused dictionaries.
 */
const LOADERS: Record<Exclude<Language, "en">, () => Promise<{ default: Dictionary }>> = {
  "pt-BR": () => import("./pt-BR.json"),
  es: () => import("./es.json"),
  fr: () => import("./fr.json"),
  de: () => import("./de.json"),
  it: () => import("./it.json"),
  "zh-CN": () => import("./zh-CN.json"),
  ja: () => import("./ja.json"),
  ko: () => import("./ko.json"),
  ru: () => import("./ru.json"),
};

const loaded: Partial<Record<Language, Dictionary>> = { en };

/** A language's dictionary, loading it the first time. */
export async function loadDictionary(language: Language): Promise<Dictionary> {
  const ready = loaded[language];
  if (ready) return ready;
  const dictionary = (await LOADERS[language as Exclude<Language, "en">]()).default;
  loaded[language] = dictionary;
  return dictionary;
}

/** Each language's own name, for the language menu. */
export const LANGUAGE_NAMES: Record<Language, string> = {
  en: "English",
  "pt-BR": "Português (Brasil)",
  es: "Español",
  fr: "Français",
  de: "Deutsch",
  it: "Italiano",
  "zh-CN": "简体中文",
  ja: "日本語",
  ko: "한국어",
  ru: "Русский",
};

/** Picks the closest supported language from the system's list. */
export function detectLanguage(preferred: readonly string[]): Language {
  for (const tag of preferred) {
    const lower = tag.toLowerCase().replace("_", "-");
    if (lower.startsWith("pt")) return "pt-BR";
    if (lower.startsWith("zh")) return "zh-CN";
    const base = lower.split("-")[0];
    const match = LANGUAGES.find((language) => language === base);
    if (match) return match;
  }
  return DEFAULT_LANGUAGE;
}

export function resolveLanguage(preference: LanguagePreference, system: readonly string[]): Language {
  return preference === "auto" ? detectLanguage(system) : preference;
}

/** Replaces {name} markers. Unknown markers are left visible on purpose. */
export function format(template: string, values: Record<string, string | number> = {}): string {
  return template.replace(/\{(\w+)\}/g, (marker, name: string) =>
    name in values ? String(values[name]) : marker,
  );
}

type Translate = (key: MessageKey, values?: Record<string, string | number>) => string;
const I18nContext = createContext<{ language: Language; t: Translate } | null>(null);

export function I18nProvider({ language, children }: { language: Language; children: ReactNode }) {
  // English until the chosen language's file has loaded (usually before the first paint; see main.tsx).
  const [dictionary, setDictionary] = useState<{ language: Language; words: Dictionary }>(() => ({
    language: loaded[language] ? language : "en",
    words: loaded[language] ?? en,
  }));
  useEffect(() => {
    let current = true;
    loadDictionary(language).then(
      (words) => current && setDictionary({ language, words }),
      () => current && setDictionary({ language: "en", words: en }),
    );
    return () => {
      current = false;
    };
  }, [language]);
  const words = dictionary.language === language || !loaded[language] ? dictionary.words : (loaded[language] as Dictionary);
  const t = useCallback<Translate>((key, values) => format(words[key] ?? en[key] ?? key, values), [words]);
  const value = useMemo(() => ({ language, t }), [language, t]);
  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
}

export function useI18n() {
  const context = useContext(I18nContext);
  if (!context) throw new Error("useI18n outside I18nProvider");
  return context;
}
