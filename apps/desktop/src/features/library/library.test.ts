import { describe, expect, it } from "vitest";
import { LANGUAGES } from "../../i18n";
import { CATEGORIES, filterLibrary, loadBuiltins, mergeLibrary, type BuiltinPrompt } from "./library";

describe("ready-made prompts", () => {
  it("every language has the same 21 prompts, complete and in the same categories", async () => {
    const english = await loadBuiltins("en");
    expect(english).toHaveLength(21);
    for (const language of LANGUAGES) {
      const list = await loadBuiltins(language);
      expect(list.map((p) => p.key), language).toEqual(english.map((p) => p.key));
      expect(list.map((p) => p.category), language).toEqual(english.map((p) => p.category));
      for (const prompt of list) {
        expect(CATEGORIES, `${language}:${prompt.key}`).toContain(prompt.category);
        for (const field of [prompt.title, prompt.summary, prompt.text]) expect(field.trim(), `${language}:${prompt.key}`).not.toBe("");
      }
    }
  });

  it("each translation is really translated", async () => {
    const english = await loadBuiltins("en");
    for (const language of LANGUAGES.filter((l) => l !== "en")) {
      const list = await loadBuiltins(language);
      const same = list.filter((p, i) => p.text === english[i]?.text);
      expect(same.map((p) => p.key), language).toEqual([]);
    }
  });
});

const builtin = (key: string, category: BuiltinPrompt["category"]): BuiltinPrompt => ({ key, category, title: key.toUpperCase(), summary: `${key} summary`, text: `${key} text` });

describe("mergeLibrary and filterLibrary", () => {
  const entries = mergeLibrary([builtin("bug", "fix"), builtin("seo", "web")], {
    favorites: ["builtin:seo", "user:2"],
    prompts: [
      { id: "user:1", title: "Old", category: "", text: "\n first line\nmore", updated: 1 },
      { id: "user:2", title: "New", category: "fix", text: "deploy steps", updated: 5 },
    ],
  });

  it("lists ready-made prompts first, then own prompts newest first", () => {
    expect(entries.map((e) => e.id)).toEqual(["builtin:bug", "builtin:seo", "user:2", "user:1"]);
    expect(entries.find((e) => e.id === "user:1")?.summary).toBe(" first line");
  });

  it("filters by favourites, own prompts, category and text", () => {
    expect(filterLibrary(entries, "favorites", "").map((e) => e.id)).toEqual(["builtin:seo", "user:2"]);
    expect(filterLibrary(entries, "mine", "").map((e) => e.id)).toEqual(["user:2", "user:1"]);
    expect(filterLibrary(entries, "fix", "").map((e) => e.id)).toEqual(["builtin:bug", "user:2"]);
    expect(filterLibrary(entries, "all", "DEPLOY").map((e) => e.id)).toEqual(["user:2"]);
  });
});
