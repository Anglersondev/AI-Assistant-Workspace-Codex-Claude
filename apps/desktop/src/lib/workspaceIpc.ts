/**
 * Typed calls for projects, Git, worktrees, backups and the prompt library.
 * The shapes mirror the Rust types in `aiw_core`; the backend does every
 * file and Git operation.
 */
import { call, insideApp, OutsideAppError, type Agent, type WorkMode } from "./ipc";

export type ProjectLanguage = "en" | "pt-BR" | "es" | "fr" | "de" | "it" | "zh-CN" | "ja" | "ko" | "ru";
export const PROJECT_LANGUAGES: readonly ProjectLanguage[] = ["en", "pt-BR", "es", "fr", "de", "it", "zh-CN", "ja", "ko", "ru"];

export interface Profile {
  agent?: Agent | null;
  model?: string | null;
  effort?: string | null;
  mode?: WorkMode | null;
  account?: string | null;
  language?: ProjectLanguage | null;
}

export interface ProjectEntry {
  path: string;
  name: string;
  favorite: boolean;
  /** Seconds since 1970. */
  last_opened: number;
  profile: Profile;
}

export interface ListedProject extends ProjectEntry {
  exists: boolean;
}

export interface SkillInfo {
  name: string;
  description: string | null;
  codex: boolean;
  claude: boolean;
}

export interface Detected {
  folder: string;
  technologies: string[];
  commands: Record<string, string>;
}

export interface ProjectOverview {
  path: string;
  language: ProjectLanguage;
  layout: { progress: string; docs: string; attachments: string; code: string; legacy: string };
  agents_md: boolean;
  claude_md: boolean;
  progress: boolean;
  v1: boolean;
  skills: SkillInfo[];
  detected: Detected;
  git_root: string | null;
}

export type Structure = "essential" | "organized";

export interface CreateRequest {
  parent: string;
  name: string;
  language: ProjectLanguage;
  structure: Structure;
  group: Agent | null;
  git_init: boolean;
}

export interface CreatePlan {
  target: string;
  folders: string[];
  files: string[];
}

export interface Created extends CreatePlan {
  git_initialized: boolean | null;
}

export type OrganizeAction =
  | { kind: "create"; path: string }
  | { kind: "create_from"; path: string; from: string }
  | { kind: "rewrite"; path: string; reason: "agents_from_v1" | "claude_imports_agents" | string }
  | { kind: "move"; path: string }
  | { kind: "create_folder"; path: string }
  | { kind: "skill"; name: string; from: string | null; agents: Agent[] };

export interface OrganizePreview {
  language: ProjectLanguage;
  v1: boolean;
  blockers: { code: string; path: string }[];
  actions: OrganizeAction[];
  legacy: string;
  token: string;
}

export interface OrganizeApplied {
  legacy_folder: string | null;
  actions: number;
}

export interface ContextFile {
  path: string;
  bytes: number;
  lines: number;
  loaded_by: Agent[];
}

export interface Finding {
  id: string;
  path?: string;
  detail?: string;
  value?: number;
}

export interface Audit {
  language: ProjectLanguage;
  files: ContextFile[];
  codex_bytes: number;
  claude_bytes: number;
  findings: Finding[];
  skills: SkillInfo[];
  progress_file: string;
  checkpoints: number;
}

export interface CheckpointSummary {
  date: string;
  from: string;
  to: string;
  next: string | null;
}

export interface ProgressView {
  language: ProjectLanguage;
  path: string;
  exists: boolean;
  text: string;
  bytes: number;
  checkpoints: CheckpointSummary[];
}

export interface Checkpoint {
  from: Agent;
  to: Agent;
  date: string;
  files: string;
  tests: string;
  decisions: string;
  issues: string;
  next: string;
}

export interface Attached {
  source: string;
  path: string;
  bytes: number;
}

export interface SkillDraft {
  name: string;
  description: string;
  body: string;
}

