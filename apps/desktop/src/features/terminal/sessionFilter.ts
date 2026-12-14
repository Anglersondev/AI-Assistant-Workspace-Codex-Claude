import type { Agent, LaunchRequest } from "../../lib/ipc";

/**
 * Which sessions the Terminal page shows. Filtering only hides tabs and
 * panes; the sessions keep running. `account` "default" means sessions on
 * the agent's default folders.
 */
export interface SessionFilter {
  agent: "all" | Agent;
  account: string;
  project: string;
  running: boolean;
}

export const NO_FILTER: SessionFilter = { agent: "all", account: "all", project: "all", running: false };

export function isFiltering(filter: SessionFilter): boolean {
  return filter.agent !== "all" || filter.account !== "all" || filter.project !== "all" || filter.running;
}

interface Filterable {
  request: Pick<LaunchRequest, "agent" | "project" | "account">;
  exitCode: number | null | undefined;
}

export function matches(session: Filterable, filter: SessionFilter): boolean {
  const { agent, project, account } = session.request;
  if (filter.agent !== "all" && agent !== filter.agent) return false;
  if (filter.project !== "all" && project !== filter.project) return false;
  if (filter.account !== "all" && (account ?? "default") !== filter.account) return false;
  if (filter.running && session.exitCode !== undefined) return false;
  return true;
}

export function filterSessions<T extends Filterable>(sessions: T[], filter: SessionFilter): T[] {
  return sessions.filter((session) => matches(session, filter));
}

/** Last folder name of a project path, for tabs and menus. */
export function projectName(path: string): string {
  return path.split(/[\\/]/).filter(Boolean).at(-1) ?? path;
}
