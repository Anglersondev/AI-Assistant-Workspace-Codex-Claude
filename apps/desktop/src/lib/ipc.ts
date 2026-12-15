/**
 * Typed calls to the Rust backend. The interface never runs programs or reads
 * files itself; everything goes through these commands.
 */
import { invoke } from "@tauri-apps/api/core";
import { recordError } from "./errorLog";

export type ToolName = "codex" | "claude" | "rtk" | "git" | "python";

export type Probe =
  | { tool: ToolName; path: null; state: "missing"; checked_at: number }
  | { tool: ToolName; path: string; state: "found"; version: string; checked_at: number }
  | { tool: ToolName; path: string; state: "unreadable"; detail: string; checked_at: number };

export interface AppInfo {
  version: string;
  core_version: string;
  os: string;
  arch: string;
  data_dir: string | null;
  /** System language tags from the operating system, most preferred first. */
  locales: string[];
}

export interface CommandError {
  code: string;
  detail: string;
}

/** True inside the desktop app; false in a plain browser or in tests. */
export function insideApp(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export class OutsideAppError extends Error {
  readonly code = "outside_app";
  constructor() {
    super("outside_app");
  }
}

export async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (!insideApp()) throw new OutsideAppError();
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    recordError(command, error);
    throw error;
  }
}

/** The app's own links. The backend holds the addresses; the interface only names one. */
export type AppLink = "website" | "donate" | "app_releases" | "codex_releases" | "claude_changelog" | "codex_install" | "claude_install" | "rtk_install" | "te_install";

export const ipc = {
  appInfo: () => call<AppInfo>("app_info"),
  probeTools: () => call<Probe[]>("probe_tools"),
  openLink: (link: AppLink) => call<void>("open_link", { link }),
};

export type Agent = "codex" | "claude";
export type AuthState = "signed_in" | "signed_out" | "unknown";

export interface AuthStatus {
  state: AuthState;
  method: string | null;
  detail: string;
}

export interface AgentAuth {
  agent: Agent;
  /** null when the CLI is not installed. */
  auth: AuthStatus | null;
}

export interface ModelInfo {
  id: string;
  label: string;
  efforts: string[];
  default_effort: string | null;
}

export type Capabilities =
  | {
      agent: "codex";
      sandbox_modes: string[];
      approval_policies: string[];
      config_override: boolean;
      cd_flag: boolean;
      models: ModelInfo[];
    }
  | { agent: "claude"; permission_modes: string[]; efforts: string[]; model_aliases: string[] };

export interface CapabilityReport {
  capabilities: Capabilities;
  problems: string[];
}

export type SessionStart = "new" | "continue_last" | "history";
export type WorkMode = "work" | "plan";

export interface LaunchRequest {
  agent: Agent;
  project: string;
  start: SessionStart;
  mode: WorkMode;
  model: string | null;
  effort: string | null;
  prompt: string | null;
  /** Saved account to run as; null or absent is the agent's default folder. */
  account?: string | null;
}

export interface LaunchSpec {
  program: string;
  args: string[];
  cwd: string;
  /** Variables added for the session, such as an account's CLAUDE_CONFIG_DIR. */
  env?: [string, string][];
}

export interface SessionInfo {
  id: number;
  program: string;
  args: string[];
  cwd: string;
}

export type ExternalKind = "mac_terminal" | "gnome_terminal" | "konsole" | "xfce" | "xterm" | "windows_console";

/** The system terminal app sessions can open in. */
export interface ExternalTerminal {
  kind: ExternalKind;
  name: string;
  has_profiles: boolean;
}

export type TerminalEvent = { kind: "output"; data: string } | { kind: "exit"; code: number | null };

