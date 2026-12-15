import { FolderOpen, Star } from "lucide-react";
import { useCallback, useEffect, useMemo, useState } from "react";
import { Badge, Button, Dialog, Notice } from "../../components/ui";
import { LANGUAGE_NAMES, LANGUAGES, useI18n, type Language, type LanguagePreference, type MessageKey } from "../../i18n";
import { AGENT_NAMES } from "../../lib/agents";
import { describeError } from "../../lib/errors";
import { pickFolder } from "../../lib/ipc";
import { isEmpty, migrationIpc, type Imported, type LeftKind, type V1Found, type V1Project } from "../../lib/migrationIpc";

const LEFT_TEXT: Record<LeftKind, MessageKey> = {
  usage_cache: "mig.left.usage_cache",
  rtk_switches: "mig.left.rtk_switches",
  project_checks: "mig.left.project_checks",
  other_options: "mig.left.other_options",
};

/** What the person chose to bring besides projects. */
export interface ImportChoices {
  parent: string | null;
  language: LanguagePreference | null;
}

function folderName(path: string): string {
  const parts = path.split(/[\\/]/).filter(Boolean);
  return parts[parts.length - 1] ?? path;
}

function asLanguage(value: string | null): LanguagePreference | null {
  if (value === "auto") return "auto";
  return LANGUAGES.includes(value as Language) ? (value as Language) : null;
}

/**
 * Shows what version 1 left on this computer and imports only what is
 * ticked. Folders that no longer exist are listed but cannot be ticked.
 */
