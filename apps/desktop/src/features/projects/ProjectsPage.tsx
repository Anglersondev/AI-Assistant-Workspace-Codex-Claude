import { ArchiveRestore, FolderOpen, FolderPlus, FolderSearch, Pencil, Search, Star, Trash2 } from "lucide-react";
import { lazy, Suspense, useCallback, useEffect, useMemo, useState } from "react";
import { Button, Empty, IconButton, inputClass, Notice, Tabs } from "../../components/ui";
import { useI18n } from "../../i18n";
import { describeError } from "../../lib/errors";
import { relativeTime } from "../../lib/format";
import { pickFolder } from "../../lib/ipc";
import { projectsIpc, type ListedProject } from "../../lib/workspaceIpc";
import type { Launch } from "../terminal/launch";
import { filterProjects, projectLanguage } from "./projectView";

const OverviewTab = lazy(() => import("./OverviewTab").then((m) => ({ default: m.OverviewTab })));
const ContextTab = lazy(() => import("./ContextTab").then((m) => ({ default: m.ContextTab })));
const ProgressTab = lazy(() => import("./ProgressTab").then((m) => ({ default: m.ProgressTab })));
const GitTab = lazy(() => import("./GitTab").then((m) => ({ default: m.GitTab })));
const FilesTab = lazy(() => import("./FilesTab").then((m) => ({ default: m.FilesTab })));
const NewProjectDialog = lazy(() => import("./NewProjectDialog").then((m) => ({ default: m.NewProjectDialog })));
const RestoreDialog = lazy(() => import("./RestoreDialog").then((m) => ({ default: m.RestoreDialog })));

type Tab = "overview" | "context" | "progress" | "git" | "files";

export interface ProjectsApi {
  list: typeof projectsIpc.list;
  open: typeof projectsIpc.open;
  favorite: typeof projectsIpc.favorite;
  rename: typeof projectsIpc.rename;
  forget: typeof projectsIpc.forget;
  reveal: typeof projectsIpc.reveal;
}

/**
 * The project list (favourites and recents) and the chosen project's
 * screens. Projects are folders on disk; forgetting one only removes it
 * from the list.
 */
