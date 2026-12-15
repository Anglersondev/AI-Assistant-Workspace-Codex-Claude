import { GitBranch, GitCommitHorizontal, RefreshCw } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { Panel, SectionTitle } from "../../components/Panel";
import { Badge, Button, CodeBlock, Notice } from "../../components/ui";
import { useI18n, type MessageKey } from "../../i18n";
import { describeError } from "../../lib/errors";
import { relativeTime } from "../../lib/format";
import { gitIpc, type GitBranch as Branch, type GitChange, type GitCommit, type GitDiff, type GitStatus, type ListedProject } from "../../lib/workspaceIpc";

const KIND_TONE = { changed: "neutral", renamed: "accent", conflict: "bad", untracked: "warn" } as const;

/** Status letters as `git status --short` shows them (staged, then unstaged). */
export function changeLabel(change: GitChange): string {
  if (change.kind === "untracked") return "??";
  if (change.kind === "conflict") return "UU";
  return `${change.staged}${change.unstaged}`;
}

/** One word for the change, so a person who does not read git letters still knows what happened. */
export function changeWord(change: GitChange): MessageKey {
  if (change.kind === "untracked") return "git.kind.untracked";
  if (change.kind === "conflict") return "git.kind.conflict";
  const letters = `${change.staged}${change.unstaged}`;
  if (letters.includes("D")) return "git.kind.deleted";
  if (letters.includes("A")) return "git.kind.added";
  if (letters.includes("R")) return "git.kind.renamed";
  if (letters.includes("C")) return "git.kind.copied";
  if (letters.includes("T")) return "git.kind.typeChanged";
  return "git.kind.modified";
}

/**
 * Read-only view of the project's repository. The app never commits,
 * merges or pushes; those stay with the person and the agents.
 */
