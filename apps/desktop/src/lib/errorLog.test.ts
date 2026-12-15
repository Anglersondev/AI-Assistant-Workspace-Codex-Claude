import { afterEach, describe, expect, it } from "vitest";
import { clearErrors, ERROR_LOG_LIMIT, localIso, recentErrors, recordError, subscribeErrors } from "./errorLog";

afterEach(() => clearErrors());

describe("error log", () => {
  it("keeps backend errors with the command, newest last", () => {
    let calls = 0;
    const stop = subscribeErrors(() => calls++);
    recordError("project_open", { code: "project.missing", detail: "/a" }, new Date(2026, 11, 14, 20, 5, 9));
    recordError("git_status", { code: "git.missing", detail: "git" });
    stop();
    recordError("x", { code: "y", detail: "z" });
    expect(recentErrors().map((e) => e.code)).toEqual(["project.missing", "git.missing", "y"]);
    expect(recentErrors()[0]?.detail).toBe("project_open: /a");
    expect(recentErrors()[0]?.at.startsWith("2026-12-14T20:05:09")).toBe(true);
    expect(calls).toBe(2);
  });

  it("ignores things that are not backend errors", () => {
    recordError("a", new Error("boom"));
    recordError("a", "text");
    recordError("a", null);
    expect(recentErrors()).toEqual([]);
  });

  it("keeps only the last ones", () => {
    for (let n = 0; n < ERROR_LOG_LIMIT + 5; n++) recordError("c", { code: `e${n}`, detail: "" });
    expect(recentErrors()).toHaveLength(ERROR_LOG_LIMIT);
    expect(recentErrors()[0]?.code).toBe("e5");
  });

  it("writes local time with its offset", () => {
    const text = localIso(new Date(2026, 0, 2, 3, 4, 5));
    expect(text).toMatch(/^2026-01-02T03:04:05[+-]\d\d:\d\d$/);
  });
});
