import { describe, expect, it } from "vitest";
import type { TerminalEvent } from "../../lib/ipc";
import { LiveSession } from "./sessions";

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
});
