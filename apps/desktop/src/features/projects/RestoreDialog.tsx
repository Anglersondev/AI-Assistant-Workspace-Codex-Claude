import { useState } from "react";
import { Button, Dialog, Notice } from "../../components/ui";
import { useI18n } from "../../i18n";
import { describeError } from "../../lib/errors";
import { formatBytes, formatNumber } from "../../lib/format";
import { pickFolder } from "../../lib/ipc";
import { pickZip, projectsIpc, type RestorePreview } from "../../lib/workspaceIpc";
import { problemKey } from "./projectView";

/**
 * Restores a ZIP into a new folder named after it. Every entry is checked
 * before anything is written; existing folders are never overwritten.
 */
export function RestoreDialog({ onClose, onRestored }: { onClose: () => void; onRestored: (path: string) => void }) {
  const { t, language } = useI18n();
  const [preview, setPreview] = useState<RestorePreview | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const guard = async (work: () => Promise<void>) => {
    setBusy(true);
    setError(null);
    try {
      await work();
    } catch (reason) {
      setError(describeError(t, reason));
    } finally {
      setBusy(false);
    }
  };

  const choose = () =>
    guard(async () => {
      const zip = await pickZip();
      if (zip) setPreview(await projectsIpc.restorePreview(zip));
    });

  const restore = () =>
    guard(async () => {
      if (!preview) return;
      const destination = await pickFolder();
      if (!destination) return;
      onRestored(await projectsIpc.restore(preview.zip, destination));
    });

  const blocked = !preview || preview.problems.length > 0;

  return (
    <Dialog
      title={t("zip.restoreTitle")}
      onClose={onClose}
      busy={busy}
      footer={
        <>
          <Button variant="ghost" onClick={onClose} disabled={busy}>
            {t("common.cancel")}
          </Button>
          <Button onClick={choose} disabled={busy}>
            {preview ? t("zip.chooseOther") : t("zip.choose")}
          </Button>
          <Button variant="primary" onClick={restore} disabled={busy || blocked}>
            {t("zip.restore")}
          </Button>
        </>
      }
    >
      <div className="grid gap-3">
        <p className="text-[12px] leading-relaxed text-ink-muted">{t("zip.restoreIntro")}</p>
        {preview ? (
          <>
            <div className="rounded-lg border border-line p-3 text-[12px]">
              <div className="selectable truncate font-mono text-ink" title={preview.zip}>
                {preview.zip}
              </div>
              <div className="mt-1 text-ink-muted">
                {t("zip.restoreSummary", {
                  folder: preview.folder_name,
                  files: formatNumber(preview.files, language),
                  size: formatBytes(preview.bytes, language),
                })}
              </div>
              {preview.inner_folder ? <div className="mt-1 text-[12px] text-ink-muted">{t("zip.innerFolder", { name: preview.inner_folder })}</div> : null}
              {preview.top_level.length > 0 ? <div className="mt-1 truncate font-mono text-[11.5px] text-ink-faint">{preview.top_level.slice(0, 8).join("  ")}</div> : null}
            </div>
            {preview.problems.length > 0 ? (
              <Notice tone="bad">
                <span className="font-medium">{t("zip.unsafe")}</span>
                <ul className="mt-1 max-h-[180px] overflow-y-auto font-mono text-[11.5px]">
                  {preview.problems.slice(0, 50).map((p, index) => (
                    <li key={index}>
                      {t(problemKey(p.code))}: {p.entry}
                    </li>
                  ))}
                </ul>
              </Notice>
            ) : (
              <Notice tone="ok">{t("zip.safe")}</Notice>
            )}
          </>
        ) : null}
        {error ? <Notice tone="bad">{error}</Notice> : null}
      </div>
    </Dialog>
  );
}
