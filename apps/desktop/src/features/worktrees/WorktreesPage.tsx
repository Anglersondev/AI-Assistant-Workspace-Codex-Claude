import { Eraser, FolderOpen, GitBranchPlus, GitCompare, Play, RefreshCw, Trash2 } from "lucide-react";
import { useCallback, useEffect, useMemo, useState } from "react";
import { Panel, SectionTitle } from "../../components/Panel";
import { Badge, Button, CodeBlock, Empty, inputClass, LabeledField, Notice, Tabs } from "../../components/ui";
import { useI18n } from "../../i18n";
import { AGENT_NAMES } from "../../lib/agents";
import { describeError } from "../../lib/errors";
import { baseName } from "../../lib/format";
import { pickFolder, type Agent } from "../../lib/ipc";
import { gitIpc, projectsIpc, type Comparison, type ListedProject, type Worktree } from "../../lib/workspaceIpc";
import type { Launch } from "../terminal/launch";
import { taskSlug, worktreeTone } from "./worktreeView";

const selectClass = "h-8 w-full rounded-md border border-line bg-canvas px-2 text-[12px] text-ink";

/**
 * Worktrees give each agent its own folder and branch of the same
 * repository, so Codex and Claude Code can work at the same time without
 * touching each other's files. Removal is only offered for clean worktrees
 * the app created, and the branch is always kept.
 */
