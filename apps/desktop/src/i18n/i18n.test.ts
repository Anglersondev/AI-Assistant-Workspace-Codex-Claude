import { beforeAll, describe, expect, it } from "vitest";
import { LANGUAGES, detectLanguage, format, loadDictionary, type Dictionary, type Language } from ".";

const DICTIONARIES = {} as Record<Language, Dictionary>;
beforeAll(async () => {
  for (const language of LANGUAGES) DICTIONARIES[language] = await loadDictionary(language);
});

/** Values a message uses, as `{name}` or as `{name, plural, ...}`. */
const markers = (text: string) => {
  const plain = text.replace(/\{(\w+), plural,(?:\s*(?:=\d+|zero|one|two|few|many|other)\s*\{[^{}]*\})+\s*\}/g, "{$1}");
  return [...new Set([...plain.matchAll(/\{(\w+)\}/g)].map((m) => m[1]))].sort();
};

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

  it.each(LANGUAGES)("%s writes every plural block so it can be read, with an other form", (language) => {
    for (const [key, text] of Object.entries(DICTIONARIES[language])) {
      if (!text.includes(", plural,")) continue;
      for (const count of [0, 1, 2, 5, 21]) {
        const shown = format(text, { count, removed: count, total: 9, path: "p", branch: "b" }, language);
        expect(shown, `${language}:${key}`).not.toContain(", plural,");
        expect(shown, `${language}:${key}`).not.toContain("#");
      }
      expect(text, `${language}:${key}`).toMatch(/other\s*\{/);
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

  it("picks the plural form by each language's own rules", () => {
    const en = "{count, plural, one {# change} other {# changes}}";
    expect(format(en, { count: 1 }, "en")).toBe("1 change");
    expect(format(en, { count: 3 }, "en")).toBe("3 changes");
    // French counts 0 as singular.
    const fr = "{count, plural, one {# modification} other {# modifications}}";
    expect(format(fr, { count: 0 }, "fr")).toBe("0 modification");
    const ru = "{count, plural, one {# изменение} few {# изменения} many {# изменений} other {# изменения}}";
    expect(format(ru, { count: 1 }, "ru")).toBe("1 изменение");
    expect(format(ru, { count: 3 }, "ru")).toBe("3 изменения");
    expect(format(ru, { count: 11 }, "ru")).toBe("11 изменений");
    expect(format("{n, plural, =0 {none} other {# left}} in {path}", { n: 0, path: "a" })).toBe("none in a");
    const pt = "{count, plural, one {# mudança} other {# mudanças}} não {count, plural, one {vai} other {vão}} junto.";
    expect(format(pt, { count: 1 }, "pt-BR")).toBe("1 mudança não vai junto.");
    expect(format(pt, { count: 40 }, "pt-BR")).toBe("40 mudanças não vão junto.");
    // Without a number the block stays visible instead of guessing.
    expect(format(en, {})).toBe(en);
  });
});