export function ProjectsPage({
  launch,
  focus = null,
  onFocusHandled,
  api = projectsIpc,
}: {
  launch: Launch;
  /** A project to select when the page opens (from the Overview). */
  focus?: string | null;
  onFocusHandled?: () => void;
  api?: ProjectsApi;
}) {
  const { t, language } = useI18n();
  const [projects, setProjects] = useState<ListedProject[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const [selected, setSelected] = useState<string | null>(focus);
  const [tab, setTab] = useState<Tab>("overview");
  const [dialog, setDialog] = useState<"new" | "restore" | null>(null);
  const [renaming, setRenaming] = useState<string | null>(null);
  const [confirmForget, setConfirmForget] = useState(false);
  const [revision, setRevision] = useState(0);

  const reload = useCallback(
    () =>
      api.list().then(
        (list) => {
          setProjects(list);
          setError(null);
          return list;
        },
        (reason) => {
          setProjects([]);
          setError(describeError(t, reason));
          return [] as ListedProject[];
        },
      ),
    [api, t],
  );

  useEffect(() => {
    void reload().then((list) => {
      setSelected((current) => current ?? list[0]?.path ?? null);
    });
  }, [reload]);

  useEffect(() => {
    if (!focus) return;
    setSelected(focus);
    setTab("overview");
    onFocusHandled?.();
  }, [focus, onFocusHandled]);

  const groups = useMemo(() => filterProjects(projects ?? [], query), [projects, query]);
  const project = projects?.find((p) => p.path === selected) ?? null;
  const fileLanguage = projectLanguage(project, language);

  const run = async (work: () => Promise<unknown>) => {
    try {
      await work();
      setError(null);
    } catch (reason) {
      setError(describeError(t, reason));
    }
  };

  const openFolder = () =>
    run(async () => {
      const folder = await pickFolder();
      if (!folder) return;
      const entry = await api.open(folder);
      await reload();
      setSelected(entry.path);
      setTab("overview");
    });

  const select = (path: string) => {
    setSelected(path);
    setConfirmForget(false);
    setRenaming(null);
  };

  // The list is read again first, so a remounted tab starts from the
  // project as it is now (its saved profile included), not from the old copy.
  const changed = useCallback(
    (options?: { remount?: boolean }) => {
      void reload().then(() => {
        if (options?.remount !== false) setRevision((n) => n + 1);
      });
    },
    [reload],
  );

  const added = async (path: string) => {
    setDialog(null);
    const list = await reload();
    const entry = list.find((p) => p.path === path);
    setSelected(entry?.path ?? path);
    setTab("overview");
  };

  const row = (p: ListedProject) => (
    <li key={p.path}>
      <div
        className={`group flex items-center gap-1 rounded-lg pr-1 ${p.path === selected ? "bg-accent-soft" : "hover:bg-canvas"}`}
      >
        <button type="button" onClick={() => select(p.path)} aria-current={p.path === selected} className="flex min-w-0 flex-1 flex-col items-start px-2.5 py-1.5 text-left">
          <span className={`w-full truncate text-[12.5px] font-medium ${p.exists ? "text-ink" : "text-ink-faint line-through"}`}>{p.name}</span>
          <span className="w-full truncate text-[11px] text-ink-faint">
            {p.exists ? relativeTime(p.last_opened, language) : t("proj.missingShort")}
          </span>
        </button>
        <IconButton
          label={p.favorite ? t("proj.unfavorite") : t("proj.favorite")}
          onClick={() => run(async () => {
            await api.favorite(p.path, !p.favorite);
            await reload();
          })}
          className={p.favorite ? "text-warn" : "opacity-0 group-hover:opacity-100 focus:opacity-100"}
        >
          <Star aria-hidden className="size-3.5" fill={p.favorite ? "currentColor" : "none"} />
        </IconButton>
      </div>
    </li>
  );

  return (
    <div className="mx-auto flex h-full max-w-[1280px] min-h-0 gap-6">
      <aside className="flex w-[264px] shrink-0 flex-col">
        <div className="flex items-center justify-between">
          <h1 className="text-[22px] font-semibold tracking-tight text-ink">{t("nav.projects")}</h1>
        </div>
        <div className="mt-4 grid grid-cols-3 gap-1.5">
          <Button variant="primary" onClick={() => setDialog("new")} className="px-2" title={t("proj.new")}>
            <FolderPlus aria-hidden className="size-3.5" />
            <span className="truncate">{t("proj.newShort")}</span>
          </Button>
          <Button onClick={openFolder} className="px-2" title={t("proj.open")}>
            <FolderOpen aria-hidden className="size-3.5" />
            <span className="truncate">{t("proj.openShort")}</span>
          </Button>
          <Button onClick={() => setDialog("restore")} className="px-2" title={t("zip.restoreTitle")}>
            <ArchiveRestore aria-hidden className="size-3.5" />
            <span className="truncate">{t("proj.restoreShort")}</span>
          </Button>
        </div>
        <label className="relative mt-3 block">
          <span className="sr-only">{t("proj.search")}</span>
          <Search aria-hidden className="pointer-events-none absolute left-2.5 top-2 size-3.5 text-ink-faint" />
          <input value={query} onChange={(e) => setQuery(e.target.value)} placeholder={t("proj.search")} className={`${inputClass} pl-8`} />
        </label>
        <nav aria-label={t("nav.projects")} className="mt-3 min-h-0 flex-1 overflow-y-auto">
          {projects === null ? null : projects.length === 0 ? (
            <p className="px-2.5 py-3 text-[12px] leading-relaxed text-ink-faint">{t("proj.emptyList")}</p>
          ) : (
            <>
              {groups.favorites.length > 0 ? (
                <>
                  <h2 className="px-2.5 pb-1 pt-2 text-[10.5px] font-semibold uppercase tracking-[0.08em] text-ink-faint">{t("proj.favorites")}</h2>
                  <ul>{groups.favorites.map(row)}</ul>
                </>
              ) : null}
              {groups.recents.length > 0 ? (
                <>
                  <h2 className="px-2.5 pb-1 pt-3 text-[10.5px] font-semibold uppercase tracking-[0.08em] text-ink-faint">{t("proj.recents")}</h2>
                  <ul>{groups.recents.map(row)}</ul>
                </>
              ) : null}
              {groups.favorites.length + groups.recents.length === 0 ? <p className="px-2.5 py-3 text-[12px] text-ink-faint">{t("proj.noMatch")}</p> : null}
            </>
          )}
        </nav>
      </aside>

      <section className="flex min-w-0 flex-1 flex-col">
        {error ? (
          <div className="mb-3">
            <Notice tone="bad">{error}</Notice>
          </div>
        ) : null}
        {!project ? (
          projects === null ? null : (
            <Empty
              icon={<FolderSearch className="size-8" strokeWidth={1.5} />}
              title={t("proj.noneTitle")}
              body={t("proj.noneBody")}
              action={
                <div className="flex gap-2">
                  <Button variant="primary" onClick={() => setDialog("new")}>
                    {t("proj.new")}
                  </Button>
                  <Button onClick={openFolder}>{t("proj.open")}</Button>
                </div>
              }
            />
          )
        ) : (
          <>
            <header className="flex items-start gap-3">
              <div className="min-w-0 flex-1">
                {renaming !== null ? (
                  <form
                    className="flex items-center gap-2"
                    onSubmit={(event) => {
                      event.preventDefault();
                      void run(async () => {
                        await api.rename(project.path, renaming);
                        setRenaming(null);
                        await reload();
                      });
                    }}
                  >
                    <input autoFocus aria-label={t("proj.rename")} value={renaming} maxLength={120} onChange={(e) => setRenaming(e.target.value)} className={`${inputClass} max-w-[360px] text-[14px]`} />
                    <Button type="submit" variant="primary" disabled={!renaming.trim()}>
                      {t("common.save")}
                    </Button>
                    <Button variant="ghost" onClick={() => setRenaming(null)}>
                      {t("common.cancel")}
                    </Button>
                  </form>
                ) : (
                  <div className="flex items-center gap-1.5">
                    <h2 className="truncate text-[20px] font-semibold tracking-tight text-ink">{project.name}</h2>
                    <IconButton label={t("proj.rename")} onClick={() => setRenaming(project.name)}>
                      <Pencil aria-hidden className="size-3.5" />
                    </IconButton>
                  </div>
                )}
                <p className="selectable mt-0.5 truncate font-mono text-[11.5px] text-ink-faint" title={project.path}>
                  {project.path}
                </p>
                <p className="mt-0.5 text-[11px] text-ink-faint">{t("proj.renameHint")}</p>
              </div>
              <div className="flex shrink-0 items-center gap-1.5">
                <Button onClick={() => run(() => api.reveal(project.path))} disabled={!project.exists}>
                  <FolderOpen aria-hidden className="size-3.5" />
                  {t("proj.reveal")}
                </Button>
                {confirmForget ? (
                  <>
                    <Button
                      variant="danger"
                      onClick={() =>
                        run(async () => {
                          await api.forget(project.path);
                          setConfirmForget(false);
                          const list = await reload();
                          setSelected(list[0]?.path ?? null);
                        })
                      }
                    >
                      {t("proj.forgetConfirm")}
                    </Button>
                    <Button variant="ghost" onClick={() => setConfirmForget(false)}>
                      {t("common.cancel")}
                    </Button>
                  </>
                ) : (
                  <IconButton label={t("proj.forget")} onClick={() => setConfirmForget(true)}>
                    <Trash2 aria-hidden className="size-3.5" />
                  </IconButton>
                )}
              </div>
            </header>
            {confirmForget ? (
              <div className="mt-3">
                <Notice tone="warn">{t("proj.forgetHint")}</Notice>
              </div>
            ) : null}
            {!project.exists ? (
              <div className="mt-4">
                <Notice tone="warn">{t("proj.missing")}</Notice>
              </div>
            ) : (
              <>
                <div className="mt-4">
                  <Tabs
                    label={t("proj.sections")}
                    value={tab}
                    onChange={setTab}
                    options={[
                      ["overview", t("proj.tabOverview")],
                      ["context", t("proj.tabContext")],
                      ["progress", t("proj.tabProgress")],
                      ["git", t("proj.tabGit")],
                      ["files", t("proj.tabFiles")],
                    ]}
                  />
                </div>
                <div className="mt-4 min-h-0 flex-1 pb-6">
                  <Suspense fallback={null}>
                    {tab === "overview" ? (
                      <OverviewTab key={`${project.path}:${revision}`} project={project} language={fileLanguage} launch={launch} onChanged={changed} />
                    ) : tab === "context" ? (
                      <ContextTab key={`${project.path}:${revision}`} project={project} language={fileLanguage} onChanged={changed} />
                    ) : tab === "progress" ? (
                      <ProgressTab key={`${project.path}:${revision}`} project={project} language={fileLanguage} launch={launch} />
                    ) : tab === "git" ? (
                      <GitTab key={project.path} project={project} />
                    ) : (
                      <FilesTab key={project.path} project={project} language={fileLanguage} />
                    )}
                  </Suspense>
                </div>
              </>
            )}
          </>
        )}
      </section>

      <Suspense fallback={null}>
        {dialog === "new" ? <NewProjectDialog onClose={() => setDialog(null)} onCreated={added} /> : null}
        {dialog === "restore" ? <RestoreDialog onClose={() => setDialog(null)} onRestored={(path) => void api.open(path).then((e) => added(e.path), (reason) => setError(describeError(t, reason)))} /> : null}
      </Suspense>
    </div>
  );
}