export function WorktreesPage({ launch }: { launch: Launch }) {
  const { t } = useI18n();
  const [projects, setProjects] = useState<ListedProject[]>([]);
  const [repo, setRepo] = useState<string | null>(null);
  const [notRepo, setNotRepo] = useState<string | null>(null);
  const [worktrees, setWorktrees] = useState<Worktree[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [agent, setAgent] = useState<Agent>("codex");
  const [task, setTask] = useState("");
  const [names, setNames] = useState<{ path: string; branch: string } | null>(null);
  const [busy, setBusy] = useState(false);
  const [confirm, setConfirm] = useState<string | null>(null);
  const [prune, setPrune] = useState<string | null>(null);
  const [comparison, setComparison] = useState<Comparison | null>(null);

  useEffect(() => {
    projectsIpc.list().then(
      (list) => setProjects(list.filter((p) => p.exists)),
      () => setProjects([]),
    );
  }, []);

  const choose = useCallback(
    async (path: string) => {
      setError(null);
      setMessage(null);
      setComparison(null);
      setPrune(null);
      setWorktrees(null);
      try {
        const status = await gitIpc.status(path);
        if (!status) {
          setRepo(null);
          setNotRepo(path);
          return;
        }
        setNotRepo(null);
        setRepo(status.root);
      } catch (reason) {
        setRepo(null);
        setError(describeError(t, reason));
      }
    },
    [t],
  );

  const load = useCallback(async () => {
    if (!repo) return;
    try {
      setWorktrees(await gitIpc.worktrees(repo));
    } catch (reason) {
      setError(describeError(t, reason));
    }
  }, [repo, t]);
  useEffect(() => {
    void load();
  }, [load]);

  useEffect(() => {
    if (!repo || !task) {
      setNames(null);
      return;
    }
    let current = true;
    gitIpc.worktreeNames(repo, agent, task).then(
      (value) => current && setNames(value),
      () => current && setNames(null),
    );
    return () => {
      current = false;
    };
  }, [repo, agent, task]);

  const guard = async (work: () => Promise<void>) => {
    setBusy(true);
    setError(null);
    setMessage(null);
    try {
      await work();
    } catch (reason) {
      setError(describeError(t, reason));
    } finally {
      setBusy(false);
    }
  };

  const open = (path: string, who: Agent) =>
    guard(async () => {
      const result = await launch({ agent: who, project: path, start: "new", mode: "work", model: null, effort: null, prompt: null });
      if (result.where === "external") setMessage(t("term.openedExternal", { app: result.app }));
    });

  const create = () =>
    guard(async () => {
      if (!repo) return;
      const made = await gitIpc.worktreeCreate(repo, agent, task);
      setTask("");
      setMessage(t("wt.created", { path: made.path, branch: made.branch ?? "" }));
      await load();
    });

  const main = useMemo(() => worktrees?.find((w) => w.main) ?? null, [worktrees]);
  // A worktree starts from a commit; a new repository has none yet.
  const needsCommit = main !== null && !main.head;

  return (
    <div className="mx-auto max-w-[1120px]">
      <h1 className="text-[22px] font-semibold tracking-tight text-ink">{t("nav.worktrees")}</h1>
      <p className="mt-1 max-w-[80ch] text-[12.5px] leading-relaxed text-ink-muted">{t("wt.intro")}</p>

      <div className="mt-5 flex items-end gap-2">
        <div className="w-[360px]">
          <LabeledField label={t("wt.repo")}>
            <select value={repo ?? notRepo ?? ""} onChange={(e) => e.target.value && void choose(e.target.value)} className={selectClass}>
              <option value="">{t("wt.chooseRepo")}</option>
              {repo && !projects.some((p) => p.path === repo) ? <option value={repo}>{baseName(repo)}</option> : null}
              {projects.map((p) => (
                <option key={p.path} value={p.path}>
                  {p.name}
                </option>
              ))}
            </select>
          </LabeledField>
        </div>
        <Button
          onClick={() =>
            pickFolder().then(
              (folder) => {
                if (folder) void choose(folder);
              },
              (reason) => setError(describeError(t, reason)),
            )
          }
        >
          <FolderOpen aria-hidden className="size-3.5" />
          {t("term.chooseFolder")}
        </Button>
        {repo ? (
          <Button
            variant="ghost"
            onClick={() => {
              setMessage(null);
              void load();
            }}
          >
            <RefreshCw aria-hidden className="size-3.5" />
            {t("overview.refresh")}
          </Button>
        ) : null}
      </div>
      {repo ? <p className="selectable mt-1.5 font-mono text-[11.5px] text-ink-faint">{repo}</p> : null}

      <div className="mt-4 grid gap-3">
        {notRepo ? <Notice tone="warn">{t("wt.notRepo", { path: notRepo })}</Notice> : null}
        {error ? <Notice tone="bad">{error}</Notice> : null}
        {message ? <Notice tone="ok">{message}</Notice> : null}
      </div>

      {!repo ? (
        notRepo ? null : <Empty icon={<GitBranchPlus className="size-8" strokeWidth={1.5} />} title={t("wt.emptyTitle")} body={t("wt.emptyBody")} />
      ) : (
        <div className="mt-5 grid gap-5">
          <Panel className="p-5">
            <SectionTitle>{t("wt.newTitle")}</SectionTitle>
            {needsCommit ? (
              <div className="mb-3">
                <Notice tone="warn">{t("err.worktree.need_commit")}</Notice>
              </div>
            ) : null}
            <div className="grid grid-cols-[auto_1fr_auto] items-end gap-3">
              <LabeledField label={t("term.agent")}>
                <Tabs label={t("term.agent")} value={agent} onChange={setAgent} options={[["codex", AGENT_NAMES.codex], ["claude", AGENT_NAMES.claude]]} />
              </LabeledField>
              <LabeledField label={t("wt.task")} hint={t("wt.taskHint")}>
                <input value={task} onChange={(e) => setTask(taskSlug(e.target.value))} maxLength={40} placeholder="login-fix" className={`${inputClass} font-mono`} spellCheck={false} />
              </LabeledField>
              <Button variant="primary" onClick={create} disabled={busy || !names || needsCommit}>
                <GitBranchPlus aria-hidden className="size-3.5" />
                {t("wt.create")}
              </Button>
            </div>
            {names ? (
              <p className="selectable mt-2 font-mono text-[11.5px] leading-relaxed text-ink-faint">
                {t("wt.willCreate", { path: names.path, branch: names.branch })}
              </p>
            ) : null}
            {main && main.head && main.changes > 0 ? (
              <p className="mt-2 text-[12px] leading-relaxed text-warn">{t("wt.fromCommit", { branch: main.branch ?? main.head.slice(0, 7), count: main.changes })}</p>
            ) : null}
          </Panel>

          <Panel className="p-5">
            <SectionTitle
              aside={
                <Button
                  variant="ghost"
                  className="h-7 px-2"
                  disabled={busy}
                  onClick={() =>
                    guard(async () => {
                      const text = await gitIpc.prunePreview(repo);
                      setPrune(text.trim() ? text : "");
                    })
                  }
                >
                  <Eraser aria-hidden className="size-3.5" />
                  {t("wt.prune")}
                </Button>
              }
            >
              {t("wt.list")}
            </SectionTitle>
            {prune !== null ? (
              <div className="mb-3">
                {prune === "" ? (
                  <Notice tone="ok">{t("wt.pruneNothing")}</Notice>
                ) : (
                  <Notice
                    tone="warn"
                    action={
                      <div className="flex gap-1.5">
                        <Button
                          variant="danger"
                          className="h-7"
                          onClick={() =>
                            guard(async () => {
                              await gitIpc.prune(repo);
                              setPrune(null);
                              setMessage(t("wt.pruned"));
                              await load();
                            })
                          }
                        >
                          {t("wt.pruneConfirm")}
                        </Button>
                        <Button variant="ghost" className="h-7" onClick={() => setPrune(null)}>
                          {t("common.cancel")}
                        </Button>
                      </div>
                    }
                  >
                    {t("wt.prunePreview")}
                    <pre className="mt-1 whitespace-pre-wrap font-mono text-[11px]">{prune}</pre>
                  </Notice>
                )}
              </div>
            ) : null}
            {worktrees === null ? null : (
              <ul className="divide-y divide-line">
                {worktrees.map((w) => {
                  const tone = worktreeTone(w);
                  const removable = w.managed && !w.main;
                  return (
                    <li key={w.path} className="py-3">
                      <div className="flex items-start gap-3">
                        <div className="min-w-0 flex-1">
                          <div className="flex flex-wrap items-center gap-1.5">
                            <span className="truncate text-[13px] font-medium text-ink">{baseName(w.path)}</span>
                            {w.main ? <Badge>{t("wt.main")}</Badge> : null}
                            {w.agent ? <Badge tone="accent">{w.agent === "codex" ? "Codex" : "Claude"}</Badge> : null}
                            <Badge tone={tone}>
                              {w.state === "dirty" ? t("wt.dirty", { count: w.changes }) : w.state === "clean" ? t("wt.clean") : w.state === "missing" ? t("wt.missing") : t("wt.unknown")}
                            </Badge>
                            {w.state === "clean" && w.ignored > 0 ? <Badge>{t("wt.ignored", { count: w.ignored })}</Badge> : null}
                            {w.locked ? <Badge tone="warn">{t("wt.locked")}</Badge> : null}
                            {w.prunable ? <Badge tone="warn">{t("wt.prunable")}</Badge> : null}
                          </div>
                          <div className="selectable mt-0.5 truncate font-mono text-[11.5px] text-ink-faint" title={w.path}>
                            {w.branch ?? t("git.detached")} · {w.path}
                          </div>
                        </div>
                        <div className="flex shrink-0 flex-wrap items-center justify-end gap-1.5">
                          {w.state !== "missing" ? (
                            <>
                              <Button className="h-7 px-2" disabled={busy} onClick={() => open(w.path, "codex")} title={t("wt.openIn", { agent: AGENT_NAMES.codex })}>
                                <Play aria-hidden className="size-3" />
                                Codex
                              </Button>
                              <Button className="h-7 px-2" disabled={busy} onClick={() => open(w.path, "claude")} title={t("wt.openIn", { agent: AGENT_NAMES.claude })}>
                                <Play aria-hidden className="size-3" />
                                Claude
                              </Button>
                              <Button variant="ghost" className="h-7 px-2" onClick={() => guard(() => projectsIpc.reveal(w.path))} title={t("proj.reveal")}>
                                <FolderOpen aria-hidden className="size-3.5" />
                              </Button>
                            </>
                          ) : null}
                          {!w.main && w.branch && main?.branch ? (
                            <Button
                              variant="ghost"
                              className="h-7 px-2"
                              disabled={busy}
                              title={t("wt.compareHint", { base: main.branch, other: w.branch })}
                              onClick={() => guard(async () => setComparison(await gitIpc.compare(repo, main.branch as string, w.branch as string)))}
                            >
                              <GitCompare aria-hidden className="size-3.5" />
                              {t("wt.compare")}
                            </Button>
                          ) : null}
                          {removable ? (
                            confirm === w.path ? (
                              <>
                                <Button
                                  variant="danger"
                                  className="h-7 px-2"
                                  disabled={busy}
                                  onClick={() =>
                                    guard(async () => {
                                      await gitIpc.worktreeRemove(repo, w.path, w.ignored_names);
                                      setConfirm(null);
                                      setMessage(t("wt.removed", { branch: w.branch ?? "" }));
                                      await load();
                                    })
                                  }
                                >
                                  {t("wt.removeConfirm")}
                                </Button>
                                <Button variant="ghost" className="h-7 px-2" onClick={() => setConfirm(null)}>
                                  {t("common.cancel")}
                                </Button>
                              </>
                            ) : (
                              <Button
                                variant="ghost"
                                className="h-7 px-2"
                                disabled={w.state !== "clean" || w.locked}
                                title={w.state !== "clean" ? t("wt.removeDirty") : t("wt.removeHint")}
                                onClick={() => setConfirm(w.path)}
                              >
                                <Trash2 aria-hidden className="size-3.5" />
                              </Button>
                            )
                          ) : null}
                        </div>
                      </div>
                      {confirm === w.path ? (
                        <div className="mt-2 text-[11.5px] leading-relaxed text-warn">
                          {w.ignored > 0 ? (
                            <>
                              <p>{t("wt.removeWarn", { count: w.ignored, branch: w.branch ?? "" })}</p>
                              <p className="selectable mt-1 font-mono text-ink-muted">
                                {w.ignored_names.join("  ")}
                                {w.ignored > w.ignored_names.length ? "  …" : ""}
                              </p>
                            </>
                          ) : (
                            <p>{t("wt.removeWarnPlain", { branch: w.branch ?? "" })}</p>
                          )}
                        </div>
                      ) : null}
                    </li>
                  );
                })}
              </ul>
            )}
          </Panel>

          {comparison ? (
            <Panel className="p-5">
              <SectionTitle
                aside={
                  <Button variant="ghost" className="h-7 px-2" onClick={() => setComparison(null)}>
                    {t("common.close")}
                  </Button>
                }
              >
                <span className="font-mono normal-case tracking-normal text-ink-muted">{t("wt.compareTitle", { base: comparison.base, other: comparison.other })}</span>
              </SectionTitle>
              {comparison.files.length === 0 ? (
                <p className="text-[12px] text-ink-faint">{t("wt.compareNone")}</p>
              ) : (
                <>
                  <ul className="mb-3 grid gap-0.5 font-mono text-[11.5px]">
                    {comparison.files.map((f) => (
                      <li key={f.path} className="flex gap-3">
                        <span className="w-12 text-right text-ok">{f.added === null ? "bin" : `+${f.added}`}</span>
                        <span className="w-12 text-right text-bad">{f.removed === null ? "" : `−${f.removed}`}</span>
                        <span className="selectable truncate text-ink">{f.path}</span>
                      </li>
                    ))}
                  </ul>
                  <CodeBlock text={comparison.patch} diff className="max-h-[520px]" />
                  {comparison.truncated ? <p className="mt-1.5 text-[11.5px] text-ink-faint">{t("git.diffTruncated")}</p> : null}
                </>
              )}
            </Panel>
          ) : null}
        </div>
      )}
    </div>
  );
}
