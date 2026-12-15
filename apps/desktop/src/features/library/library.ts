import type { Language, MessageKey } from "../../i18n";
import type { LibraryState } from "../../lib/workspaceIpc";

export const CATEGORIES = ["quality", "fix", "build", "web", "plan", "session"] as const;
export type Category = (typeof CATEGORIES)[number];

export const CATEGORY_LABELS: Record<Category, MessageKey> = {
  quality: "lib.catQuality",
  fix: "lib.catFix",
  build: "lib.catBuild",
  web: "lib.catWeb",
  plan: "lib.catPlan",
  session: "lib.catSession",
};

export function isCategory(value: string): value is Category {
  return (CATEGORIES as readonly string[]).includes(value);
}

/** A ready-made prompt as shipped in `prompts/<language>.json`. */
export interface BuiltinPrompt {
  key: string;
  category: Category;
  title: string;
  summary: string;
  text: string;
}

export interface LibraryEntry {
  id: string;
  title: string;
  summary: string;
  text: string;
  category: string;
  builtin: boolean;
  favorite: boolean;
}

export type LibraryFilter = "all" | "favorites" | "mine" | Category;

/**
 * Each language's prompts are a separate file, loaded only when that
 * language is shown.
 */
const LOADERS: Record<Language, () => Promise<{ default: BuiltinPrompt[] }>> = {
  en: () => import("./prompts/en.json") as Promise<{ default: BuiltinPrompt[] }>,
  "pt-BR": () => import("./prompts/pt-BR.json") as Promise<{ default: BuiltinPrompt[] }>,
  es: () => import("./prompts/es.json") as Promise<{ default: BuiltinPrompt[] }>,
  fr: () => import("./prompts/fr.json") as Promise<{ default: BuiltinPrompt[] }>,
  de: () => import("./prompts/de.json") as Promise<{ default: BuiltinPrompt[] }>,
  it: () => import("./prompts/it.json") as Promise<{ default: BuiltinPrompt[] }>,
  "zh-CN": () => import("./prompts/zh-CN.json") as Promise<{ default: BuiltinPrompt[] }>,
  ja: () => import("./prompts/ja.json") as Promise<{ default: BuiltinPrompt[] }>,
  ko: () => import("./prompts/ko.json") as Promise<{ default: BuiltinPrompt[] }>,
  ru: () => import("./prompts/ru.json") as Promise<{ default: BuiltinPrompt[] }>,
};

export async function loadBuiltins(language: Language): Promise<BuiltinPrompt[]> {
  return (await LOADERS[language]()).default;
}

/** Ready-made prompts first, in their shipped order, then the person's own, newest first. */
export function mergeLibrary(builtins: BuiltinPrompt[], state: LibraryState): LibraryEntry[] {
  const favorites = new Set(state.favorites);
  const ready = builtins.map((p) => {
    const id = `builtin:${p.key}`;
    return { id, title: p.title, summary: p.summary, text: p.text, category: p.category, builtin: true, favorite: favorites.has(id) };
  });
  const own = [...state.prompts]
    .sort((a, b) => b.updated - a.updated)
    .map((p) => ({
      id: p.id,
      title: p.title,
      summary: p.text.split("\n").find((line) => line.trim())?.slice(0, 140) ?? "",
      text: p.text,
      category: p.category,
      builtin: false,
      favorite: favorites.has(p.id),
    }));
  return [...ready, ...own];
}

export function filterLibrary(entries: LibraryEntry[], filter: LibraryFilter, query: string): LibraryEntry[] {
  const q = query.trim().toLocaleLowerCase();
  return entries.filter((entry) => {
    if (filter === "favorites" && !entry.favorite) return false;
    if (filter === "mine" && entry.builtin) return false;
    if (filter !== "all" && filter !== "favorites" && filter !== "mine" && entry.category !== filter) return false;
    if (!q) return true;
    return [entry.title, entry.summary, entry.text].some((text) => text.toLocaleLowerCase().includes(q));
  });
}
