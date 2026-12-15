/**
 * Typed calls for the Diagnostics page and update checks. Shapes mirror
 * `aiw_core::diagnostics` and `aiw_core::releases`.
 */
import { invoke } from "@tauri-apps/api/core";
import { call, insideApp, OutsideAppError, type Agent, type SessionInfo, type SetupOutcome, type TerminalEvent, type Version } from "./ipc";
import type { LoggedError } from "./errorLog";

export interface SystemView {
  os: string;
  arch: string;
  os_version: string | null;
  data_dir: string | null;
}

export interface DoctorDetail {
  name: string;
  value: string;
}

export interface DoctorCheck {
  id: string;
  category: string;
  /** As Codex writes it: ok, warning, fail; others are shown as they come. */
  status: string;
  summary: string;
  remediation: string | null;
  details: DoctorDetail[];
}

export interface CodexDoctor {
  overall: string;
  version: string | null;
  checks: DoctorCheck[];
}

export interface ClaudeDoctor {
  text: string;
  warnings: number | null;
}

export interface ReportInput {
  app_version: string;
  language: string;
  codex: CodexDoctor | null;
  claude: ClaudeDoctor | null;
  errors: LoggedError[];
}

export type UpdateTarget = "codex" | "claude" | "app";

export interface UpdateView {
  installed: Version | null;
  latest: Version | null;
  update_available: boolean;
  no_release: boolean;
}

export const diagnosticsIpc = {
  system: () => call<SystemView>("diagnostics_system"),
  codexDoctor: (account: string | null) => call<CodexDoctor>("codex_doctor", { account }),
  claudeDoctor: (account: string | null) => call<ClaudeDoctor>("claude_doctor", { account }),
  report: (input: ReportInput, generatedAt: string) => call<string>("diagnostics_report", { input, generatedAt }),
  save: (path: string, input: ReportInput, generatedAt: string) => call<void>("diagnostics_save", { path, input, generatedAt }),
  revealData: () => call<void>("data_reveal"),
  checkUpdate: (target: UpdateTarget) => call<UpdateView>("updates_check", { target }),
  async updateStart(agent: Agent, cols: number, rows: number, onEvent: (event: TerminalEvent) => void) {
    if (!insideApp()) throw new OutsideAppError();
    const { Channel } = await import("@tauri-apps/api/core");
    const events = new Channel<TerminalEvent>();
    events.onmessage = onEvent;
    return invoke<SessionInfo>("agent_update_start", { agent, cols, rows, events });
  },
  updateFinish: (id: number, exit: number | null) => call<SetupOutcome>("agent_update_finish", { id, exit }),
};

/** Asks where to save the report; `null` when the person cancels. */
export async function pickReportPath(defaultName: string): Promise<string | null> {
  if (!insideApp()) throw new OutsideAppError();
  const { save } = await import("@tauri-apps/plugin-dialog");
  const chosen = await save({ defaultPath: defaultName, filters: [{ name: "Markdown", extensions: ["md"] }, { name: "Text", extensions: ["txt"] }] });
  return typeof chosen === "string" ? chosen : null;
}

export function versionText(version: Version | null): string {
  return version ? `${version.major}.${version.minor}.${version.patch}` : "—";
}
