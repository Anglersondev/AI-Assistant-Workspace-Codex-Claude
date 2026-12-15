import { useEffect, useState } from "react";
import { Button, Dialog, LabeledField, Notice, Tabs } from "../../components/ui";
import { LANGUAGE_NAMES, useI18n } from "../../i18n";
import { describeError } from "../../lib/errors";
import { projectsIpc, PROJECT_LANGUAGES, type OrganizeApplied, type OrganizePreview, type ProjectLanguage, type Structure } from "../../lib/workspaceIpc";
import { actionView, blockerKey } from "./projectView";

const selectClass = "h-8 w-full rounded-md border border-line bg-canvas px-2 text-[12px] text-ink";

/**
 * Shows every change "Organize" would make before making it. Originals are
 * copied to a dated legacy folder first; nothing is deleted.
 */
export function OrganizeDialog({ path, language: initial, onClose }: { path: string; language: ProjectLanguage; onClose: (done: boolean) => void }) {
  const { t } = useI18n();
  const [language, setLanguage] = useState<ProjectLanguage>(initial);
  const [structure, setStructure] = useState<Structure>("essential");
  const [preview, setPreview] = useState<OrganizePreview | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [done, setDone] = useState<OrganizeApplied | null>(null);

  useEffect(() => {
    let current = true;
    setPreview(null);
    setError(null);
    projectsIpc.organizePreview(path, language, structure).then(
      (value) => {
        if (!current) return;
        setPreview(value);
        // The project's own files decide its language once it has them.
        if (value.language !== language) setLanguage(value.language);
      },
      (reason) => current && setError(describeError(t, reason)),
    );
    return () => {
      current = false;
    };
  }, [path, language, structure, t]);

  const apply = async () => {
    if (!preview) return;
    setBusy(true);
    setError(null);
    try {
      setDone(await projectsIpc.organizeApply(path, language, structure, preview.token));
    } catch (reason) {
      setError(describeError(t, reason));
    } finally {
      setBusy(false);
    }
  };

  const blocked = !preview || preview.blockers.length > 0;
  const nothing = preview && preview.actions.length === 0;

  return (
    <Dialog
      title={t("org.title")}
      onClose={() => onClose(!!done)}
      busy={busy}
      footer={
        done ? (
          <Button variant="primary" onClick={() => onClose(true)}>
            {t("common.done")}
          </Button>
        ) : (
          <>
            <Button variant="ghost" onClick={() => onClose(false)} disabled={busy}>
              {t("common.cancel")}
            </Button>
            <Button variant="primary" onClick={apply} disabled={busy || blocked || !!nothing}>
              {busy ? t("common.working") : t("org.apply")}
            </Button>
          </>
        )
      }
    >
      {done ? (
        <Notice tone="ok">
          {t("org.done", { count: done.actions })}
          {done.legacy_folder ? <span className="mt-1 block font-mono text-[11.5px]">{t("org.doneLegacy", { path: done.legacy_folder })}</span> : null}
        </Notice>
      ) : (
        <div className="grid gap-4">
          <p className="text-[12px] leading-relaxed text-ink-muted">{t("org.intro")}</p>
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
          {error ? <Notice tone="bad">{error}</Notice> : null}
          {preview ? (
            <>
              {preview.v1 ? <Notice tone="info">{t("org.v1")}</Notice> : null}
              {preview.blockers.length > 0 ? (
                <Notice tone="bad">
                  <span className="font-medium">{t("org.blocked")}</span>
                  <ul className="mt-1 list-disc pl-4">
                    {preview.blockers.map((b) => (
                      <li key={`${b.code}:${b.path}`}>{t(blockerKey(b.code), { path: b.path })}</li>
                    ))}
                  </ul>
                </Notice>
              ) : null}
              {nothing ? (
                <Notice tone="ok">{t("org.nothing")}</Notice>
              ) : (
                <div>
                  <h3 className="mb-1.5 text-[11px] font-semibold uppercase tracking-[0.08em] text-ink-faint">{t("org.changes", { count: preview.actions.length })}</h3>
                  <ol className="selectable grid gap-1 rounded-lg border border-line bg-canvas p-3 text-[12px] text-ink-muted">
                    {preview.actions.map((action, index) => {
                      const view = actionView(action);
                      return (
                        <li key={index} className="flex gap-2">
                          <span className="w-5 shrink-0 text-right text-ink-faint">{index + 1}.</span>
                          <span className="min-w-0 break-words">{t(view.key, view.values)}</span>
                        </li>
                      );
                    })}
                  </ol>
                  <p className="mt-2 text-[11.5px] leading-relaxed text-ink-faint">{t("org.legacy", { path: preview.legacy })}</p>
                </div>
              )}
            </>
          ) : null}
        </div>
      )}
    </Dialog>
  );
}