export interface ProjectPrompts {
  language: ProjectLanguage;
  continue_prompt: string;
  review_prompt: string;
}

export interface BackupPreview {
  project: string;
  files: number;
  folders: number;
  bytes: number;
  excluded: string[];
  excluded_count: number;
  links: string[];
  suggested_name: string;
  token: string;
  /** Files that would be archived and look like they hold a credential. */
  secrets: { path: string; line: number }[];
  /** Some files were not scanned (too large, unreadable or past the budget). */
  secrets_partial: boolean;
}

export interface BackupDone {
  path: string;
  files: number;
  bytes: number;
}

export interface RestorePreview {
  zip: string;
  folder_name: string;
  files: number;
  folders: number;
  bytes: number;
  top_level: string[];
  inner_folder: string | null;
  problems: { code: string; entry: string }[];
}

export const projectsIpc = {
  list: () => call<ListedProject[]>("projects_list"),
  open: (path: string) => call<ProjectEntry>("project_open", { path }),
  favorite: (path: string, favorite: boolean) => call<ProjectEntry>("project_favorite", { path, favorite }),
  rename: (path: string, name: string) => call<ProjectEntry>("project_rename", { path, name }),
  profile: (path: string, profile: Profile) => call<ProjectEntry>("project_profile", { path, profile }),
  forget: (path: string) => call<void>("project_forget", { path }),
  reveal: (path: string) => call<void>("project_reveal", { path }),
  overview: (path: string, language: ProjectLanguage) => call<ProjectOverview>("project_overview", { path, language }),
  createPlan: (request: CreateRequest) => call<CreatePlan>("project_create_plan", { request }),
  create: (request: CreateRequest) => call<Created>("project_create", { request }),
  organizePreview: (path: string, language: ProjectLanguage, structure: Structure) =>
    call<OrganizePreview>("project_organize_preview", { path, language, structure }),
  organizeApply: (path: string, language: ProjectLanguage, structure: Structure, token: string) =>
    call<OrganizeApplied>("project_organize_apply", { path, language, structure, token }),
  audit: (path: string, language: ProjectLanguage) => call<Audit>("project_audit", { path, language }),
  progress: (path: string, language: ProjectLanguage) => call<ProgressView>("project_progress", { path, language }),
  checkpoint: (path: string, language: ProjectLanguage, checkpoint: Checkpoint) => call<string>("project_checkpoint", { path, language, checkpoint }),
  compact: (path: string, language: ProjectLanguage) => call<string | null>("project_compact", { path, language }),
  attach: (path: string, language: ProjectLanguage, files: string[]) => call<Attached[]>("project_attach", { path, language, files }),
  addSkill: (path: string, draft: SkillDraft) => call<string[]>("project_add_skill", { path, draft }),
  prompts: (path: string, language: ProjectLanguage) => call<ProjectPrompts>("project_prompts", { path, language }),
  backupPreview: (path: string) => call<BackupPreview>("backup_zip_preview", { path }),
  backupCreate: (path: string, destination: string, token: string, leaveOut: string[] = []) =>
    call<BackupDone>("backup_zip_create", { path, destination, token, leaveOut }),
  restorePreview: (zip: string) => call<RestorePreview>("restore_zip_preview", { zip }),
  restore: (zip: string, destination: string) => call<string>("restore_zip", { zip, destination }),
};

export type ChangeKind = "changed" | "renamed" | "conflict" | "untracked";

export interface GitChange {
  path: string;
  from?: string;
  staged: string;
  unstaged: string;
  kind: ChangeKind;
}

export interface GitStatus {
  root: string;
  branch: string | null;
  head: string | null;
  upstream: string | null;
  ahead: number;
  behind: number;
  changes: GitChange[];
  truncated: boolean;
}

export interface GitCommit {
  id: string;
  short: string;
  author: string;
  date: number;
  subject: string;
}

export interface GitBranch {
  name: string;
  current: boolean;
  upstream: string | null;
  date: number;
  subject: string;
}

