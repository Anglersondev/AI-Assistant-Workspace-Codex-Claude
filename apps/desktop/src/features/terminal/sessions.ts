import { agentIpc, type LaunchRequest, type SessionInfo, type TerminalEvent } from "../../lib/ipc";

/** Output kept per session so a view can be rebuilt after switching pages. */
export const HISTORY_LIMIT = 2_000_000;
/**
 * The history is cut back to the limit only after it grows this much past
 * it. Cutting on every piece of output would copy the whole history each
 * time a busy program prints a line.
 */
export const HISTORY_SLACK = 500_000;

/**
 * One running agent session. Output is kept (up to a limit) and replayed to
 * each new view, so nothing is lost while the Terminal page is hidden.
 */
export class LiveSession<Request = LaunchRequest> {
  readonly listeners = new Set<(event: TerminalEvent) => void>();
  private readonly exitListeners = new Set<() => void>();
  private history = "";
  exitCode: number | null | undefined = undefined;
  constructor(
    readonly info: SessionInfo,
    readonly request: Request,
  ) {}

  dispatch(event: TerminalEvent) {
    if (event.kind === "exit") this.exitCode = event.code;
    else {
      this.history += event.data;
      if (this.history.length > HISTORY_LIMIT + HISTORY_SLACK) this.history = this.history.slice(-HISTORY_LIMIT);
    }
    for (const listener of this.listeners) listener(event);
    if (event.kind === "exit") for (const listener of [...this.exitListeners]) listener();
  }

  /**
   * Tells when the program ends, without replaying the output. For lists
   * that only show whether a session is still running.
   */
  onExit(listener: () => void) {
    this.exitListeners.add(listener);
    return () => {
      this.exitListeners.delete(listener);
    };
  }

  subscribe(listener: (event: TerminalEvent) => void) {
    if (this.history) listener({ kind: "output", data: this.history });
    if (this.exitCode !== undefined) listener({ kind: "exit", code: this.exitCode });
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  }
}

/**
 * Starts a program in the backend's pseudo-terminal. Output that arrives
 * before the session object exists is kept and replayed.
 */
export async function openSession<Request>(
  request: Request,
  start: (onEvent: (event: TerminalEvent) => void) => Promise<SessionInfo>,
): Promise<LiveSession<Request>> {
  let session: LiveSession<Request> | null = null;
  const early: TerminalEvent[] = [];
  const info = await start((event) => {
    if (session) session.dispatch(event);
    else early.push(event);
  });
  session = new LiveSession(info, request);
  for (const event of early) session.dispatch(event);
  return session;
}

export function startSession(request: LaunchRequest): Promise<LiveSession> {
  return openSession(request, (onEvent) => agentIpc.start(request, 120, 32, onEvent));
}