export function ImportDialog({
  onClose,
  onApplied,
  onShowProjects,
  hasParent,
  hasLanguage,
  api = migrationIpc,
  pick = pickFolder,
}: {
  onClose: () => void;
  /** After a successful import: the app saves these choices. */
  onApplied: (choices: ImportChoices) => void;
  onShowProjects?: () => void;
  /** The new app already has a folder for new projects. */
  hasParent: boolean;
  /** The person already picked a language in the new app. */
  hasLanguage: boolean;
  api?: typeof migrationIpc;
  pick?: () => Promise<string | null>;
}) {
  const { t } = useI18n();
  const [dir, setDir] = useState<string | null>(null);
  const [found, setFound] = useState<V1Found | null>(null);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [profiles, setProfiles] = useState(true);
  const [takeParent, setTakeParent] = useState(false);
  const [takeLanguage, setTakeLanguage] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [done, setDone] = useState<{ result: Imported; choices: ImportChoices } | null>(null);

  const scan = useCallback(
    async (folder: string | null) => {
      setBusy(true);
      setError(null);
      try {
        const value = await api.scan(folder);
        setDir(folder);
        setFound(value);
        setSelected(new Set(value.projects.filter((p) => p.exists).map((p) => p.path)));
        setTakeParent(Boolean(value.parent) && !hasParent);
        setTakeLanguage(asLanguage(value.language) !== null && !hasLanguage);
      } catch (reason) {
        setError(describeError(t, reason));
      } finally {
        setBusy(false);
      }
    },
    [api, hasParent, hasLanguage, t],
  );

  useEffect(() => {
    void scan(null);
  }, [scan]);

  const chooseFolder = async () => {
    const folder = await pick().catch(() => null);
    if (folder) await scan(folder);
  };

  const language = asLanguage(found?.language ?? null);
  const withProfile = useMemo(() => found?.projects.some((p) => p.exists && p.profile.agent) ?? false, [found]);
  const chosenParent = takeParent && found?.parent ? found.parent : null;
  const chosenLanguage = takeLanguage ? language : null;
  const canImport = selected.size > 0 || chosenParent !== null || chosenLanguage !== null;

  const run = async () => {
    setBusy(true);
    setError(null);
    try {
      const result = await api.apply(dir, [...selected], profiles);
      const choices = { parent: chosenParent, language: chosenLanguage };
      onApplied(choices);
      setDone({ result, choices });
    } catch (reason) {
      setError(describeError(t, reason));
    } finally {
      setBusy(false);
    }
  };

  const toggle = (path: string) =>
    setSelected((current) => {
      const next = new Set(current);
      if (next.has(path)) next.delete(path);
      else next.add(path);
      return next;
    });

  const profileText = (project: V1Project) => {
    const { agent, model, effort, mode } = project.profile;
    if (!agent) return null;
    return [AGENT_NAMES[agent], model, mode ? t(mode === "plan" ? "term.modePlan" : "term.modeWork") : null, effort ? `${t("term.effort")}: ${effort}` : null]
      .filter(Boolean)
      .join(" · ");
  };

  const footer = done ? (
    <>
      {onShowProjects && done.result.added + done.result.already_listed > 0 ? (
        <Button onClick={onShowProjects}>{t("mig.showProjects")}</Button>
      ) : null}
      <Button variant="primary" onClick={onClose}>
        {t("common.close")}
      </Button>
    </>
  ) : (
    <>
      <Button onClick={onClose} disabled={busy}>
        {t("common.cancel")}
      </Button>
      <Button variant="primary" onClick={() => void run()} disabled={busy || !found || !canImport}>
        {t("mig.import")}
      </Button>
    </>
  );

  return (
    <Dialog title={t("mig.title")} onClose={onClose} busy={busy} width="max-w-[680px]" footer={footer}>
      {done ? (
        <Done result={done.result} choices={done.choices} />
      ) : (
        <div className="space-y-4 text-[12px]">
          <p className="leading-relaxed text-ink-muted">{t("mig.intro")}</p>
          {error ? <Notice tone="bad">{error}</Notice> : null}
          {!found && busy ? <p className="text-ink-faint">{t("mig.searching")}</p> : null}
          {found && isEmpty(found) ? (
            <Notice
              action={
                <Button onClick={() => void chooseFolder()} disabled={busy}>
                  <FolderOpen aria-hidden className="size-3.5" /> {t("mig.pickFolder")}
                </Button>
              }
            >
              {dir ? t("mig.nothingThere", { path: dir }) : t("mig.nothing")}
            </Notice>
          ) : null}
          {found && !isEmpty(found) ? (
            <>
              <section aria-label={t("mig.projects")}>
                <h3 className="mb-1.5 text-[10.5px] font-semibold uppercase tracking-[0.08em] text-ink-faint">{t("mig.projects")}</h3>
                {found.projects.length === 0 ? (
                  <p className="text-ink-faint">{t("mig.noProjects")}</p>
                ) : (
                  <ul className="max-h-[260px] divide-y divide-line overflow-y-auto rounded-lg border border-line">
                    {found.projects.map((project) => {
                      const detail = profileText(project);
                      return (
                        <li key={project.path}>
                          <label className={`flex items-start gap-2.5 px-3 py-2 ${project.exists ? "" : "opacity-60"}`}>
                            <input
                              type="checkbox"
                              className="mt-0.5"
                              checked={selected.has(project.path)}
                              disabled={!project.exists || busy}
                              onChange={() => toggle(project.path)}
                            />
                            <span className="min-w-0 flex-1">
                              <span className="flex items-center gap-1.5 text-ink">
                                {folderName(project.path)}
                                {project.favorite ? (
                                  <Badge tone="accent">
                                    <span className="inline-flex items-center gap-1">
                                      <Star aria-hidden className="size-3" />
                                      {t("mig.favorite")}
                                    </span>
                                  </Badge>
                                ) : null}
                              </span>
                              <span className="block truncate font-mono text-[11px] text-ink-faint">{project.path}</span>
                              {project.exists ? (
                                detail ? <span className="block text-[11px] text-ink-muted">{detail}</span> : null
                              ) : (
                                <span className="block text-[11px] text-ink-muted">{t("mig.missing")}</span>
                              )}
                            </span>
                          </label>
                        </li>
                      );
                    })}
                  </ul>
                )}
                {withProfile ? (
                  <label className="mt-2 flex items-center gap-2 text-ink">
                    <input type="checkbox" checked={profiles} disabled={busy} onChange={(e) => setProfiles(e.target.checked)} />
                    {t("mig.withProfiles")}
                  </label>
                ) : null}
              </section>

              {found.parent || language ? (
                <section className="space-y-1.5" aria-label={t("mig.settings")}>
                  <h3 className="text-[10.5px] font-semibold uppercase tracking-[0.08em] text-ink-faint">{t("mig.settings")}</h3>
                  {found.parent ? (
                    <label className="flex items-center gap-2 text-ink">
                      <input type="checkbox" checked={takeParent} disabled={busy} onChange={(e) => setTakeParent(e.target.checked)} />
                      <span className="min-w-0">
                        {t("mig.parent")} <span className="font-mono text-[11px] text-ink-muted">{found.parent}</span>
                      </span>
                    </label>
                  ) : null}
                  {language ? (
                    <label className="flex items-center gap-2 text-ink">
                      <input type="checkbox" checked={takeLanguage} disabled={busy} onChange={(e) => setTakeLanguage(e.target.checked)} />
                      {t("mig.language", { name: language === "auto" ? t("language.auto") : LANGUAGE_NAMES[language] })}
                    </label>
                  ) : null}
                </section>
              ) : null}

              {found.left_out.length ? (
                <details className="text-ink-muted">
                  <summary className="cursor-default text-ink">{t("mig.leftOut")}</summary>
                  <ul className="mt-1.5 list-disc space-y-1 pl-5 leading-relaxed">
                    {found.left_out.map((item) => (
                      <li key={item.what}>{t(LEFT_TEXT[item.what], { count: item.count })}</li>
                    ))}
                  </ul>
                </details>
              ) : null}

              <div className="space-y-1 text-[11px] text-ink-faint">
                <p>{t("mig.privacy")}</p>
                <p>
                  {t("mig.readFrom")} <span className="font-mono">{found.sources.join(" · ")}</span>{" "}
                  <button type="button" className="text-accent hover:underline" onClick={() => void chooseFolder()} disabled={busy}>
                    {t("mig.otherFolder")}
                  </button>
                </p>
              </div>
            </>
          ) : null}
        </div>
      )}
    </Dialog>
  );
}

