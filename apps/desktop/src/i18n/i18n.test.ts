import { beforeAll, describe, expect, it } from "vitest";
import { LANGUAGES, detectLanguage, format, loadDictionary, type Dictionary, type Language } from ".";

const DICTIONARIES = {} as Record<Language, Dictionary>;
beforeAll(async () => {
  for (const language of LANGUAGES) DICTIONARIES[language] = await loadDictionary(language);
});

const markers = (text: string) => [...text.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort();

describe("dictionaries", () => {
  const reference = () => DICTIONARIES.en;

  it.each(LANGUAGES)("%s has exactly the same keys as English", (language) => {
    expect(Object.keys(DICTIONARIES[language]).sort()).toEqual(Object.keys(reference()).sort());
  });

  it.each(LANGUAGES)("%s keeps the same {markers} in every message", (language) => {
    for (const [key, text] of Object.entries(reference())) {
      expect(markers(DICTIONARIES[language][key as keyof Dictionary]), `${language}:${key}`).toEqual(markers(text));
    }
  });

  it.each(LANGUAGES)("%s has no empty message", (language) => {
    for (const [key, text] of Object.entries(DICTIONARIES[language])) expect(text.trim(), key).not.toBe("");
  });
});

describe("detectLanguage", () => {
  it("maps system languages to the supported ones", () => {
    expect(detectLanguage(["pt-PT"])).toBe("pt-BR");
    expect(detectLanguage(["es-MX", "en"])).toBe("es");
    expect(detectLanguage(["de-DE", "en-GB"])).toBe("de");
    expect(detectLanguage(["zh-Hans-CN"])).toBe("zh-CN");
    expect(detectLanguage(["ja_JP"])).toBe("ja");
    expect(detectLanguage(["nl-NL", "ko-KR"])).toBe("ko");
    expect(detectLanguage(["nl-NL"])).toBe("en");
  });
});

describe("language list", () => {
  it("has the ten languages, English first", () => {
    expect(LANGUAGES).toEqual(["en", "pt-BR", "es", "fr", "de", "it", "zh-CN", "ja", "ko", "ru"]);
  });

  it("differs from English where a translation is expected", () => {
    for (const language of LANGUAGES.filter((l) => l !== "en")) {
      expect(DICTIONARIES[language]["nav.overview"], language).not.toBe(DICTIONARIES.en["nav.overview"]);
    }
  });
});

describe("format", () => {
  it("fills known markers and leaves unknown ones visible", () => {
    expect(format("{a} e {b}", { a: 1 })).toBe("1 e {b}");
  });
});
