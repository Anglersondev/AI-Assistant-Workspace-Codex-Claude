import type { Language, MessageKey } from "../../i18n";
import { AGENT_NAMES } from "../../lib/agents";
import { formatBytes } from "../../lib/format";
import { PROJECT_LANGUAGES, type Finding, type ListedProject, type OrganizeAction, type ProjectLanguage } from "../../lib/workspaceIpc";

export type Tone = "info" | "ok" | "warn" | "bad";

export interface Message {
  key: MessageKey;
  values: Record<string, string | number>;
}

/** Language of a project's files: the one chosen for it, else the app's. */
export function projectLanguage(project: Pick<ListedProject, "profile"> | null, appLanguage: Language): ProjectLanguage {
  const chosen = project?.profile.language;
  if (chosen && PROJECT_LANGUAGES.includes(chosen)) return chosen;
  return PROJECT_LANGUAGES.includes(appLanguage as ProjectLanguage) ? (appLanguage as ProjectLanguage) : "en";
}

const FINDINGS: Record<string, { key: MessageKey; tone: Tone }> = {
  override: { key: "find.override", tone: "warn" },
  codex_limit: { key: "find.codex_limit", tone: "bad" },
  codex_near_limit: { key: "find.codex_near_limit", tone: "warn" },
  missing_ref: { key: "find.missing_ref", tone: "warn" },
  missing_import: { key: "find.missing_import", tone: "bad" },
  import_depth: { key: "find.import_depth", tone: "warn" },
  claude_misses_agents: { key: "find.claude_misses_agents", tone: "warn" },
  long_file: { key: "find.long_file", tone: "warn" },
  duplicate: { key: "find.duplicate", tone: "warn" },
  no_instructions: { key: "find.no_instructions", tone: "warn" },
  v1_structure: { key: "find.v1_structure", tone: "info" },
  large_progress: { key: "find.large_progress", tone: "warn" },
  checkpoints: { key: "find.checkpoints", tone: "info" },
  large: { key: "find.large", tone: "warn" },
  secret: { key: "find.secret", tone: "bad" },
  skill_one_agent: { key: "find.skill_one_agent", tone: "info" },
};

const SIZE_FINDINGS = new Set(["codex_limit", "codex_near_limit", "large_progress", "large"]);
const TONE_ORDER: Record<Tone, number> = { bad: 0, warn: 1, info: 2, ok: 3 };

/** A finding of the context audit as a sentence and a tone. Unknown ids are shown with their raw fields. */
export function findingView(finding: Finding, language: string): Message & { tone: Tone } {
  const known = FINDINGS[finding.id];
  const detail = finding.detail === "codex" || finding.detail === "claude" ? AGENT_NAMES[finding.detail] : (finding.detail ?? "");
  const value = finding.value ?? 0;
  const values = {
    path: finding.path ?? "",
    detail,
    value: SIZE_FINDINGS.has(finding.id) ? formatBytes(value, language) : value,
  };
  if (!known) return { key: "find.unknown", values: { ...values, id: finding.id }, tone: "info" };
  return { key: known.key, values, tone: known.tone };
}

/** Findings with the most serious first, keeping the backend's order otherwise. */
export function sortFindings<T extends { tone: Tone }>(items: T[]): T[] {
  return items
    .map((item, index) => ({ item, index }))
    .sort((a, b) => TONE_ORDER[a.item.tone] - TONE_ORDER[b.item.tone] || a.index - b.index)
    .map(({ item }) => item);
}

/** One step of "Organize" as a sentence. */
export function actionView(action: OrganizeAction): Message {
  switch (action.kind) {
    case "create":
      return { key: "org.actCreate", values: { path: action.path } };
    case "create_from":
      return { key: "org.actCreateFrom", values: { path: action.path, from: action.from } };
    case "rewrite":
      return {
        key: action.reason === "claude_imports_agents" ? "org.actRewriteClaude" : "org.actRewriteAgents",
        values: { path: action.path },
      };
    case "move":
      return { key: "org.actMove", values: { path: action.path } };
    case "create_folder":
      return { key: "org.actFolder", values: { path: action.path } };
    case "skill":
      return {
        key: action.from ? "org.actSkillFrom" : "org.actSkill",
        values: { name: action.name, from: action.from ?? "", agents: action.agents.map((a) => AGENT_NAMES[a]).join(" + ") },
      };
  }
}

const BLOCKERS: Record<string, MessageKey> = {
  "organize.override_file": "org.blockOverride",
  "organize.link": "org.blockLink",
  "organize.not_a_file": "org.blockNotFile",
};

export function blockerKey(code: string): MessageKey {
  return BLOCKERS[code] ?? "org.blockOther";
}

const PROBLEMS: Record<string, MessageKey> = {
  encrypted: "zip.pEncrypted",
  link: "zip.pLink",
  unsupported: "zip.pUnsupported",
  unsafe_path: "zip.pUnsafe",
  duplicate: "zip.pDuplicate",
  too_many: "zip.pTooMany",
  too_large: "zip.pTooLarge",
  folder_name: "zip.pFolderName",
};

export function problemKey(code: string): MessageKey {
  return PROBLEMS[code] ?? "zip.pOther";
}

/** Favourites first, then most recently opened; `query` matches the name or the path. */
export function filterProjects(projects: ListedProject[], query: string): { favorites: ListedProject[]; recents: ListedProject[] } {
  const q = query.trim().toLocaleLowerCase();
  const match = (p: ListedProject) => !q || p.name.toLocaleLowerCase().includes(q) || p.path.toLocaleLowerCase().includes(q);
  const shown = projects.filter(match);
  return {
    favorites: shown.filter((p) => p.favorite),
    recents: shown.filter((p) => !p.favorite).sort((a, b) => b.last_opened - a.last_opened),
  };
}
