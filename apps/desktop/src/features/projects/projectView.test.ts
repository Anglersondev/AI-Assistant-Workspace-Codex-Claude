import { describe, expect, it } from "vitest";
import en from "../../i18n/en.json";
import type { ListedProject } from "../../lib/workspaceIpc";
import { actionView, blockerKey, filterProjects, findingView, problemKey, projectLanguage, sortFindings } from "./projectView";

const project = (name: string, extra: Partial<ListedProject> = {}): ListedProject => ({
  path: `/p/${name}`,
  name,
  favorite: false,
  last_opened: 0,
  profile: {},
  exists: true,
  ...extra,
});

describe("findingView", () => {
  it("formats sizes for size findings and keeps counts as numbers", () => {
    const near = findingView({ id: "codex_near_limit", path: "AGENTS.md", value: 30000 }, "en");
    expect(near.tone).toBe("warn");
    expect(String(near.values.value)).toMatch(/^30\s?kB$/i);
    const lines = findingView({ id: "long_file", path: "CLAUDE.md", value: 250 }, "en");
    expect(lines.values.value).toBe(250);
  });

  it("names the agent instead of its id", () => {
    expect(findingView({ id: "skill_one_agent", path: "deploy", detail: "claude" }, "en").values.detail).toBe("Claude Code");
  });

  it("shows unknown findings raw instead of hiding them", () => {
    const view = findingView({ id: "future_check", path: "x" }, "en");
    expect(view.key).toBe("find.unknown");
    expect(view.values.id).toBe("future_check");
  });

  it("puts problems before warnings and notes, keeping order otherwise", () => {
    const sorted = sortFindings([
      { tone: "info" as const, n: 1 },
      { tone: "bad" as const, n: 2 },
      { tone: "warn" as const, n: 3 },
      { tone: "bad" as const, n: 4 },
    ]);
    expect(sorted.map((f) => f.n)).toEqual([2, 4, 3, 1]);
  });
});

describe("organize and restore wording", () => {
  it("has a sentence for every action kind", () => {
    const views = [
      actionView({ kind: "create", path: "AGENTS.md" }),
      actionView({ kind: "create_from", path: "AGENTS.md", from: "CLAUDE.md" }),
      actionView({ kind: "rewrite", path: "CLAUDE.md", reason: "claude_imports_agents" }),
      actionView({ kind: "rewrite", path: "AGENTS.md", reason: "agents_from_v1" }),
      actionView({ kind: "move", path: "PROMPTS" }),
      actionView({ kind: "create_folder", path: "CODE" }),
      actionView({ kind: "skill", name: "plan-change", from: "PROMPTS/PLAN.md", agents: ["codex", "claude"] }),
      actionView({ kind: "skill", name: "wrap-up", from: null, agents: ["claude"] }),
    ];
    for (const view of views) expect(view.key in en, view.key).toBe(true);
    expect(views[6]?.values.agents).toBe("Codex CLI + Claude Code");
  });

  it("maps blockers and ZIP problems to known keys, with a fallback", () => {
    expect(blockerKey("organize.link")).toBe("org.blockLink");
    expect(blockerKey("organize.other")).toBe("org.blockOther");
    expect(problemKey("unsafe_path")).toBe("zip.pUnsafe");
    expect(problemKey("whatever")).toBe("zip.pOther");
  });
});

describe("project list", () => {
  it("shows favourites apart and recents newest first", () => {
    const list = [project("a", { last_opened: 1 }), project("b", { last_opened: 3, favorite: true }), project("c", { last_opened: 2 })];
    const groups = filterProjects(list, "");
    expect(groups.favorites.map((p) => p.name)).toEqual(["b"]);
    expect(groups.recents.map((p) => p.name)).toEqual(["c", "a"]);
  });

  it("searches names and paths without case", () => {
    const list = [project("Site"), project("api", { path: "/clients/ACME/api" })];
    expect(filterProjects(list, "acme").recents.map((p) => p.name)).toEqual(["api"]);
    expect(filterProjects(list, "SITE").recents.map((p) => p.name)).toEqual(["Site"]);
  });

  it("uses the project's own language, else the app's", () => {
    expect(projectLanguage(project("x", { profile: { language: "es" } }), "en")).toBe("es");
    expect(projectLanguage(project("x"), "pt-BR")).toBe("pt-BR");
    expect(projectLanguage(null, "ja")).toBe("ja");
  });
});