export function GitTab({ project }: { project: ListedProject }) {
  const { t, language } = useI18n();
  const [status, setStatus] = useState<GitStatus | null | undefined>(undefined);
  const [branches, setBranches] = useState<Branch[]>([]);
  const [commits, setCommits] = useState<GitCommit[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [viewer, setViewer] = useState<{ title: string; diff: GitDiff } | null>(null);

  const load = useCallback(async () => {
    setError(null);
    try {
      const value = await gitIpc.status(project.path);
      setStatus(value);
      if (value) {
        const [b, c] = await Promise.all([gitIpc.branches(project.path), gitIpc.log(project.path, 30)]);
        setBranches(b);
        setCommits(c);
      }
    } catch (reason) {
      setStatus(null);
      setError(describeError(t, reason));
    }
  }, [project.path, t]);
  useEffect(() => {
    void load();
  }, [load]);

  const show = async (title: string, work: () => Promise<GitDiff>) => {
    try {
      setViewer({ title, diff: await work() });
    } catch (reason) {
      setError(describeError(t, reason));
    }
  };

  if (status === undefined) return null;
  if (error && !status) return <Notice tone="bad">{error}</Notice>;
  if (!status) return <Notice tone="info">{t("git.notRepo")}</Notice>;

  return (
    <div className="grid gap-5">
      <Notice tone="info">{t("git.readOnly")}</Notice>
      {error ? <Notice tone="bad">{error}</Notice> : null}
      <Panel className="p-5">
        <SectionTitle
          aside={
            <Button variant="ghost" className="h-7 px-2" onClick={() => void load()}>
              <RefreshCw aria-hidden className="size-3.5" />
              {t("overview.refresh")}
            </Button>
          }
        >
          {t("git.status")}
        </SectionTitle>
        <div className="flex flex-wrap items-center gap-2 text-[12.5px]">
          <GitBranch aria-hidden className="size-3.5 text-ink-faint" />
          <span className="font-mono text-ink">{status.branch ?? t("git.detached")}</span>
          {status.upstream ? <span className="font-mono text-ink-faint">→ {status.upstream}</span> : <Badge>{t("git.noUpstream")}</Badge>}
          {status.ahead ? <Badge tone="accent">{t("git.ahead", { count: status.ahead })}</Badge> : null}
          {status.behind ? <Badge tone="warn">{t("git.behind", { count: status.behind })}</Badge> : null}
          {!status.head ? <Badge tone="warn">{t("git.noCommits")}</Badge> : null}
        </div>
        <div className="mt-4">
          {status.changes.length === 0 ? (
            <p className="text-[12px] text-ink-faint">{t("git.clean")}</p>
          ) : (
            <>
              <h3 className="mb-1.5 text-[11px] font-semibold uppercase tracking-[0.08em] text-ink-faint">{t("git.changes", { count: status.changes.length })}</h3>
              <ul className="max-h-[260px] divide-y divide-line overflow-y-auto rounded-lg border border-line">
                {status.changes.map((change) => (
                  <li key={`${change.path}:${change.staged}${change.unstaged}`} className="flex items-center gap-2 px-3 py-1.5 text-[12px]">
                    <span title={changeLabel(change)} className="min-w-[5.75rem] shrink-0">
                      <Badge tone={KIND_TONE[change.kind]}>{t(changeWord(change))}</Badge>
                    </span>
                    <span className="selectable min-w-0 flex-1 truncate font-mono text-ink" title={change.from ? `${change.from} → ${change.path}` : change.path}>
                      {change.from ? `${change.from} → ` : ""}
                      {change.path}
                    </span>
                    {change.kind !== "untracked" && change.staged !== "." ? (
                      <Button variant="ghost" className="h-6 px-2 text-[11px]" onClick={() => show(`${change.path} (${t("git.staged")})`, () => gitIpc.diff(project.path, change.path, true))}>
                        {t("git.staged")}
                      </Button>
                    ) : null}
                    {change.kind !== "untracked" && change.unstaged !== "." ? (
                      <Button variant="ghost" className="h-6 px-2 text-[11px]" onClick={() => show(change.path, () => gitIpc.diff(project.path, change.path, false))}>
                        {t("git.viewDiff")}
                      </Button>
                    ) : null}
                  </li>
                ))}
              </ul>
              {status.truncated ? <p className="mt-1.5 text-[11.5px] text-ink-faint">{t("git.truncated")}</p> : null}
            </>
          )}
        </div>
      </Panel>

      {viewer ? (
        <Panel className="p-5">
          <SectionTitle
            aside={
              <Button variant="ghost" className="h-7 px-2" onClick={() => setViewer(null)}>
                {t("common.close")}
              </Button>
            }
          >
            <span className="font-mono normal-case tracking-normal text-ink-muted">{viewer.title}</span>
          </SectionTitle>
          <CodeBlock text={viewer.diff.text || t("git.emptyDiff")} diff className="max-h-[480px]" />
          {viewer.diff.truncated ? <p className="mt-1.5 text-[11.5px] text-ink-faint">{t("git.diffTruncated")}</p> : null}
        </Panel>
      ) : null}

      <div className="grid grid-cols-2 gap-5 max-[1000px]:grid-cols-1">
        <Panel className="p-5">
          <SectionTitle>{t("git.branches")}</SectionTitle>
          <ul className="max-h-[300px] divide-y divide-line overflow-y-auto">
            {branches.map((b) => (
              <li key={b.name} className="py-1.5 text-[12px]">
                <div className="flex items-center gap-2">
                  <span className={`truncate font-mono ${b.current ? "font-semibold text-accent" : "text-ink"}`}>{b.name}</span>
                  {b.current ? <Badge tone="accent">{t("git.current")}</Badge> : null}
                  {b.name.startsWith("aiw/") || b.name.startsWith("assistente/") ? <Badge>{t("git.worktreeBranch")}</Badge> : null}
                </div>
                <div className="truncate text-[11.5px] text-ink-faint">
                  {relativeTime(b.date, language)} · {b.subject}
                </div>
              </li>
            ))}
          </ul>
        </Panel>
        <Panel className="p-5">
          <SectionTitle>{t("git.commits")}</SectionTitle>
          {commits.length === 0 ? (
            <p className="text-[12px] text-ink-faint">{t("git.noCommits")}</p>
          ) : (
            <ul className="max-h-[300px] divide-y divide-line overflow-y-auto">
              {commits.map((c) => (
                <li key={c.id}>
                  <button type="button" onClick={() => show(`${c.short} · ${c.subject}`, () => gitIpc.show(project.path, c.id))} className="flex w-full items-start gap-2 py-1.5 text-left text-[12px] hover:bg-canvas">
                    <GitCommitHorizontal aria-hidden className="mt-0.5 size-3.5 shrink-0 text-ink-faint" />
                    <span className="min-w-0 flex-1">
                      <span className="block truncate text-ink">{c.subject}</span>
                      <span className="block truncate text-[11.5px] text-ink-faint">
                        <span className="font-mono">{c.short}</span> · {c.author} · {relativeTime(c.date, language)}
                      </span>
                    </span>
                  </button>
                </li>
              ))}
            </ul>
          )}
        </Panel>
      </div>
    </div>
  );
}