function Done({ result, choices }: { result: Imported; choices: ImportChoices }) {
  const { t } = useI18n();
  const lines = [
    result.added ? t("mig.doneAdded", { count: result.added }) : null,
    result.already_listed ? t("mig.doneListed", { count: result.already_listed }) : null,
    result.favorites ? t("mig.doneFavorites", { count: result.favorites }) : null,
    result.profiles ? t("mig.doneProfiles", { count: result.profiles }) : null,
    choices.parent ? t("mig.doneParent", { path: choices.parent }) : null,
    choices.language ? t("mig.doneLanguage", { name: choices.language === "auto" ? t("language.auto") : LANGUAGE_NAMES[choices.language] }) : null,
  ].filter((line): line is string => Boolean(line));
  return (
    <div className="space-y-3 text-[12px]">
      <Notice tone="ok">
        <p className="font-medium">{t("mig.done")}</p>
        <ul className="mt-1 list-disc pl-5">
          {lines.map((line) => (
            <li key={line}>{line}</li>
          ))}
        </ul>
      </Notice>
      {result.over_limit ? <Notice tone="warn">{t("mig.doneOverLimit", { count: result.over_limit })}</Notice> : null}
      {result.missing ? <Notice tone="warn">{t("mig.doneMissing", { count: result.missing })}</Notice> : null}
      <p className="text-ink-faint">{t("mig.doneUntouched")}</p>
    </div>
  );
}
