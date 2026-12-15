import { describe, expect, it } from "vitest";
import { taskSlug, worktreeTone } from "./worktreeView";

/** The backend's rule (`worktrees::valid_task`). */
const valid = (task: string) => task.length > 0 && task.length <= 40 && /^[a-z0-9][a-z0-9-]*$/.test(task);

describe("taskSlug", () => {
  it("turns typed text into a name Git and the backend accept", () => {
    expect(taskSlug("Corrigir Login Rápido")).toBe("corrigir-login-rapido");
    expect(taskSlug("  --fix__bug!!")).toBe("fix-bug-");
    expect(taskSlug("x".repeat(60))).toHaveLength(40);
    for (const sample of ["Ação", "日本語 test", "a/b\\c", "-start", "UPPER case"]) {
      const slug = taskSlug(sample);
      if (slug) expect(valid(slug), sample).toBe(true);
    }
  });
});

describe("worktreeTone", () => {
  it("colours by state", () => {
    expect(worktreeTone({ state: "clean" })).toBe("ok");
    expect(worktreeTone({ state: "dirty" })).toBe("warn");
    expect(worktreeTone({ state: "missing" })).toBe("bad");
    expect(worktreeTone({ state: "unknown" })).toBe("neutral");
  });
});
