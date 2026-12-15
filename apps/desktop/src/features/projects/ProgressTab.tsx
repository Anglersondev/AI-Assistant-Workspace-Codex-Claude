import { ArrowRight, Archive, Eye, Play, Save } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { Panel, SectionTitle } from "../../components/Panel";
import { Button, CodeBlock, LabeledField, Notice, Tabs, textareaClass } from "../../components/ui";
import { useI18n } from "../../i18n";
import { AGENT_NAMES, agentLabel, otherAgent } from "../../lib/agents";
import { describeError } from "../../lib/errors";
import { formatBytes, formatIsoDate, localIsoMinute } from "../../lib/format";
import type { Agent } from "../../lib/ipc";
import { projectsIpc, type ListedProject, type ProgressView, type ProjectLanguage } from "../../lib/workspaceIpc";
import type { Launch } from "../terminal/launch";

/** Checkpoints kept in the file; older ones can be moved to the legacy folder. */
const KEEP = 3;

type After = "none" | "continue" | "review";

/**
 * The project's progress file: one checkpoint per handover, so either agent
 * (or a new session) picks up exactly where the last one stopped.
 */
export function ProgressTab({ project, language, launch }: { project: ListedProject; language: ProjectLanguage; launch: Launch }) {
  const { t, language: ui } = useI18n();
  const [view, setView] = useState<ProgressView | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<{ tone: "ok" | "bad"; text: string } | null>(null);
  const [from, setFrom] = useState<Agent>(project.profile.agent ?? "codex");
  const [to, setTo] = useState<Agent>(otherAgent(project.profile.agent ?? "codex"));
  const [fields, setFields] = useState({ files: "", tests: "", decisions: "", issues: "", next: "" });
  const [busy, setBusy] = useState(false);
  const [showFile, setShowFile] = useState(false);

  const load = useCallback(() => {
    projectsIpc.progress(project.path, language).then(
      (value) => {
        setView(value);
        setError(null);
      },
      (reason) => setError(describeError(t, reason)),
    );
  }, [project.path, language, t]);
  useEffect(load, [load]);

  const set = (name: keyof typeof fields) => (event: { target: { value: string } }) => setFields((f) => ({ ...f, [name]: event.target.value }));

  const save = async (after: After) => {
    setBusy(true);
    setMessage(null);
    try {
      const path = await projectsIpc.checkpoint(project.path, language, { from, to, date: localIsoMinute(new Date()), ...fields });
      setFields({ files: "", tests: "", decisions: "", issues: "", next: "" });
      load();
      let text = t("prog.saved", { path });
      if (after !== "none") {
        const prompts = await projectsIpc.prompts(project.path, language);
        const result = await launch({
          agent: to,
          project: project.path,
          start: "new",
          mode: after === "review" ? "plan" : "work",
          model: null,
          effort: null,
          prompt: after === "review" ? prompts.review_prompt : prompts.continue_prompt,
          account: project.profile.account ?? undefined,
        });
        if (result.where === "external") text = `${text} ${t("term.openedExternal", { app: result.app })}`;
      }
      setMessage({ tone: "ok", text });
    } catch (reason) {
      setMessage({ tone: "bad", text: describeError(t, reason) });
    } finally {
      setBusy(false);
    }
  };

  const compact = async () => {
    setBusy(true);
    try {
      const moved = await projectsIpc.compact(project.path, language);
      setMessage({ tone: "ok", text: moved ? t("prog.compacted", { path: moved }) : t("prog.nothingToCompact") });
      load();
    } catch (reason) {
      setMessage({ tone: "bad", text: describeError(t, reason) });
    } finally {
      setBusy(false);
    }
  };

  if (error) return <Notice tone="bad">{error}</Notice>;
  if (!view) return null;
  const checkpoints = [...view.checkpoints].reverse();
  const agents: [Agent, string][] = [
    ["codex", AGENT_NAMES.codex],
    ["claude", AGENT_NAMES.claude],
  ];

  return (
    <div className="grid gap-5">
      <Panel className="p-5">
        <SectionTitle>{t("prog.newTitle")}</SectionTitle>
        <div className="flex flex-wrap items-end gap-3">
          <LabeledField label={t("prog.from")}>
            <Tabs label={t("prog.from")} value={from} onChange={setFrom} options={agents} />
          </LabeledField>
          <ArrowRight aria-hidden className="mb-2 size-4 text-ink-faint" />
          <LabeledField label={t("prog.to")}>
            <Tabs label={t("prog.to")} value={to} onChange={setTo} options={agents} />
          </LabeledField>
        </div>
        <div className="mt-3 grid grid-cols-2 gap-3 max-[1000px]:grid-cols-1">
          <LabeledField label={t("prog.files")}>
            <textarea rows={3} value={fields.files} onChange={set("files")} className={textareaClass} />
          </LabeledField>
          <LabeledField label={t("prog.tests")}>
            <textarea rows={3} value={fields.tests} onChange={set("tests")} className={textareaClass} placeholder={t("prog.testsPlaceholder")} />
          </LabeledField>
          <LabeledField label={t("prog.decisions")}>
            <textarea rows={3} value={fields.decisions} onChange={set("decisions")} className={textareaClass} />
          </LabeledField>
          <LabeledField label={t("prog.issues")}>
            <textarea rows={3} value={fields.issues} onChange={set("issues")} className={textareaClass} />
          </LabeledField>
        </div>
        <div className="mt-3">
          <LabeledField label={t("prog.next")} hint={t("prog.nextHint")}>
            <textarea rows={2} value={fields.next} onChange={set("next")} className={textareaClass} />
          </LabeledField>
        </div>
        <div className="mt-4 flex flex-wrap gap-2">
          <Button variant="primary" onClick={() => save("none")} disabled={busy || !fields.next.trim()}>
            <Save aria-hidden className="size-3.5" />
            {t("prog.save")}
          </Button>
          <Button onClick={() => save("continue")} disabled={busy || !fields.next.trim()}>
            <Play aria-hidden className="size-3.5" />
            {t("prog.saveContinue", { agent: AGENT_NAMES[to] })}
          </Button>
          <Button onClick={() => save("review")} disabled={busy || !fields.next.trim()} title={t("prog.reviewHint")}>
            <Eye aria-hidden className="size-3.5" />
            {t("prog.saveReview", { agent: AGENT_NAMES[to] })}
          </Button>
        </div>
        <p className="mt-2 text-[11.5px] leading-relaxed text-ink-faint">{t("prog.reviewHint")}</p>
        {message ? (
          <div className="mt-3">
            <Notice tone={message.tone}>{message.text}</Notice>
          </div>
        ) : null}
      </Panel>

      <Panel className="p-5">
        <SectionTitle
          aside={
            view.checkpoints.length > KEEP ? (
              <Button variant="ghost" className="h-7 px-2" onClick={compact} disabled={busy} title={t("prog.compactHint")}>
                <Archive aria-hidden className="size-3.5" />
                {t("prog.compact")}
              </Button>
            ) : null
          }
        >
          {t("prog.checkpoints")}
        </SectionTitle>
        <p className="mb-3 font-mono text-[11.5px] text-ink-faint">
          {view.path} · {view.exists ? formatBytes(view.bytes, ui) : t("prog.notCreated")}
        </p>
        {checkpoints.length === 0 ? (
          <p className="text-[12px] text-ink-faint">{t("prog.none")}</p>
        ) : (
          <ol className="divide-y divide-line">
            {checkpoints.map((c, index) => (
              <li key={`${c.date}:${index}`} className="py-2">
                <div className="flex items-baseline gap-2 text-[12px]">
                  <time dateTime={c.date} className="tabular-nums text-ink-muted">
                    {formatIsoDate(c.date, ui)}
                  </time>
                  <span className="text-ink">
                    {agentLabel(c.from)} → {agentLabel(c.to)}
                  </span>
                </div>
                {c.next ? <p className="selectable mt-0.5 text-[12px] leading-relaxed text-ink-muted">{t("prog.nextShort", { next: c.next })}</p> : null}
              </li>
            ))}
          </ol>
        )}
        {view.exists ? (
          <div className="mt-3">
            <Button variant="ghost" className="h-7 px-2" onClick={() => setShowFile((s) => !s)}>
              {showFile ? t("prog.hideFile") : t("prog.showFile")}
            </Button>
            {showFile ? <CodeBlock text={view.text} className="mt-2 max-h-[420px] whitespace-pre-wrap" /> : null}
          </div>
        ) : null}
      </Panel>
    </div>
  );
}
