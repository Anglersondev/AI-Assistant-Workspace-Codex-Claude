import { Check, History, Play, Plus, RotateCcw, Sparkles, Wand2, X } from "lucide-react";
import { lazy, Suspense, useEffect, useState } from "react";
import { Panel, SectionTitle } from "../../components/Panel";
import { Badge, Button, LabeledField, Notice, Tabs } from "../../components/ui";
import { useI18n } from "../../i18n";
import { AGENT_NAMES } from "../../lib/agents";
import { describeError } from "../../lib/errors";
import { accountsIpc, agentIpc, type Account, type Agent, type LaunchRequest, type SessionStart, type WorkMode } from "../../lib/ipc";
import { projectsIpc, type ListedProject, type ProjectLanguage, type ProjectOverview } from "../../lib/workspaceIpc";
import type { Launch } from "../terminal/launch";
import { displayCommand } from "../terminal/options";
import { useAgentOptions } from "../terminal/useAgentOptions";

const OrganizeDialog = lazy(() => import("./OrganizeDialog").then((m) => ({ default: m.OrganizeDialog })));
const SkillDialog = lazy(() => import("./SkillDialog").then((m) => ({ default: m.SkillDialog })));

const selectClass = "h-8 w-full rounded-md border border-line bg-canvas px-2 text-[12px] text-ink";