export const agentIpc = {
  auth: (account: string | null = null) => call<AgentAuth[]>("agents_auth", { account }),
  capabilities: (agent: Agent, account: string | null = null) => call<CapabilityReport>("agent_capabilities", { agent, account }),
  plan: (request: LaunchRequest) => call<LaunchSpec>("plan_session", { request }),
  async start(request: LaunchRequest, cols: number, rows: number, onEvent: (event: TerminalEvent) => void) {
    if (!insideApp()) throw new OutsideAppError();
    const { Channel } = await import("@tauri-apps/api/core");
    const events = new Channel<TerminalEvent>();
    events.onmessage = onEvent;
    return invoke<SessionInfo>("start_session", { request, cols, rows, events });
  },
  external: () => call<ExternalTerminal | null>("external_terminal"),
  openExternal: (request: LaunchRequest, profile: string | null) => call<ExternalKind>("open_in_system_terminal", { request, profile }),
  profiles: () => call<string[]>("terminal_profiles"),
  write: (id: number, data: string) => call<void>("terminal_write", { id, data }),
  resize: (id: number, cols: number, rows: number) => call<void>("terminal_resize", { id, cols, rows }),
  close: (id: number) => call<void>("terminal_close", { id }),
};

export async function pickFolder(): Promise<string | null> {
  if (!insideApp()) throw new OutsideAppError();
  const { open } = await import("@tauri-apps/plugin-dialog");
  const chosen = await open({ directory: true, multiple: false });
  return typeof chosen === "string" ? chosen : null;
}

/** Text of a backend error, for display. */
export function errorDetail(error: unknown): string {
  if (error instanceof OutsideAppError) return "outside_app";
  if (typeof error === "object" && error && "detail" in error) return String((error as CommandError).detail);
  return String(error);
}

export type HookState = "active" | "partial" | "inactive" | "unknown";
export type HookAction = "enable" | "disable";

export interface ShowLine {
  level: "ok" | "warn" | "missing" | "fail";
  text: string;
}

export interface AgentHook {
  agent: Agent;
  state: HookState;
  /** RTK's own `--show` lines, as printed. */
  lines: ShowLine[];
  error: string | null;
}

export interface GainSummary {
  total_commands: number;
  total_input: number;
  total_output: number;
  total_saved: number;
  avg_savings_pct: number;
  total_time_ms: number;
}

export interface Savings {
  summary: GainSummary;
  daily: { date: string; commands: number; saved_tokens: number; savings_pct: number }[];
}

export type Identity = { state: "confirmed" } | { state: "not_rtk"; detail: string };

export interface RtkStatus {
  probe: Probe;
  identity: Identity | null;
  savings: Savings | null;
  hooks: AgentHook[];
}

export interface PlanView {
  id: number;
  agent: Agent;
  action: HookAction;
  command: string[];
  preview: string;
  files: { path: string; existed: boolean; size: number }[];
}

export interface ApplyReport {
  backup_id: string;
  exit_code: number | null;
  output: string;
  after: AgentHook;
  confirmed: boolean;
}

export interface RestoreReport {
  safety_backup: string;
  restored: string[];
  removed: string[];
}

export const rtkIpc = {
  status: (account: string | null = null) => call<RtkStatus>("rtk_status", { account }),
  plan: (agent: Agent, action: HookAction, account: string | null = null) => call<PlanView>("rtk_plan", { agent, action, account }),
  apply: (id: number) => call<ApplyReport>("rtk_apply", { id }),
  cancel: (id: number) => call<void>("rtk_cancel", { id }),
};

export const backupIpc = {
  restore: (id: string) => call<RestoreReport>("backup_restore", { id }),
};

export type Manager = "homebrew" | "winget" | "cargo";
export type SetupAction = "install" | "update" | "uninstall";
export type InstallMethod =
  | { kind: "homebrew"; formula: string }
  | { kind: "winget" }
  | { kind: "cargo" }
  | { kind: "script" }
  | { kind: "other" };

export interface SetupView {
  status: RtkStatus;
  installed: { path: string; method: InstallMethod } | null;
  install: { manager: Manager; command: string }[];
  update: string | null;
  uninstall: string | null;
  script_command: string | null;
  releases_url: string;
}

export interface Version {
  major: number;
  minor: number;
  patch: number;
}

export interface UpdateCheck {
  installed: Version | null;
  latest: Version;
  update_available: boolean;
}

