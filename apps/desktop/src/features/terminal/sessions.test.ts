import { describe, expect, it } from "vitest";
import type { TerminalEvent } from "../../lib/ipc";
import { HISTORY_LIMIT, HISTORY_SLACK, LiveSession } from "./sessions";

const session = () =>
  new LiveSession({ id: 1, program: "codex", args: [], cwd: "/p" }, { agent: "codex", project: "/p", start: "new", mode: "work", model: null, effort: null, prompt: null });

describe("LiveSession", () => {
  it("replays everything printed before a view subscribed, then streams", () => {
    const s = session();
    s.dispatch({ kind: "output", data: "hello " });
    const seen: TerminalEvent[] = [];
    s.subscribe((e) => seen.push(e));
    s.dispatch({ kind: "output", data: "world" });
    expect(seen).toEqual([{ kind: "output", data: "hello " }, { kind: "output", data: "world" }]);
  });

  it("a second view after leaving the page sees the whole output and the exit", () => {
    const s = session();
    const stop = s.subscribe(() => {});
    s.dispatch({ kind: "output", data: "a" });
    stop();
    s.dispatch({ kind: "output", data: "b" });
    s.dispatch({ kind: "exit", code: 0 });
    const seen: TerminalEvent[] = [];
    s.subscribe((e) => seen.push(e));
    expect(seen).toEqual([{ kind: "output", data: "ab" }, { kind: "exit", code: 0 }]);
    expect(s.exitCode).toBe(0);
  });

  it("keeps the newest output once the history passes its limit", () => {
    const s = session();
    const piece = "x".repeat(250_000);
    for (let sent = 0; sent <= HISTORY_LIMIT + HISTORY_SLACK; sent += piece.length) s.dispatch({ kind: "output", data: piece });
    s.dispatch({ kind: "output", data: "END" });
    let replayed = "";
    s.subscribe((e) => {
      if (e.kind === "output") replayed += e.data;
    });
    expect(replayed.length).toBeLessThanOrEqual(HISTORY_LIMIT + HISTORY_SLACK);
    expect(replayed.length).toBeGreaterThanOrEqual(HISTORY_LIMIT);
    expect(replayed.endsWith("END")).toBe(true);
  });

  it("tells exit listeners once, without replaying the output", () => {
    const s = session();
    s.dispatch({ kind: "output", data: "a lot of text" });
    let ended = 0;
    const stop = s.onExit(() => ended++);
    expect(ended).toBe(0);
    s.dispatch({ kind: "exit", code: 1 });
    expect(ended).toBe(1);
    stop();
    s.dispatch({ kind: "exit", code: 1 });
    expect(ended).toBe(1);
  });
});