export interface GitDiff {
  text: string;
  truncated: boolean;
}

export type WorktreeState = "clean" | "dirty" | "missing" | "unknown";

export interface Worktree {
  path: string;
  branch: string | null;
  head: string | null;
  main: boolean;
  managed: boolean;
  agent: Agent | null;
  task: string | null;
  state: WorktreeState;
  changes: number;
  ignored: number;
  ignored_names: string[];
  locked: boolean;
  prunable: boolean;
}

export interface Comparison {
  base: string;
  other: string;
  files: { path: string; added: number | null; removed: number | null }[];
  patch: string;
  truncated: boolean;
}

export const gitIpc = {
  status: (path: string) => call<GitStatus | null>("git_status", { path }),
  log: (path: string, limit: number) => call<GitCommit[]>("git_log", { path, limit }),
  branches: (path: string) => call<GitBranch[]>("git_branches", { path }),
  diff: (path: string, file: string, staged: boolean) => call<GitDiff>("git_diff", { path, file, staged }),
  show: (path: string, id: string) => call<GitDiff>("git_show", { path, id }),
  worktrees: (repo: string) => call<Worktree[]>("worktrees_list", { repo }),
  worktreeNames: (repo: string, agent: Agent, task: string) => call<{ path: string; branch: string }>("worktree_names", { repo, agent, task }),
  worktreeCreate: (repo: string, agent: Agent, task: string) => call<Worktree>("worktree_create", { repo, agent, task }),
  /** `confirmedIgnored`: the ignored entries the confirmation showed; the backend refuses if they changed. */
  worktreeRemove: (repo: string, path: string, confirmedIgnored: string[]) => call<void>("worktree_remove", { repo, path, confirmedIgnored }),
  prunePreview: (repo: string) => call<string>("worktrees_prune_preview", { repo }),
  prune: (repo: string) => call<string>("worktrees_prune", { repo }),
  compare: (repo: string, base: string, other: string) => call<Comparison>("worktrees_compare", { repo, base, other }),
};

export interface UserPrompt {
  id: string;
  title: string;
  category: string;
  text: string;
  updated: number;
}

export interface LibraryState {
  favorites: string[];
  prompts: UserPrompt[];
}

export interface PromptDraft {
  id: string | null;
  title: string;
  category: string;
  text: string;
}

export const libraryIpc = {
  state: () => call<LibraryState>("library_state"),
  favorite: (id: string, favorite: boolean) => call<LibraryState>("library_favorite", { id, favorite }),
  save: (draft: PromptDraft) => call<UserPrompt>("library_save", { draft }),
  remove: (id: string) => call<LibraryState>("library_remove", { id }),
};

/** Files to attach; folders cannot be chosen here. */
export async function pickFiles(): Promise<string[]> {
  if (!insideApp()) throw new OutsideAppError();
  const { open } = await import("@tauri-apps/plugin-dialog");
  const chosen = await open({ directory: false, multiple: true });
  if (Array.isArray(chosen)) return chosen.filter((item): item is string => typeof item === "string");
  return typeof chosen === "string" ? [chosen] : [];
}

export async function pickZip(): Promise<string | null> {
  if (!insideApp()) throw new OutsideAppError();
  const { open } = await import("@tauri-apps/plugin-dialog");
  const chosen = await open({ directory: false, multiple: false, filters: [{ name: "ZIP", extensions: ["zip"] }] });
  return typeof chosen === "string" ? chosen : null;
}

/** Where to write a backup. The name is a suggestion the person can change. */
export async function pickSaveZip(suggested: string): Promise<string | null> {
  if (!insideApp()) throw new OutsideAppError();
  const { save } = await import("@tauri-apps/plugin-dialog");
  const chosen = await save({ defaultPath: suggested, filters: [{ name: "ZIP", extensions: ["zip"] }] });
  return typeof chosen === "string" ? chosen : null;
}