/** Start or continue work in the project, with its saved defaults; plus what the project holds. */
export function OverviewTab({
  project,
  language,
  launch,
  onChanged,
}: {
  project: ListedProject;
  language: ProjectLanguage;
  launch: Launch;
  onChanged: (options?: { remount?: boolean }) => void;
}) {
  const { t } = useI18n();
  const profile = project.profile;
  const [overview, setOverview] = useState<ProjectOverview | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [agent, setAgent] = useState<Agent>(profile.agent ?? "codex");
  const [model, setModel] = useState(profile.model ?? "");
  const [effort, setEffort] = useState(profile.effort ?? "");
  const [mode, setMode] = useState<WorkMode>(profile.mode ?? "work");
  const [accounts, setAccounts] = useState<Account[]>([]);
  const [account, setAccount] = useState<string | null>(profile.account ?? null);
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<{ tone: "ok" | "bad"; text: string } | null>(null);
  const [dialog, setDialog] = useState<"organize" | "skill" | null>(null);
  const [preview, setPreview] = useState<string | null>(null);
  const options = useAgentOptions(agent, account, model || null);

  useEffect(() => {
    let current = true;
    projectsIpc.overview(project.path, language).then(
      (value) => current && setOverview(value),
      (reason) => current && setError(describeError(t, reason)),
    );
    accountsIpc.view().then(
      (view) => current && setAccounts(view.accounts),
      () => {},
    );
    return () => {
      current = false;
    };
  }, [project.path, language, t]);

  // A model or effort the CLI does not offer is dropped rather than sent.
  useEffect(() => {
    if (!options.report) return;
    if (model && !options.models.some((m) => m.value === model)) setModel("");
    if (effort && !options.efforts.includes(effort)) setEffort("");
    if (mode === "plan" && !options.canPlan) setMode("work");
  }, [options.report, options.models, options.efforts, options.canPlan, model, effort, mode]);

  const changeAgent = (next: Agent) => {
    setAgent(next);
    setModel("");
    setEffort("");
  };

  const request = (start: SessionStart, prompt: string | null): LaunchRequest => ({
    agent,
    project: project.path,
    start,
    mode,
    model: model || null,
    effort: effort || null,
    prompt,
    account,
  });

  useEffect(() => {
    let current = true;
    setPreview(null);
    agentIpc.plan(request("new", null)).then(
      (spec) => current && setPreview(displayCommand(spec.program, spec.args, spec.env)),
      () => {},
    );
    return () => {
      current = false;
    };
    // The request is rebuilt from these values.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [agent, model, effort, mode, account, project.path]);

  const start = async (kind: "continue" | "new" | "resume") => {
    setBusy(true);
    setMessage(null);
    try {
      let prompt: string | null = null;
      if (kind === "continue") prompt = (await projectsIpc.prompts(project.path, language)).continue_prompt;
      const result = await launch(request(kind === "resume" ? "continue_last" : "new", prompt));
      void projectsIpc.open(project.path).catch(() => {});
      if (result.where === "external") setMessage({ tone: "ok", text: t("term.openedExternal", { app: result.app }) });
    } catch (reason) {
      setMessage({ tone: "bad", text: describeError(t, reason) });
    } finally {
      setBusy(false);
    }
  };

  const saveDefaults = async () => {
    try {
      await projectsIpc.profile(project.path, {
        ...profile,
        agent,
        model: model || null,
        effort: effort || null,
        mode,
        account,
      });
      setMessage({ tone: "ok", text: t("proj.defaultsSaved") });
      // The choices on screen are the saved ones; only the list is refreshed.
      onChanged({ remount: false });
    } catch (reason) {
      setMessage({ tone: "bad", text: describeError(t, reason) });
    }
  };

  const needsOrganize = overview && (overview.v1 || (!overview.agents_md && !overview.claude_md) || !overview.progress);
  const fileRow = (name: string, present: boolean) => (
    <li key={name} className="flex items-center gap-2 py-1">
      {present ? <Check aria-hidden className="size-3.5 text-ok" /> : <X aria-hidden className="size-3.5 text-ink-faint" />}
      <span className={`font-mono text-[12px] ${present ? "text-ink" : "text-ink-faint"}`}>{name}</span>
      <span className="sr-only">{present ? t("common.present") : t("common.absent")}</span>
    </li>
  );

  return (
    <div className="grid gap-5">
      {error ? <Notice tone="bad">{error}</Notice> : null}
      {overview?.v1 ? (
        <Notice
          tone="warn"
          action={
            <Button onClick={() => setDialog("organize")}>
              <Wand2 aria-hidden className="size-3.5" />
              {t("org.open")}
            </Button>
          }
        >
          {t("proj.v1Notice")}
        </Notice>
      ) : needsOrganize ? (
        <Notice
          tone="info"
          action={
            <Button onClick={() => setDialog("organize")}>
              <Wand2 aria-hidden className="size-3.5" />
              {t("org.open")}
            </Button>
          }
        >
          {t("proj.organizeNotice")}
        </Notice>
      ) : null}

      <Panel className="p-5">
        <SectionTitle>{t("proj.startTitle")}</SectionTitle>
        <div className="grid grid-cols-[auto_1fr_1fr] items-end gap-3">
          <LabeledField label={t("term.agent")}>
            <Tabs label={t("term.agent")} value={agent} onChange={changeAgent} options={[["codex", AGENT_NAMES.codex], ["claude", AGENT_NAMES.claude]]} />
          </LabeledField>
          <LabeledField label={t("term.model")}>
            <select value={model} onChange={(e) => setModel(e.target.value)} className={selectClass} disabled={options.models.length === 0}>
              <option value="">{t("term.default")}</option>
              {options.models.map((m) => (
                <option key={m.value} value={m.value}>
                  {m.label}
                </option>
              ))}
            </select>
          </LabeledField>
          <LabeledField label={t("term.effort")}>
            <select value={effort} onChange={(e) => setEffort(e.target.value)} className={selectClass} disabled={options.efforts.length === 0}>
              <option value="">{t("term.default")}</option>
              {options.efforts.map((level) => (
                <option key={level} value={level}>
                  {level}
                </option>
              ))}
            </select>
          </LabeledField>
        </div>
        <div className="mt-3 grid grid-cols-[auto_1fr_auto] items-end gap-3">
          <LabeledField label={t("term.mode")}>
            <Tabs
              label={t("term.mode")}
              value={mode}
              onChange={setMode}
              options={options.canPlan ? [["work", t("term.modeWork")], ["plan", t("term.modePlan")]] : [["work", t("term.modeWork")]]}
            />
          </LabeledField>
          <LabeledField label={t("account.label")}>
            <select value={account ?? ""} onChange={(e) => setAccount(e.target.value || null)} className={selectClass}>
              <option value="">{t("account.default")}</option>
              {accounts.map((a) => (
                <option key={a.id} value={a.id}>
                  {a.name}
                </option>
              ))}
            </select>
          </LabeledField>
          <Button variant="ghost" onClick={saveDefaults}>
            {t("proj.saveDefaults")}
          </Button>
        </div>
        {options.error ? (
          <div className="mt-3">
            <Notice tone="warn">{t("term.missingAgent", { agent: AGENT_NAMES[agent] })}</Notice>
          </div>
        ) : null}
        <div className="mt-4 flex flex-wrap items-center gap-2">
          <Button variant="primary" onClick={() => start("continue")} disabled={busy || !!options.error} title={t("proj.continueHint")}>
            <Play aria-hidden className="size-3.5" />
            {t("proj.continue")}
          </Button>
          <Button onClick={() => start("new")} disabled={busy || !!options.error}>
            <Plus aria-hidden className="size-3.5" />
            {t("proj.newSession")}
          </Button>
          <Button onClick={() => start("resume")} disabled={busy || !!options.error}>
            <History aria-hidden className="size-3.5" />
            {t("term.startContinue")}
          </Button>
        </div>
        <p className="mt-2 text-[11.5px] leading-relaxed text-ink-faint">{t("proj.continueHint")}</p>
        {preview ? (
          <details className="mt-2">
            <summary className="cursor-default text-[11.5px] text-ink-faint">{t("term.command")}</summary>
            <code className="selectable mt-1 block break-all rounded-md bg-canvas px-2.5 py-2 font-mono text-[11px] text-ink-muted">{preview}</code>
          </details>
        ) : null}
        {message ? (
          <div className="mt-3">
            <Notice tone={message.tone}>{message.text}</Notice>
          </div>
        ) : null}
      </Panel>

      {overview ? (
        <div className="grid grid-cols-2 gap-5 max-[1000px]:grid-cols-1">
          <Panel className="p-5">
            <SectionTitle
              aside={
                <Button variant="ghost" onClick={() => setDialog("organize")} className="h-7 px-2">
                  <RotateCcw aria-hidden className="size-3.5" />
                  {t("org.open")}
                </Button>
              }
            >
              {t("proj.instructions")}
            </SectionTitle>
            <ul>
              {fileRow("AGENTS.md", overview.agents_md)}
              {fileRow("CLAUDE.md", overview.claude_md)}
              {fileRow(overview.layout.progress, overview.progress)}
            </ul>
            <p className="mt-2 text-[11.5px] leading-relaxed text-ink-faint">{t("proj.instructionsHint")}</p>
            <div className="mt-3 text-[11.5px] text-ink-faint">
              {overview.git_root ? t("proj.gitRepo", { path: overview.git_root }) : t("proj.noGit")}
            </div>
          </Panel>

          <Panel className="p-5">
            <SectionTitle>{t("proj.detected")}</SectionTitle>
            {overview.detected.technologies.length === 0 ? (
              <p className="text-[12px] text-ink-faint">{t("proj.detectedNone")}</p>
            ) : (
              <>
                <div className="flex flex-wrap gap-1.5">
                  {overview.detected.technologies.map((tech) => (
                    <Badge key={tech}>{tech}</Badge>
                  ))}
                </div>
                {overview.detected.folder ? <p className="mt-2 text-[11.5px] text-ink-faint">{t("proj.detectedIn", { folder: overview.detected.folder })}</p> : null}
                <dl className="mt-3 grid grid-cols-[auto_1fr] gap-x-3 gap-y-1 text-[12px]">
                  {Object.entries(overview.detected.commands).map(([name, command]) => (
                    <div key={name} className="contents">
                      <dt className="text-ink-faint">{name}</dt>
                      <dd className="selectable truncate font-mono text-[11.5px] text-ink-muted">{command}</dd>
                    </div>
                  ))}
                </dl>
              </>
            )}
          </Panel>

          <Panel className="col-span-2 p-5 max-[1000px]:col-span-1">
            <SectionTitle
              aside={
                <Button variant="ghost" onClick={() => setDialog("skill")} className="h-7 px-2">
                  <Plus aria-hidden className="size-3.5" />
                  {t("skill.add")}
                </Button>
              }
            >
              {t("skill.title")}
            </SectionTitle>
            {overview.skills.length === 0 ? (
              <p className="text-[12px] text-ink-faint">{t("skill.none")}</p>
            ) : (
              <ul className="divide-y divide-line">
                {overview.skills.map((skill) => (
                  <li key={skill.name} className="flex items-start gap-3 py-2">
                    <Sparkles aria-hidden className="mt-0.5 size-3.5 shrink-0 text-accent" />
                    <div className="min-w-0 flex-1">
                      <div className="font-mono text-[12px] text-ink">
                        <span title={t("skill.claudeUse")}>/{skill.name}</span>
                        <span className="ml-2 text-ink-faint" title={t("skill.codexUse")}>
                          ${skill.name}
                        </span>
                      </div>
                      {skill.description ? <p className="mt-0.5 text-[11.5px] leading-relaxed text-ink-muted">{skill.description}</p> : null}
                    </div>
                    <div className="flex shrink-0 gap-1">
                      {skill.codex ? <Badge tone="accent">Codex</Badge> : null}
                      {skill.claude ? <Badge tone="accent">Claude</Badge> : null}
                    </div>
                  </li>
                ))}
              </ul>
            )}
            <p className="mt-3 text-[11.5px] leading-relaxed text-ink-faint">{t("skill.hint")}</p>
          </Panel>
        </div>
      ) : null}

      <Suspense fallback={null}>
        {dialog === "organize" ? (
          <OrganizeDialog
            path={project.path}
            language={overview?.language ?? language}
            onClose={(done) => {
              setDialog(null);
              if (done) onChanged();
            }}
          />
        ) : null}
        {dialog === "skill" ? (
          <SkillDialog
            path={project.path}
            onClose={(done) => {
              setDialog(null);
              if (done) onChanged();
            }}
          />
        ) : null}
      </Suspense>
    </div>
  );
}
