import { FolderKanban, Languages, Maximize, PanelLeft, Palette, RefreshCw, SquareTerminal } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { CommandPalette, type Command } from "../components/CommandPalette";
import { THEME_LABELS } from "../components/AppearancePickers";
import { LANGUAGE_NAMES, LANGUAGES, useI18n, type LanguagePreference } from "../i18n";
import { THEMES, type ThemePreference } from "../lib/preferences";
import { projectsIpc, type ListedProject } from "../lib/workspaceIpc";
import { PAGES, pageShortcutLabel, shortcutLabel, type PageId } from "./navigation";

/** The command palette's list: pages, actions, looks, languages and projects. */
export function AppPalette({
  onClose,
  go,
  onFocus,
  sidebar,
  onSidebar,
  onTheme,
  onLanguage,
  onOpenProject,
}: {
  onClose: () => void;
  go: (page: PageId) => void;
  onFocus: () => void;
  sidebar: boolean;
  onSidebar: (shown: boolean) => void;
  onTheme: (value: ThemePreference) => void;
  onLanguage: (value: LanguagePreference) => void;
  onOpenProject: (path: string) => void;
}) {
  const { t } = useI18n();
  const [projects, setProjects] = useState<ListedProject[]>([]);
  useEffect(() => {
    let current = true;
    projectsIpc.list().then(
      (list) => current && setProjects(list.filter((p) => p.exists)),
      () => current && setProjects([]),
    );
    return () => {
      current = false;
    };
  }, []);

  const commands = useMemo<Command[]>(() => {
    const icon = "size-4";
    const pages: Command[] = PAGES.map((entry) => {
      const Icon = entry.icon;
      return { id: `page-${entry.id}`, group: t("palette.pages"), label: t(entry.label), keywords: entry.id, hint: pageShortcutLabel(entry.id), icon: <Icon aria-hidden className={icon} strokeWidth={1.75} />, run: () => go(entry.id) };
    });
    const actions: Command[] = [
      { id: "new-session", group: t("palette.actions"), label: t("term.new"), keywords: "terminal codex claude", icon: <SquareTerminal aria-hidden className={icon} strokeWidth={1.75} />, run: () => go("terminal") },
      { id: "focus", group: t("palette.actions"), label: t("shell.focus"), keywords: "focus", hint: shortcutLabel("focus"), icon: <Maximize aria-hidden className={icon} strokeWidth={1.75} />, run: onFocus },
      {
        id: "sidebar",
        group: t("palette.actions"),
        label: t(sidebar ? "shell.hideSidebar" : "shell.showSidebar"),
        keywords: "sidebar",
        hint: shortcutLabel("sidebar"),
        icon: <PanelLeft aria-hidden className={icon} strokeWidth={1.75} />,
        run: () => onSidebar(!sidebar),
      },
      { id: "updates", group: t("palette.actions"), label: t("diag.checkAll"), keywords: "update version", icon: <RefreshCw aria-hidden className={icon} strokeWidth={1.75} />, run: () => go("diagnostics") },
    ];
    const themes: Command[] = THEMES.map((value) => ({
      id: `theme-${value}`,
      group: t("theme.appearance"),
      label: t("palette.theme", { name: t(THEME_LABELS[value]) }),
      keywords: `theme ${value}`,
      icon: <Palette aria-hidden className={icon} strokeWidth={1.75} />,
      run: () => onTheme(value),
    }));
    const languages: Command[] = [...LANGUAGES, "auto" as const].map((code) => ({
      id: `language-${code}`,
      group: t("language.label"),
      label: code === "auto" ? t("language.auto") : LANGUAGE_NAMES[code],
      keywords: `language ${code}`,
      icon: <Languages aria-hidden className={icon} strokeWidth={1.75} />,
      run: () => onLanguage(code),
    }));
    const recent: Command[] = projects.map((project) => ({
      id: `project-${project.path}`,
      group: t("nav.projects"),
      label: project.name,
      keywords: project.path,
      hint: project.path,
      icon: <FolderKanban aria-hidden className={icon} strokeWidth={1.75} />,
      run: () => onOpenProject(project.path),
    }));
    return [...pages, ...actions, ...recent, ...themes, ...languages];
  }, [t, go, onFocus, sidebar, onSidebar, onTheme, onLanguage, onOpenProject, projects]);

  return <CommandPalette commands={commands} onClose={onClose} />;
}
