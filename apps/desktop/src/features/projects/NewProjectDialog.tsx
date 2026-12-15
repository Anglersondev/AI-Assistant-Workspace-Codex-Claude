import { FolderOpen } from "lucide-react";
import { useEffect, useState } from "react";
import { Button, Dialog, inputClass, LabeledField, Notice, Tabs } from "../../components/ui";
import { LANGUAGE_NAMES, useI18n } from "../../i18n";
import { describeError } from "../../lib/errors";
import { pickFolder, type Agent } from "../../lib/ipc";
import { projectsIpc, PROJECT_LANGUAGES, type CreatePlan, type CreateRequest, type ProjectLanguage, type Structure } from "../../lib/workspaceIpc";
import { loadProjectParent, saveProjectParent } from "../../lib/preferences";
import { projectLanguage } from "./projectView";

const selectClass = "h-8 w-full rounded-md border border-line bg-canvas px-2 text-[12px] text-ink";

/** Creates a project folder with instructions both agents read, in the chosen language. */
export function NewProjectDialog({ onClose, onCreated }: { onClose: () => void; onCreated: (path: string) => void }) {
  const { t, language: ui } = useI18n();
  // The folder chosen last time, or the one brought from version 1.
  const [parent, setParent] = useState<string | null>(loadProjectParent);
  const [name, setName] = useState("");
  const [language, setLanguage] = useState<ProjectLanguage>(projectLanguage(null, ui));
  const [structure, setStructure] = useState<Structure>("essential");
  const [group, setGroup] = useState<Agent | "none">("none");
  const [gitInit, setGitInit] = useState(true);
  const [plan, setPlan] = useState<CreatePlan | null>(null);
  const [planError, setPlanError] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [gitFailed, setGitFailed] = useState<string | null>(null);

  const request: CreateRequest | null =
    parent && name.trim() ? { parent, name: name.trim(), language, structure, group: group === "none" ? null : group, git_init: gitInit } : null;
  const key = JSON.stringify(request);

  useEffect(() => {
    if (!request) {
      setPlan(null);
      setPlanError(null);
      return;
    }
    let current = true;
    projectsIpc.createPlan(request).then(
      (value) => {
        if (!current) return;
        setPlan(value);
        setPlanError(null);
      },
      (reason) => {
        if (!current) return;
        setPlan(null);
        setPlanError(describeError(t, reason));
      },
    );
    return () => {
      current = false;
    };
    // `key` holds every field of the request.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key, t]);

  const create = async () => {
    if (!request) return;
    setBusy(true);
    setError(null);
    try {
      const created = await projectsIpc.create(request);
      saveProjectParent(request.parent);
      // The folder exists either way; a failed `git init` is reported, not hidden.
      if (created.git_initialized === false) setGitFailed(created.target);
      else onCreated(created.target);
    } catch (reason) {
      setError(describeError(t, reason));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Dialog
      title={t("proj.new")}
      onClose={onClose}
      busy={busy}
      width="max-w-[720px]"
      footer={
        <>
          <Button variant="ghost" onClick={onClose} disabled={busy}>
            {t("common.cancel")}
          </Button>
          {gitFailed ? (
            <Button variant="primary" onClick={() => onCreated(gitFailed)}>
              {t("common.done")}
            </Button>
          ) : (
            <Button variant="primary" onClick={create} disabled={!plan || busy}>
              {t("proj.create")}
            </Button>
          )}
        </>
      }
    >
      <div className="grid gap-4">
        <div className="grid grid-cols-[1fr_auto] items-end gap-2">
          <LabeledField label={t("proj.parent")}>
            <div className={`${inputClass} flex items-center truncate font-mono ${parent ? "" : "text-ink-faint"}`}>{parent ?? t("term.noFolder")}</div>
          </LabeledField>
          <Button
            onClick={() =>
              pickFolder().then(
                (folder) => {
                  if (folder) setParent(folder);
                },
                (reason) => setError(describeError(t, reason)),
              )
            }
          >
            <FolderOpen aria-hidden className="size-3.5" />
            {t("term.chooseFolder")}
          </Button>
        </div>
        <LabeledField label={t("proj.name")} hint={t("proj.nameHint")}>
          <input value={name} onChange={(e) => setName(e.target.value)} maxLength={120} className={inputClass} />
        </LabeledField>
        <div className="grid grid-cols-2 gap-3">
          <LabeledField label={t("proj.fileLanguage")} hint={t("proj.fileLanguageHint")}>
            <select value={language} onChange={(e) => setLanguage(e.target.value as ProjectLanguage)} className={selectClass}>
              {PROJECT_LANGUAGES.map((code) => (
                <option key={code} value={code}>
                  {LANGUAGE_NAMES[code]}
                </option>
              ))}
            </select>
          </LabeledField>
          <LabeledField label={t("proj.structure")} hint={structure === "essential" ? t("proj.structureEssentialHint") : t("proj.structureOrganizedHint")}>
            <Tabs
              label={t("proj.structure")}
              value={structure}
              onChange={setStructure}
              options={[
                ["essential", t("proj.structureEssential")],
                ["organized", t("proj.structureOrganized")],
              ]}
            />
          </LabeledField>
        </div>
        <div className="grid grid-cols-2 gap-3">
          <LabeledField label={t("proj.group")} hint={t("proj.groupHint")}>
            <select value={group} onChange={(e) => setGroup(e.target.value as Agent | "none")} className={selectClass}>
              <option value="none">{t("proj.groupNone")}</option>
              <option value="codex">CODEX/</option>
              <option value="claude">CLAUDE/</option>
            </select>
          </LabeledField>
          <label className="flex items-center gap-2 self-center pt-4 text-[12px] text-ink">
            <input type="checkbox" checked={gitInit} onChange={(e) => setGitInit(e.target.checked)} className="accent-[var(--accent)]" />
            {t("proj.gitInit")}
          </label>
        </div>
        {planError ? <Notice tone="bad">{planError}</Notice> : null}
        {plan ? (
          <div>
            <h3 className="mb-1.5 text-[11px] font-semibold uppercase tracking-[0.08em] text-ink-faint">{t("proj.willCreate")}</h3>
            <div className="selectable rounded-lg border border-line bg-canvas p-3 font-mono text-[11.5px] leading-relaxed text-ink-muted">
              <div className="text-ink">{plan.target}</div>
              {[...plan.folders.map((f) => `${f}/`), ...plan.files].map((entry) => (
                <div key={entry} className="pl-4">
                  {entry}
                </div>
              ))}
            </div>
          </div>
        ) : null}
        {gitFailed ? <Notice tone="warn">{t("proj.gitInitFailed")}</Notice> : null}
        {error ? <Notice tone="bad">{error}</Notice> : null}
      </div>
    </Dialog>
  );
}