export type SetupOutcome =
  | { kind: "installed"; version: string; path: string }
  | { kind: "not_found_yet" }
  | { kind: "updated"; from: string; to: string }
  | { kind: "unchanged"; version: string }
  | { kind: "removed" }
  | { kind: "still_present"; path: string }
  | { kind: "failed"; code: number | null };

export const rtkSetupIpc = {
  view: () => call<SetupView>("rtk_setup_view"),
  checkUpdate: () => call<UpdateCheck>("rtk_check_update"),
  async start(action: SetupAction, manager: Manager | null, cols: number, rows: number, onEvent: (event: TerminalEvent) => void) {
    if (!insideApp()) throw new OutsideAppError();
    const { Channel } = await import("@tauri-apps/api/core");
    const events = new Channel<TerminalEvent>();
    events.onmessage = onEvent;
    return invoke<SessionInfo>("rtk_setup_start", { action, manager, cols, rows, events });
  },
  finish: (id: number, exit: number | null) => call<SetupOutcome>("rtk_setup_finish", { id, exit }),
};

/** Colours an account can carry (macOS accent colours). */
export type AccountColor = "blue" | "purple" | "pink" | "red" | "orange" | "yellow" | "green" | "graphite";

/** An account: one configuration folder per agent, signed in by the CLI itself. */
export interface Account {
  id: string;
  name: string;
  color: AccountColor;
  claude_dir: string | null;
  codex_dir: string | null;
}

export interface AccountDraft {
  id?: string | null;
  name: string;
  color: AccountColor;
  claude_dir: string | null;
  codex_dir: string | null;
}

export interface AccountsView {
  accounts: Account[];
  colors: AccountColor[];
  default_claude: string | null;
  default_codex: string | null;
  /** Names of variables that make Claude Code use one credential for every account. */
  overriding_env: string[];
}

export type LoginAction = "login" | "logout";

/** Sign-in methods; each is a flag in the CLI's own `--help`. */
export type LoginMethod = "default" | "device_code" | "console" | "sso";

/** The methods each agent offers, the default first. */
export const LOGIN_METHODS: Record<Agent, LoginMethod[]> = {
  claude: ["default", "console", "sso"],
  codex: ["default", "device_code"],
};

const METHOD_FLAG: Record<LoginMethod, string | null> = { default: null, device_code: "--device-auth", console: "--console", sso: "--sso" };

export const accountsIpc = {
  view: () => call<AccountsView>("accounts_view"),
  suggest: (name: string) => call<{ claude_dir: string; codex_dir: string }>("accounts_suggest", { name }),
  save: (draft: AccountDraft) => call<Account>("accounts_save", { draft }),
  remove: (id: string) => call<void>("accounts_remove", { id }),
  async login(account: string | null, agent: Agent, action: LoginAction, method: LoginMethod, cols: number, rows: number, onEvent: (event: TerminalEvent) => void) {
    if (!insideApp()) throw new OutsideAppError();
    const { Channel } = await import("@tauri-apps/api/core");
    const events = new Channel<TerminalEvent>();
    events.onmessage = onEvent;
    return invoke<SessionInfo>("account_login_start", { request: { account, agent, action, method }, cols, rows, events });
  },
};

/** The official sign-in and sign-out commands, as shown before they run. */
export function loginCommand(agent: Agent, action: LoginAction, method: LoginMethod = "default"): string[] {
  const base = agent === "claude" ? ["claude", "auth", action] : ["codex", action];
  const flag = action === "login" && LOGIN_METHODS[agent].includes(method) ? METHOD_FLAG[method] : null;
  return flag ? [...base, flag] : base;
}

/** The account's folder variable for an agent, or null for the default folder. */
export function accountEnv(account: Account | null | undefined, agent: Agent): [string, string] | null {
  const dir = agent === "claude" ? account?.claude_dir : account?.codex_dir;
  if (!dir) return null;
  return [agent === "claude" ? "CLAUDE_CONFIG_DIR" : "CODEX_HOME", dir];
}

// ---------------------------------------------------------------------------
// TokenEconomizer (D-23): the official plugin, managed per agent and account.

