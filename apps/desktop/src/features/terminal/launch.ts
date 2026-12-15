import { agentIpc, type LaunchRequest } from "../../lib/ipc";
import { startSession, type LiveSession } from "./sessions";
import { loadPrefs } from "./terminalPrefs";

export type LaunchResult = { where: "app"; session: LiveSession } | { where: "external"; app: string };
export type Launch = (request: LaunchRequest) => Promise<LaunchResult>;

/**
 * Opens a session where the person chose on the Terminal page: inside the
 * app, or in the system terminal when one is available.
 */
export async function launchSession(request: LaunchRequest, onSession: (session: LiveSession) => void): Promise<LaunchResult> {
  const prefs = loadPrefs();
  const withAccount: LaunchRequest = request.account === undefined ? { ...request, account: prefs.account } : request;
  if (prefs.openIn === "system") {
    const external = await agentIpc.external().catch(() => null);
    if (external) {
      await agentIpc.openExternal(withAccount, external.has_profiles ? prefs.profile : null);
      return { where: "external", app: external.name };
    }
  }
  const session = await startSession(withAccount);
  onSession(session);
  return { where: "app", session };
}
