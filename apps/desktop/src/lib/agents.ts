import type { Agent } from "./ipc";

export const AGENT_NAMES: Record<Agent, string> = { codex: "Codex CLI", claude: "Claude Code" };

export function otherAgent(agent: Agent): Agent {
  return agent === "codex" ? "claude" : "codex";
}

/** Display name for an agent id read from a file; unknown ids are shown as written. */
export function agentLabel(id: string): string {
  return id === "codex" || id === "claude" ? AGENT_NAMES[id] : id;
}
