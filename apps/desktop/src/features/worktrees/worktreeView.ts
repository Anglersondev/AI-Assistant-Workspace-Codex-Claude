import type { Worktree } from "../../lib/workspaceIpc";

/**
 * A task name as it is typed, turned into what Git and the folder accept:
 * lower-case letters, digits and dashes, starting with a letter or digit,
 * at most 40 characters (the backend checks the same rule).
 */
export function taskSlug(text: string): string {
  return text
    .normalize("NFKD")
    .replace(/[̀-ͯ]/g, "")
    .toLowerCase()
    .replace(/[^a-z0-9-]+/g, "-")
    .replace(/-{2,}/g, "-")
    .replace(/^-+/, "")
    .slice(0, 40);
}

export function worktreeTone(worktree: Pick<Worktree, "state">): "ok" | "warn" | "bad" | "neutral" {
  switch (worktree.state) {
    case "clean":
      return "ok";
    case "dirty":
      return "warn";
    case "missing":
      return "bad";
    default:
      return "neutral";
  }
}
