import { useState } from "react";
import { Button, Dialog, inputClass, LabeledField, Notice, textareaClass } from "../../components/ui";
import { useI18n } from "../../i18n";
import { describeError } from "../../lib/errors";
import { libraryIpc } from "../../lib/workspaceIpc";
import { CATEGORIES, CATEGORY_LABELS, type LibraryEntry } from "./library";

const selectClass = "h-8 w-full rounded-md border border-line bg-canvas px-2 text-[12px] text-ink";

/** Creates or edits one of the person's own prompts. Ready-made prompts are copied, never changed. */
export function PromptEditor({ entry, onClose }: { entry: LibraryEntry | null; onClose: (saved: string | null) => void }) {
  const { t } = useI18n();
  const editing = entry && !entry.builtin && entry.id ? entry.id : null;
  const [title, setTitle] = useState(entry?.title ?? "");
  const [category, setCategory] = useState(entry?.category ?? "");
  const [text, setText] = useState(entry?.text ?? "");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const save = async () => {
    setBusy(true);
    setError(null);
    try {
      const saved = await libraryIpc.save({ id: editing, title: title.trim(), category, text });
      onClose(saved.id);
    } catch (reason) {
      setError(describeError(t, reason));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Dialog
      title={editing ? t("lib.editTitle") : t("lib.newTitle")}
      onClose={() => onClose(null)}
      busy={busy}
      footer={
        <>
          <Button variant="ghost" onClick={() => onClose(null)} disabled={busy}>
            {t("common.cancel")}
          </Button>
          <Button variant="primary" onClick={save} disabled={busy || !title.trim() || !text.trim()}>
            {t("common.save")}
          </Button>
        </>
      }
    >
      <div className="grid gap-3">
        <div className="grid grid-cols-[1fr_200px] gap-3">
          <LabeledField label={t("lib.titleField")}>
            <input value={title} onChange={(e) => setTitle(e.target.value)} maxLength={120} className={inputClass} />
          </LabeledField>
          <LabeledField label={t("lib.category")}>
            <select value={category} onChange={(e) => setCategory(e.target.value)} className={selectClass}>
              <option value="">{t("lib.noCategory")}</option>
              {CATEGORIES.map((c) => (
                <option key={c} value={c}>
                  {t(CATEGORY_LABELS[c])}
                </option>
              ))}
            </select>
          </LabeledField>
        </div>
        <LabeledField label={t("lib.text")} hint={t("lib.textHint")}>
          <textarea value={text} onChange={(e) => setText(e.target.value)} rows={14} className={textareaClass} />
        </LabeledField>
        {error ? <Notice tone="bad">{error}</Notice> : null}
      </div>
    </Dialog>
  );
}
