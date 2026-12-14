import type { Tone } from "../../components/StatusDot";
import type { MessageKey } from "../../i18n";
import type { TeAgentView, TeMechanisms, TePluginState, TeProfile, TeView } from "../../lib/ipc";

const ERROR_KEYS: Record<string, MessageKey> = {
  "te.no_python": "te.errNoPython",
  "te.no_git": "te.errNoGit",
  "te.not_official": "te.errNotOfficial",
  "te.not_cloned": "te.errNotCloned",
  "te.claude_only": "te.errClaudeOnly",
  "te.no_project": "te.errNoProject",
};

/** The message for a backend error code of this panel, or null to show the detail. */
export function teErrorKey(error: unknown): MessageKey | null {
  if (typeof error !== "object" || !error || !("code" in error)) return null;
  return ERROR_KEYS[String((error as { code: unknown }).code)] ?? null;
}

export function pluginTone(plugin: TePluginState | null): { tone: Tone; label: MessageKey } {
  if (!plugin) return { tone: "idle", label: "te.agentMissing" };
  switch (plugin.state) {
    case "installed":
      return plugin.enabled ? { tone: "ok", label: "te.pluginOn" } : { tone: "warn", label: "te.pluginOff" };
    case "not_installed":
      return { tone: "idle", label: "te.pluginNone" };
    case "unknown":
      return { tone: "warn", label: "te.pluginUnknown" };
  }
}

/** Headline of the whole panel, from what was read. */
export function teHeadline(view: TeView | null, loading: boolean): { tone: Tone; label: MessageKey; values?: Record<string, string> } {
  if (!view) return loading ? { tone: "idle", label: "status.checking" } : { tone: "idle", label: "status.notChecked" };
  if (view.clone.state === "other") return { tone: "bad", label: "te.headOther" };
  const installed = view.agents.filter((a) => a.plugin?.state === "installed").length;
  if (installed > 0) return { tone: "ok", label: "te.headInstalled", values: { count: String(installed), total: String(view.agents.length) } };
  return { tone: "idle", label: "te.headNone" };
}

/** Which buttons an agent row offers. Install and update need the official clone's state. */
export function agentActions(agent: TeAgentView, view: TeView): ("install" | "update" | "uninstall" | "refresh_catalog")[] {
  const plugin = agent.plugin;
  if (!plugin || !agent.version) return [];
  if (view.clone.state === "other") return plugin.state === "installed" ? ["uninstall"] : [];
  if (plugin.state === "not_installed") return ["install"];
  if (plugin.state !== "installed") return [];
  const actions: ("update" | "uninstall" | "refresh_catalog")[] = [];
  if (plugin.from_app_clone && view.clone.state === "official") actions.push("update");
  if (agent.agent === "claude" && view.clone.state === "official") actions.push("refresh_catalog");
  actions.push("uninstall");
  return actions;
}

/** `te doctor`'s word on Claude Code's catalog: true, false, or null when not said. */
export function catalogPresent(doctor: TeView["doctor"]): boolean | null {
  const line = doctor?.find(([name]) => name === "claude");
  return line ? line[1].includes("catalog present") : null;
}

export function sameMechanisms(a: TeMechanisms, b: TeMechanisms): boolean {
  return a.microskills === b.microskills && a.toolprune === b.toolprune && a.loopguard === b.loopguard;
}

export function profileOf(values: TeMechanisms, profiles: TeView["profiles"]): TeProfile | null {
  return profiles.find((p) => sameMechanisms(p.values, values))?.profile ?? null;
}

export function shortCommit(commit: string): string {
  return commit.slice(0, 7);
}
