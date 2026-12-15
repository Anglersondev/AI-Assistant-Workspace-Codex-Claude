import { useEffect, useState } from "react";
import { Button, Dialog, LabeledField, Notice, Tabs, textareaClass } from "../../components/ui";
import { useI18n } from "../../i18n";
import { AGENT_NAMES } from "../../lib/agents";
import { describeError } from "../../lib/errors";
import { pickFolder, type Agent, type WorkMode } from "../../lib/ipc";
import { projectsIpc, type ListedProject } from "../../lib/workspaceIpc";
import { SkillDialog, skillSlug } from "../projects/SkillDialog";
import type { Launch } from "../terminal/launch";
import { useAgentOptions } from "../terminal/useAgentOptions";
import type { LibraryEntry } from "./library";

const selectClass = "h-8 w-full rounded-md border border-line bg-canvas px-2 text-[12px] text-ink";

/**
 * Starts a session with a prompt as its first message, or adds the prompt
 * to a project as a skill. The text can be adjusted before it is sent.
 */
export function UsePromptDialog({ entry, as, launch, onClose }: { entry: LibraryEntry; as: "session" | "skill"; launch: Launch; onClose: () => void }) {
  const { t } = useI18n();
  const [projects, setProjects] = useState<ListedProject[]>([]);
  const [project, setProject] = useState<string>("");
  const [agent, setAgent] = useState<Agent>("codex");
  const [mode, setMode] = useState<WorkMode>(entry.category === "plan" || entry.id === "builtin:auditoria" ? "plan" : "work");
  const [text, setText] = useState(entry.text);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [skillFor, setSkillFor] = useState<string | null>(null);

  useEffect(() => {
    projectsIpc.list().then(
      (list) => {
        const live = list.filter((p) => p.exists);
        setProjects(live);
        const first = live[0];
        if (first) {
          setProject(first.path);
          if (first.profile.agent) setAgent(first.profile.agent);
        }
      },
      (reason) => setError(describeError(t, reason)),
    );
  }, [t]);

  const chosen = projects.find((p) => p.path === project) ?? null;
  // Plan mode only where the installed CLI lists it (D-05); the choice is
  // kept while the capabilities load.
  const options = useAgentOptions(agent, chosen?.profile.account ?? null, null);
  const effectiveMode: WorkMode = options.canPlan ? mode : "work";

  const start = async () => {
    if (!project) return;
    setBusy(true);
    setError(null);
    try {
      const result = await launch({ agent, project, start: "new", mode: effectiveMode, model: null, effort: null, prompt: text, account: chosen?.profile.account ?? undefined });
      if (result.where === "external") setMessage(t("term.openedExternal", { app: result.app }));
      else onClose();
    } catch (reason) {
      setError(describeError(t, reason));
    } finally {
      setBusy(false);
    }
  };

  if (skillFor) {
    return <SkillDialog path={skillFor} initial={{ name: skillSlug(entry.title), description: entry.summary || entry.title, body: text }} onClose={onClose} />;
  }

  return (
    <Dialog
      // The button's label opens a dialog ("…"); the dialog's own title has no ellipsis.
      title={as === "session" ? t("lib.useTitle") : t("lib.asSkill").replace(/\s*(…|\.\.\.)$/, "")}
      onClose={onClose}
      busy={busy}
      footer={
        <>
          <Button variant="ghost" onClick={onClose} disabled={busy}>
            {message ? t("common.done") : t("common.cancel")}
          </Button>
          {as === "session" ? (
            <Button variant="primary" onClick={start} disabled={busy || !project || !text.trim() || !!options.error}>
              {t("term.launch")}
            </Button>
          ) : (
            <Button variant="primary" onClick={() => setSkillFor(project)} disabled={!project}>
              {t("common.next")}
            </Button>
          )}
        </>
      }
    >
      <div className="grid gap-3">
        <div className="grid grid-cols-[1fr_auto] items-end gap-2">
          <LabeledField label={t("lib.project")}>
            <select value={project} onChange={(e) => setProject(e.target.value)} className={selectClass}>
              {projects.length === 0 ? <option value="">{t("lib.noProjects")}</option> : null}
              {projects.map((p) => (
                <option key={p.path} value={p.path}>
                  {p.name}
                </option>
              ))}
            </select>
          </LabeledField>
          <Button
            onClick={() =>
              pickFolder().then(
                async (folder) => {
                  if (!folder) return;
                  const added = await projectsIpc.open(folder);
                  setProjects((list) => [{ ...added, exists: true }, ...list.filter((p) => p.path !== added.path)]);
                  setProject(added.path);
                },
                (reason) => setError(describeError(t, reason)),
              )
            }
          >
            {t("term.chooseFolder")}
          </Button>
        </div>
        {as === "session" ? (
          <>
            <div className="flex flex-wrap gap-3">
              <LabeledField label={t("term.agent")}>
                <Tabs label={t("term.agent")} value={agent} onChange={setAgent} options={[["codex", AGENT_NAMES.codex], ["claude", AGENT_NAMES.claude]]} />
              </LabeledField>
              <LabeledField label={t("term.mode")}>
                <Tabs
                  label={t("term.mode")}
                  value={effectiveMode}
                  onChange={setMode}
                  options={options.canPlan ? [["work", t("term.modeWork")], ["plan", t("term.modePlan")]] : [["work", t("term.modeWork")]]}
                />
              </LabeledField>
            </div>
            <LabeledField label={t("term.prompt")}>
              <textarea value={text} onChange={(e) => setText(e.target.value)} rows={10} className={textareaClass} />
            </LabeledField>
          </>
        ) : (
          <p className="text-[12px] leading-relaxed text-ink-muted">{t("lib.asSkillHint")}</p>
        )}
        {as === "session" && options.error ? <Notice tone="warn">{t("term.missingAgent", { agent: AGENT_NAMES[agent] })}</Notice> : null}
        {message ? <Notice tone="ok">{message}</Notice> : null}
        {error ? <Notice tone="bad">{error}</Notice> : null}
      </div>
    </Dialog>
  );
}
