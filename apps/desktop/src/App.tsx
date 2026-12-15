import { lazy, Suspense, useCallback, useEffect, useMemo, useState } from "react";
import { appShortcut, type PageId } from "./app/navigation";
import { Sidebar } from "./components/Sidebar";
import { Toolbar } from "./components/Toolbar";
import { Overview } from "./features/dashboard/Overview";
import { launchSession, type Launch } from "./features/terminal/launch";
import type { LiveSession } from "./features/terminal/sessions";
import { TerminalPage } from "./features/terminal/TerminalPage";
import { I18nProvider, resolveLanguage, useI18n, type LanguagePreference } from "./i18n";
import { Button, Notice } from "./components/ui";
import { ipc, type Probe } from "./lib/ipc";
import { migrationIpc } from "./lib/migrationIpc";
import {
  hideV1Notice,
  languageChosen,
  loadAccent,
  loadLanguage,
  loadProjectParent,
  loadSidebar,
  loadTheme,
  resetInterfacePrefs,
  resolvedTheme,
  saveAccent,
  saveLanguage,
  saveProjectParent,
  saveSidebar,
  saveTheme,
  v1NoticeShown,
  type AccentPreference,
  type ThemePreference,
} from "./lib/preferences";

/** RTK and TokenEconomizer screens load when first opened, keeping start-up light. */
const IntegrationsPage = lazy(() => import("./features/integrations/IntegrationsPage").then((m) => ({ default: m.IntegrationsPage })));

const ProjectsPage = lazy(() => import("./features/projects/ProjectsPage").then((m) => ({ default: m.ProjectsPage })));
const WorktreesPage = lazy(() => import("./features/worktrees/WorktreesPage").then((m) => ({ default: m.WorktreesPage })));
const LibraryPage = lazy(() => import("./features/library/LibraryPage").then((m) => ({ default: m.LibraryPage })));

const SettingsPage = lazy(() => import("./features/settings/SettingsPage").then((m) => ({ default: m.SettingsPage })));
/** The palette's list and search load the first time it opens. */
const AppPalette = lazy(() => import("./app/AppPalette").then((m) => ({ default: m.AppPalette })));
const ImportDialog = lazy(() => import("./features/migration/ImportDialog").then((m) => ({ default: m.ImportDialog })));
const InstructionsPage = lazy(() => import("./features/instructions/InstructionsPage").then((m) => ({ default: m.InstructionsPage })));
const DiagnosticsPage = lazy(() => import("./features/diagnostics/DiagnosticsPage").then((m) => ({ default: m.DiagnosticsPage })));

function systemPrefersDark(): boolean {
  return typeof window !== "undefined" && typeof window.matchMedia === "function" && window.matchMedia("(prefers-color-scheme: dark)").matches;
}

