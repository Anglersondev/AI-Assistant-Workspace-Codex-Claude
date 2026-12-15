import { describe, expect, it } from "vitest";
import type { GitChange } from "../../lib/workspaceIpc";
import { changeLabel, changeWord } from "./GitTab";

const change = (partial: Partial<GitChange>): GitChange => ({ path: "a.txt", staged: ".", unstaged: ".", kind: "changed", ...partial });

describe("git change words", () => {
  it("names the change in words and keeps the git letters for the tooltip", () => {
    expect(changeWord(change({ unstaged: "M" }))).toBe("git.kind.modified");
    expect(changeLabel(change({ unstaged: "M" }))).toBe(".M");
    expect(changeWord(change({ staged: "A", unstaged: "M" }))).toBe("git.kind.added");
    expect(changeWord(change({ staged: "M", unstaged: "D" }))).toBe("git.kind.deleted");
    expect(changeWord(change({ staged: "R", kind: "renamed", from: "b.txt" }))).toBe("git.kind.renamed");
    expect(changeWord(change({ kind: "untracked" }))).toBe("git.kind.untracked");
    expect(changeLabel(change({ kind: "untracked" }))).toBe("??");
    expect(changeWord(change({ kind: "conflict" }))).toBe("git.kind.conflict");
  });
});
