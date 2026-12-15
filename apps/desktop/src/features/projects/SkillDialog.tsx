import { useState } from "react";
import { Button, Dialog, inputClass, LabeledField, Notice, textareaClass } from "../../components/ui";
import { useI18n } from "../../i18n";
import { describeError } from "../../lib/errors";
import { projectsIpc, type SkillDraft } from "../../lib/workspaceIpc";

/** Lower-case letters, digits and single dashes, up to 64 (the rule both agents share). */
export function validSkillName(name: string): boolean {
  return /^[a-z0-9]+(-[a-z0-9]+)*$/.test(name) && name.length <= 64;
}

/** Folds accents and spaces into a skill name: "Revisão rápida" → "revisao-rapida". */
export function skillSlug(text: string): string {
  return text
    .normalize("NFKD")
    .replace(/[̀-ͯ]/g, "")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "")
    .slice(0, 64)
    .replace(/-+$/g, "");
}

/**
 * Adds a skill for both agents: `.agents/skills/<name>/SKILL.md` for Codex
 * and `.claude/skills/<name>/SKILL.md` for Claude Code. Both are started by
 * the person only; neither agent runs them on its own.
 */
export function SkillDialog({
  path,
  initial,
  onClose,
}: {
  path: string;
  initial?: Partial<SkillDraft>;
  onClose: (done: boolean) => void;
}) {
  const { t } = useI18n();
  const [name, setName] = useState(initial?.name ?? "");
  const [description, setDescription] = useState(initial?.description ?? "");
  const [body, setBody] = useState(initial?.body ?? "");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [written, setWritten] = useState<string[] | null>(null);
  const nameOk = validSkillName(name);
  const ready = nameOk && description.trim() && !description.includes("\n") && body.trim();

  const save = async () => {
    setBusy(true);
    setError(null);
    try {
      setWritten(await projectsIpc.addSkill(path, { name, description: description.trim(), body }));
    } catch (reason) {
      setError(describeError(t, reason));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Dialog
      title={t("skill.addTitle")}
      onClose={() => onClose(!!written)}
      busy={busy}
      footer={
        written ? (
          <Button variant="primary" onClick={() => onClose(true)}>
            {t("common.done")}
          </Button>
        ) : (
          <>
            <Button variant="ghost" onClick={() => onClose(false)}>
              {t("common.cancel")}
            </Button>
            <Button variant="primary" onClick={save} disabled={!ready || busy}>
              {t("skill.save")}
            </Button>
          </>
        )
      }
    >
      {written ? (
        <Notice tone="ok">
          {t("skill.saved", { name })}
          <ul className="mt-1 font-mono text-[11.5px]">
            {written.map((file) => (
              <li key={file}>{file}</li>
            ))}
          </ul>
        </Notice>
      ) : (
        <div className="grid gap-3">
          <p className="text-[12px] leading-relaxed text-ink-muted">{t("skill.intro")}</p>
          <LabeledField label={t("skill.name")} hint={name && !nameOk ? <span className="text-bad">{t("err.skill.invalid_name")}</span> : t("skill.nameHint", { name: name || "name" })}>
            <input value={name} onChange={(e) => setName(e.target.value.toLowerCase())} maxLength={64} className={`${inputClass} font-mono`} spellCheck={false} />
          </LabeledField>
          <LabeledField label={t("skill.description")} hint={t("skill.descriptionHint")}>
            <input value={description} onChange={(e) => setDescription(e.target.value.replace(/\n/g, " "))} maxLength={500} className={inputClass} />
          </LabeledField>
          <LabeledField label={t("skill.body")}>
            <textarea value={body} onChange={(e) => setBody(e.target.value)} rows={10} className={`${textareaClass} font-mono`} spellCheck={false} />
          </LabeledField>
          {error ? <Notice tone="bad">{error}</Notice> : null}
        </div>
      )}
    </Dialog>
  );
}