export function App({ check }: { check?: () => Promise<Probe[]> }) {
  const [page, setPage] = useState<PageId>("overview");
  const [theme, setTheme] = useState<ThemePreference>(loadTheme);
  const [accent, setAccent] = useState<AccentPreference>(loadAccent);
  const [sidebar, setSidebar] = useState<boolean>(loadSidebar);
  // Focus mode: only the terminals, no sidebar, bar or form. Not remembered,
  // so the app always opens with its navigation visible.
  const [focus, setFocus] = useState(false);
  const [languagePreference, setLanguagePreference] = useState<LanguagePreference>(loadLanguage);
  const [version, setVersion] = useState<string | null>(null);
  const [dataDir, setDataDir] = useState<string | null>(null);
  const [palette, setPalette] = useState(false);
  // Version 1's data: offered once on the Overview, and always in Settings.
  const [v1Offer, setV1Offer] = useState(false);
  const [importing, setImporting] = useState(false);
  // Bumped after an import so the Overview lists the new projects.
  const [projectsVersion, setProjectsVersion] = useState(0);
  // Sessions live here so they keep running while another page is shown.
  const [sessions, setSessions] = useState<LiveSession[]>([]);
  // A project to select when the Projects page opens (from the Overview).
  const [projectFocus, setProjectFocus] = useState<string | null>(null);
  // The operating system's languages, read by the backend. WebViews do not
  // always report them (WebKitGTK uses its own list), so they come first.
  const [systemLocales, setSystemLocales] = useState<string[]>([]);
  const language = useMemo(() => {
    const browser = typeof navigator === "undefined" ? [] : [...(navigator.languages ?? [navigator.language])];
    return resolveLanguage(languagePreference, [...systemLocales, ...browser]);
  }, [languagePreference, systemLocales]);

  useEffect(() => {
    const apply = () => {
      document.documentElement.dataset.theme = resolvedTheme(theme, systemPrefersDark());
    };
    apply();
    if (theme !== "system" || typeof window.matchMedia !== "function") return;
    const query = window.matchMedia("(prefers-color-scheme: dark)");
    query.addEventListener("change", apply);
    return () => query.removeEventListener("change", apply);
  }, [theme]);

  useEffect(() => {
    if (accent === "default") delete document.documentElement.dataset.accent;
    else document.documentElement.dataset.accent = accent;
  }, [accent]);

  useEffect(() => {
    document.documentElement.lang = language;
  }, [language]);

  useEffect(() => {
    ipc.appInfo().then(
      (info) => {
        setVersion(info.version);
        setDataDir(info.data_dir);
        setSystemLocales(info.locales);
      },
      () => setVersion(null),
    );
  }, []);

  /**
   * Opens a session from any page. Inside the app it joins the others and
   * the Terminal page is shown; in the system terminal it runs there.
   */
  const launch = useCallback<Launch>(
    (request) =>
      launchSession(request, (session) => {
        setSessions((list) => [...list, session]);
        setFocus(false);
        setPage("terminal");
      }),
    [],
  );
  const openProject = useCallback((path: string) => {
    setProjectFocus(path);
    setPage("projects");
  }, []);
  const focusHandled = useCallback(() => setProjectFocus(null), []);

  const changeSidebar = useCallback((shown: boolean) => {
    setSidebar(shown);
    saveSidebar(shown);
  }, []);
  const toggleFocus = useCallback(() => {
    setFocus((on) => {
      if (!on) setPage("terminal");
      return !on;
    });
  }, []);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const shortcut = appShortcut(event);
      if (!shortcut) return;
      event.preventDefault();
      if (shortcut.kind === "page") {
        setFocus(false);
        setPage(shortcut.page);
      } else if (shortcut.kind === "palette") {
        setPalette((open) => !open);
      } else if (shortcut.kind === "sidebar") {
        setFocus(false);
        setSidebar((shown) => {
          saveSidebar(!shown);
          return !shown;
        });
      } else toggleFocus();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [toggleFocus]);

  const changeTheme = (value: ThemePreference) => {
    setTheme(value);
    saveTheme(value);
  };
  const changeAccent = (value: AccentPreference) => {
    setAccent(value);
    saveAccent(value);
  };
  const changeLanguage = (value: LanguagePreference) => {
    setLanguagePreference(value);
    saveLanguage(value);
  };
  const resetPreferences = () => {
    resetInterfacePrefs();
    setTheme(loadTheme());
    setAccent(loadAccent());
    setSidebar(loadSidebar());
    setLanguagePreference(loadLanguage());
  };
  const go = (target: PageId) => {
    setFocus(false);
    setPage(target);
  };

  useEffect(() => {
    if (!v1NoticeShown()) return;
    let current = true;
    migrationIpc.available().then(
      (found) => current && setV1Offer(found),
      () => undefined,
    );
    return () => {
      current = false;
    };
  }, []);
  const dismissV1 = () => {
    hideV1Notice();
    setV1Offer(false);
  };

  return (
    <I18nProvider language={language}>
      <div className="flex h-full">
        {sidebar && !focus ? <Sidebar current={page} onNavigate={setPage} version={version} /> : null}
        <div className="flex min-w-0 flex-1 flex-col">
          {focus ? null : (
            <div className="flex h-12 shrink-0 items-center border-b border-line px-3">
              <Toolbar
                theme={theme}
                onTheme={changeTheme}
                accent={accent}
                onAccent={changeAccent}
                sidebar={sidebar}
                onSidebar={changeSidebar}
                onFocus={toggleFocus}
                language={languagePreference}
                onLanguage={changeLanguage}
                onPalette={() => setPalette(true)}
              />
            </div>
          )}
          {/* `relative`: visually hidden labels (sr-only, absolutely positioned) stay inside this scroller instead of making the window scroll. */}
          <main className={`relative min-h-0 flex-1 overflow-y-auto ${focus ? "p-2" : "px-8 py-7"}`}>
            {page === "overview" ? (
              <Overview
                key={projectsVersion}
                check={check}
                onOpenProject={openProject}
                onOpenInstructions={() => setPage("instructions")}
                onOpenIntegrations={() => setPage("integrations")}
                banner={v1Offer ? <V1Banner onImport={() => setImporting(true)} onLater={dismissV1} /> : null}
              />
            ) : page === "projects" ? (
              <Suspense fallback={null}>
                <ProjectsPage launch={launch} focus={projectFocus} onFocusHandled={focusHandled} />
              </Suspense>
            ) : page === "worktrees" ? (
              <Suspense fallback={null}>
                <WorktreesPage launch={launch} />
              </Suspense>
            ) : page === "library" ? (
              <Suspense fallback={null}>
                <LibraryPage launch={launch} />
              </Suspense>
            ) : page === "terminal" ? (
              <TerminalPage sessions={sessions} onSessions={setSessions} focusMode={focus} onFocusMode={toggleFocus} />
            ) : page === "integrations" ? (
              <Suspense fallback={null}>
                <IntegrationsPage />
              </Suspense>
            ) : page === "instructions" ? (
              <Suspense fallback={null}>
                <InstructionsPage onNavigate={setPage} />
              </Suspense>
            ) : page === "settings" ? (
              <Suspense fallback={null}>
                <SettingsPage
                  version={version}
                  dataDir={dataDir}
                  onOpenDiagnostics={() => setPage("diagnostics")}
                  onImportV1={() => setImporting(true)}
                  appearance={{
                    theme,
                    onTheme: changeTheme,
                    accent,
                    onAccent: changeAccent,
                    sidebar,
                    onSidebar: changeSidebar,
                    language: languagePreference,
                    onLanguage: changeLanguage,
                    onReset: resetPreferences,
                  }}
                />
              </Suspense>
            ) : (
              <Suspense fallback={null}>
                <DiagnosticsPage version={version} onOpenIntegrations={() => setPage("integrations")} />
              </Suspense>
            )}
          </main>
        </div>
      </div>
      {importing ? (
        <Suspense fallback={null}>
          <ImportDialog
            hasParent={loadProjectParent() !== null}
            hasLanguage={languageChosen()}
            onClose={() => setImporting(false)}
            onApplied={({ parent, language: chosen }) => {
              if (parent) saveProjectParent(parent);
              if (chosen) changeLanguage(chosen);
              dismissV1();
              setProjectsVersion((v) => v + 1);
            }}
            onShowProjects={() => {
              setImporting(false);
              go("projects");
            }}
          />
        </Suspense>
      ) : null}
      {palette ? (
        <Suspense fallback={null}>
          <AppPalette
            onClose={() => setPalette(false)}
            go={go}
            onFocus={toggleFocus}
            sidebar={sidebar}
            onSidebar={changeSidebar}
            onTheme={changeTheme}
            onLanguage={changeLanguage}
            onOpenProject={openProject}
          />
        </Suspense>
      ) : null}
    </I18nProvider>
  );
}


/** The one-time offer on the Overview to bring version 1's projects over. */
function V1Banner({ onImport, onLater }: { onImport: () => void; onLater: () => void }) {
  const { t } = useI18n();
  return (
    <Notice
      action={
        <div className="flex shrink-0 gap-2">
          <Button onClick={onLater}>{t("mig.bannerLater")}</Button>
          <Button variant="primary" onClick={onImport}>
            {t("mig.bannerImport")}
          </Button>
        </div>
      }
    >
      {t("mig.banner")}
    </Notice>
  );
}
