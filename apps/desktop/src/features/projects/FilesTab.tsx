import { Archive, Paperclip } from "lucide-react";
import { useState } from "react";
import { Panel, SectionTitle } from "../../components/Panel";
import { Button, Notice } from "../../components/ui";
import { useI18n } from "../../i18n";
import { describeError } from "../../lib/errors";
import { formatBytes, formatNumber, parentOf } from "../../lib/format";
import { pickFiles, pickSaveZip, projectsIpc, type Attached, type BackupDone, type BackupPreview, type ListedProject, type ProjectLanguage } from "../../lib/workspaceIpc";

/** Attachments copied into the project, and ZIP backups of the whole folder. */
export function FilesTab({ project, language }: { project: ListedProject; language: ProjectLanguage }) {
  const { t, language: ui } = useI18n();
  const [attached, setAttached] = useState<Attached[] | null>(null);
  const [preview, setPreview] = useState<BackupPreview | null>(null);
  const [done, setDone] = useState<BackupDone | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  // Files that look like they hold a credential stay out of the ZIP unless the person keeps them.
  const [skipSecrets, setSkipSecrets] = useState(true);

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

  const attach = () =>
    guard(async () => {
      const files = await pickFiles();
      if (files.length === 0) return;
      setAttached(await projectsIpc.attach(project.path, language, files));
    });

  const review = () =>
    guard(async () => {
      setDone(null);
      setSkipSecrets(true);
      setPreview(await projectsIpc.backupPreview(project.path));
    });

  const write = () =>
    guard(async () => {
      if (!preview) return;
      const destination = await pickSaveZip(`${parentOf(project.path)}/${preview.suggested_name}`);
      if (!destination) return;
      const leaveOut = skipSecrets ? preview.secrets.map((hit) => hit.path) : [];
      setDone(await projectsIpc.backupCreate(project.path, destination, preview.token, leaveOut));
      setPreview(null);
    });

  return (
    <div className="grid gap-5">
      {error ? <Notice tone="bad">{error}</Notice> : null}
      <Panel className="p-5">
        <SectionTitle>{t("files.attachTitle")}</SectionTitle>
        <p className="text-[12px] leading-relaxed text-ink-muted">{t("files.attachIntro")}</p>
        <div className="mt-3">
          <Button onClick={attach} disabled={busy}>
            <Paperclip aria-hidden className="size-3.5" />
            {t("files.attach")}
          </Button>
        </div>
        {attached ? (
          <div className="mt-3">
            <Notice tone="ok">
              {t("files.attached", { count: attached.length })}
              <ul className="mt-1 font-mono text-[11.5px]">
                {attached.map((a) => (
                  <li key={a.path}>
                    {a.path} · {formatBytes(a.bytes, ui)}
                  </li>
                ))}
              </ul>
            </Notice>
          </div>
        ) : null}
      </Panel>

      <Panel className="p-5">
        <SectionTitle>{t("zip.backupTitle")}</SectionTitle>
        <p className="text-[12px] leading-relaxed text-ink-muted">{t("zip.backupIntro")}</p>
        <div className="mt-3 flex gap-2">
          <Button onClick={review} disabled={busy}>
            <Archive aria-hidden className="size-3.5" />
            {preview ? t("zip.reviewAgain") : t("zip.review")}
          </Button>
          {preview ? (
            <Button variant="primary" onClick={write} disabled={busy}>
              {t("zip.save")}
            </Button>
          ) : null}
        </div>
        {preview ? (
          <div className="mt-4 grid gap-3">
            <dl className="grid grid-cols-3 gap-3 text-[12px]">
              <div className="rounded-lg border border-line p-3">
                <dt className="text-ink-faint">{t("zip.files")}</dt>
                <dd className="mt-0.5 font-mono text-[14px] text-ink">{formatNumber(preview.files, ui)}</dd>
              </div>
              <div className="rounded-lg border border-line p-3">
                <dt className="text-ink-faint">{t("zip.folders")}</dt>
                <dd className="mt-0.5 font-mono text-[14px] text-ink">{formatNumber(preview.folders, ui)}</dd>
              </div>
              <div className="rounded-lg border border-line p-3">
                <dt className="text-ink-faint">{t("zip.size")}</dt>
                <dd className="mt-0.5 font-mono text-[14px] text-ink">{formatBytes(preview.bytes, ui)}</dd>
              </div>
            </dl>
            {preview.excluded_count > 0 ? (
              <details>
                <summary className="cursor-default text-[12px] text-ink-muted">{t("zip.excluded", { count: preview.excluded_count })}</summary>
                <ul className="selectable mt-1.5 max-h-[200px] overflow-y-auto rounded-lg border border-line bg-canvas p-2.5 font-mono text-[11.5px] text-ink-faint">
                  {preview.excluded.map((path) => (
                    <li key={path}>{path}</li>
                  ))}
                  {preview.excluded.length < preview.excluded_count ? <li>…</li> : null}
                </ul>
                <p className="mt-1.5 text-[11.5px] text-ink-faint">{t("zip.excludedHint")}</p>
              </details>
            ) : null}
            {preview.links.length > 0 ? <Notice tone="warn">{t("zip.links", { count: preview.links.length, list: preview.links.slice(0, 5).join(", ") })}</Notice> : null}
            {preview.secrets.length > 0 ? (
              <Notice tone="warn">
                <p>{t("zip.secrets", { count: preview.secrets.length })}</p>
                <ul className="mt-1.5 space-y-0.5 font-mono text-[11.5px]">
                  {preview.secrets.map((hit) => (
                    <li key={hit.path}>{t("zip.secretAt", { path: hit.path, line: hit.line })}</li>
                  ))}
                </ul>
                <label className="mt-2 flex items-center gap-2 text-[12px]">
                  <input type="checkbox" checked={skipSecrets} onChange={(e) => setSkipSecrets(e.target.checked)} className="accent-[var(--accent)]" />
                  {t("zip.skipSecrets")}
                </label>
              </Notice>
            ) : null}
            {preview.secrets_partial ? <p className="text-[11.5px] text-ink-faint">{t("zip.secretsPartial")}</p> : null}
          </div>
        ) : null}
        {done ? (
          <div className="mt-3">
            <Notice tone="ok">
              {t("zip.done", { files: formatNumber(done.files, ui), size: formatBytes(done.bytes, ui) })}
              <span className="mt-1 block font-mono text-[11.5px]">{done.path}</span>
            </Notice>
          </div>
        ) : null}
      </Panel>
    </div>
  );
}
