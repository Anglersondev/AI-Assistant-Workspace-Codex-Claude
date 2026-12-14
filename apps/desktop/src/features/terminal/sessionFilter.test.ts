import { describe, expect, it } from "vitest";
import { filterSessions, isFiltering, NO_FILTER, projectName } from "./sessionFilter";

const session = (agent: "codex" | "claude", project: string, account: string | null, exitCode: number | null | undefined = undefined) => ({
  request: { agent, project, account },
  exitCode,
});

describe("session filter", () => {
  const all = [
    session("codex", "/p/site", null),
    session("claude", "/p/site", "a1"),
    session("claude", "/p/app", "a2", 0),
    session("codex", "C:\\work\\app", "a1"),
  ];

  it("shows everything until a filter is set", () => {
    expect(isFiltering(NO_FILTER)).toBe(false);
    expect(filterSessions(all, NO_FILTER)).toHaveLength(4);
  });

  it("filters by agent, account, project and running state together", () => {
    expect(filterSessions(all, { ...NO_FILTER, agent: "claude" })).toHaveLength(2);
    expect(filterSessions(all, { ...NO_FILTER, account: "default" })).toEqual([all[0]]);
    expect(filterSessions(all, { ...NO_FILTER, account: "a1" })).toEqual([all[1], all[3]]);
    expect(filterSessions(all, { ...NO_FILTER, project: "/p/site", agent: "claude" })).toEqual([all[1]]);
    expect(filterSessions(all, { ...NO_FILTER, running: true })).toHaveLength(3);
    expect(isFiltering({ ...NO_FILTER, running: true })).toBe(true);
  });

  it("names projects by their last folder on every system", () => {
    expect(projectName("/p/site/")).toBe("site");
    expect(projectName("C:\\work\\app")).toBe("app");
  });
});