export type TeAction = "install" | "update" | "uninstall" | "refresh_catalog" | "restore" | "apply_proposal";
export type TeMechanism = "microskills" | "toolprune" | "loopguard";
export type TeProfile = "economy" | "balanced" | "full";
export const TE_MECHANISMS: TeMechanism[] = ["microskills", "toolprune", "loopguard"];
export const TE_PROFILES: TeProfile[] = ["economy", "balanced", "full"];

export interface TeMechanisms {
  microskills: string;
  toolprune: string;
  loopguard: string;
}

export type TeCloneState = { state: "missing" } | { state: "official"; commit: string } | { state: "other"; detail: string };

export type TePluginState =
  | { state: "not_installed" }
  | { state: "installed"; enabled: boolean; version: string | null; from_app_clone: boolean; source: string | null }
  | { state: "unknown"; detail: string };

export interface TeAgentView {
  agent: Agent;
  /** null when the agent's CLI is not installed. */
  version: string | null;
  plugin: TePluginState | null;
  tested: { low: string; high: string } | null;
  within_tested: boolean | null;
}

export interface TeView {
  python: { path: string; version: string; ok: boolean } | null;
  git: boolean;
  clone_dir: string;
  clone: TeCloneState;
  agents: TeAgentView[];
  /** `te doctor`, line by line: [name, text]. */
  doctor: [string, string][] | null;
  profiles: { profile: TeProfile; values: TeMechanisms; calls_model: TeMechanism[] }[];
  /** Every accepted value of each mechanism, and whether it calls a model. */
  values: [TeMechanism, [string, boolean][]][];
}

/** `te status` ledger: what sessions cost and what the plugin spent, in tokens. Not savings. */
export interface TeLedger {
  sessions: number;
  imported_sessions: number;
  priced_sessions: number;
  fallback_sessions: number;
  effective_tokens: number;
  overhead_tokens: number;
  overhead_frac: number;
  requests: number;
  nudges: number;
  aborts: number;
  turns: number;
}

export interface TeRepoStatus {
  repo: string;
  repo_root: string;
  microskills: string;
  facts_injected: number;
  sessions_folded: number;
  toolprune: string;
  proposal: string[];
  applied: string[];
  loopguard: string;
  ledger: TeLedger;
  warnings: string[];
}

export interface TeProjectView {
  status: TeRepoStatus | null;
  status_error: string | null;
  mechanisms: TeMechanisms | null;
  profile: TeProfile | null;
  microskills: string | null;
}

export interface TePlanRequest {
  action: TeAction;
  agent: Agent;
  account: string | null;
  project: string | null;
}

export type TeOutcome =
  | { kind: "installed"; version: string | null; enabled: boolean }
  | { kind: "not_installed_yet" }
  | { kind: "updated"; from: string; to: string }
  | { kind: "unchanged"; commit: string }
  | { kind: "removed" }
  | { kind: "still_installed" }
  | { kind: "catalog_recorded" }
  | { kind: "restored" }
  | { kind: "proposal_applied"; applied: number }
  | { kind: "failed"; step: number; code: number | null }
  | { kind: "not_confirmed" };

export const teIpc = {
  view: (account: string | null) => call<TeView>("te_view", { account }),
  project: (project: string, agent: Agent, account: string | null) => call<TeProjectView>("te_project", { project, agent, account }),
  setConfig: (project: string, values: [TeMechanism, string][], global: boolean) => call<TeMechanisms>("te_set_config", { project, values, global }),
  checkUpdate: () => call<{ current: string; latest: string }>("te_check_update"),
  plan: (request: TePlanRequest) => call<{ id: number; steps: string[] }>("te_plan", { request }),
  async stepStart(id: number, index: number, cols: number, rows: number, onEvent: (event: TerminalEvent) => void) {
    if (!insideApp()) throw new OutsideAppError();
    const { Channel } = await import("@tauri-apps/api/core");
    const events = new Channel<TerminalEvent>();
    events.onmessage = onEvent;
    return invoke<SessionInfo>("te_step_start", { id, index, cols, rows, events });
  },
  finish: (id: number, failed: { step: number; code: number | null } | null) => call<TeOutcome>("te_finish", { id, failed }),
  discard: (id: number) => call<void>("te_discard", { id }),
};
