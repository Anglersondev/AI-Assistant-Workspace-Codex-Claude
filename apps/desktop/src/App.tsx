import { lazy, Suspense, useCallback, useEffect, useMemo, useState } from "react";
import { appShortcut, type PageId } from "./app/navigation";
import { Sidebar } from "./components/Sidebar";
import { Toolbar } from "./components/Toolbar";
import { Overview } from "./features/dashboard/Overview";
import { Placeholder } from "./features/placeholder/Placeholder";
import { SettingsPage } from "./features/settings/SettingsPage";
import type { LiveSession } from "./features/terminal/sessions";
import { TerminalPage } from "./features/terminal/TerminalPage";
import { I18nProvider, resolveLanguage, type LanguagePreference, type MessageKey } from "./i18n";
import { ipc, type Probe } from "./lib/ipc";
import {
  loadAccent,
  loadLanguage,
  loadSidebar,
  loadTheme,
  resolvedTheme,
  saveAccent,
  saveLanguage,
  saveSidebar,
  saveTheme,
  type AccentPreference,
  type ThemePreference,
} from "./lib/preferences";

/** RTK and TokenEconomizer screens load when first opened, keeping start-up light. */
const IntegrationsPage = lazy(() => import("./features/integrations/IntegrationsPage").then((m) => ({ default: m.IntegrationsPage })));

const PLACEHOLDERS: Record<Exclude<PageId, "overview" | "terminal" | "integrations" | "settings">, [MessageKey, MessageKey]> = {
  projects: ["nav.projects", "placeholder.projects"],
  worktrees: ["nav.worktrees", "placeholder.worktrees"],
  library: ["nav.library", "placeholder.library"],
  diagnostics: ["nav.diagnostics", "placeholder.diagnostics"],
};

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
  // Sessions live here so they keep running while another page is shown.
  const [sessions, setSessions] = useState<LiveSession[]>([]);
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
        setSystemLocales(info.locales);
      },
      () => setVersion(null),
    );
  }, []);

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
              />
            </div>
          )}
          {/* `relative`: visually hidden labels (sr-only, absolutely positioned) stay inside this scroller instead of making the window scroll. */}
          <main className={`relative min-h-0 flex-1 overflow-y-auto ${focus ? "p-2" : "px-8 py-7"}`}>
            {page === "overview" ? (
              <Overview check={check} />
            ) : page === "terminal" ? (
              <TerminalPage sessions={sessions} onSessions={setSessions} focusMode={focus} onFocusMode={toggleFocus} />
            ) : page === "integrations" ? (
              <Suspense fallback={null}>
                <IntegrationsPage />
              </Suspense>
            ) : page === "settings" ? (
              <SettingsPage version={version} />
            ) : (
              <Placeholder title={PLACEHOLDERS[page][0]} body={PLACEHOLDERS[page][1]} />
            )}
          </main>
        </div>
      </div>
    </I18nProvider>
  );
}
