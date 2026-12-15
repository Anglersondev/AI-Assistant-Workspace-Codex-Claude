import {
  BookOpen,
  BookOpenCheck,
  FolderKanban,
  GitBranch,
  LayoutDashboard,
  Plug,
  Settings,
  SquareTerminal,
  Stethoscope,
  type LucideIcon,
} from "lucide-react";
import type { MessageKey } from "../i18n";

export type PageId =
  | "overview"
  | "projects"
  | "terminal"
  | "worktrees"
  | "integrations"
  | "library"
  | "diagnostics"
  | "settings"
  | "instructions";

export interface PageEntry {
  id: PageId;
  label: MessageKey;
  icon: LucideIcon;
}

/** Sidebar order. The position is also the keyboard shortcut (⌘/Ctrl + 1–9). */
export const PAGES: readonly PageEntry[] = [
  { id: "overview", label: "nav.overview", icon: LayoutDashboard },
  { id: "projects", label: "nav.projects", icon: FolderKanban },
  { id: "terminal", label: "nav.terminal", icon: SquareTerminal },
  { id: "worktrees", label: "nav.worktrees", icon: GitBranch },
  { id: "integrations", label: "nav.integrations", icon: Plug },
  { id: "library", label: "nav.library", icon: BookOpen },
  { id: "diagnostics", label: "nav.diagnostics", icon: Stethoscope },
  { id: "settings", label: "nav.settings", icon: Settings },
  { id: "instructions", label: "nav.instructions", icon: BookOpenCheck },
];

/** Maps ⌘/Ctrl + digit to a page; returns null for any other key. */
export function pageForShortcut(event: Pick<KeyboardEvent, "key" | "metaKey" | "ctrlKey" | "altKey" | "shiftKey">): PageId | null {
  if (!(event.metaKey || event.ctrlKey) || event.altKey || event.shiftKey) return null;
  const index = Number.parseInt(event.key, 10);
  if (!Number.isInteger(index) || index < 1 || index > PAGES.length) return null;
  return PAGES[index - 1]?.id ?? null;
}

export function isMac(): boolean {
  return typeof navigator !== "undefined" && /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent);
}

export type Shortcut = { kind: "page"; page: PageId } | { kind: "sidebar" } | { kind: "focus" } | { kind: "palette" };

type KeyInfo = Pick<KeyboardEvent, "key" | "metaKey" | "ctrlKey" | "altKey" | "shiftKey">;

/**
 * Every app-wide shortcut. macOS: ⌘1–9 pages, ⌘, Settings (the system's
 * own), ⌃⌘S sidebar (the system's own "Show Sidebar"), ⇧⌘F focus mode and
 * ⌘K the command palette. Elsewhere: Ctrl+1–9, Ctrl+, , Ctrl+Shift+S,
 * Ctrl+Shift+F and Ctrl+Shift+P (plain Ctrl+K deletes to the end of the line
 * in shells, so it stays with the terminal). Terminals let these through
 * (see XtermView).
 */
export function appShortcut(event: KeyInfo, mac: boolean = isMac()): Shortcut | null {
  const page = pageForShortcut(event);
  if (page) return { kind: "page", page };
  const key = event.key.toLowerCase();
  const only = (meta: boolean, ctrl: boolean, shift: boolean) =>
    event.metaKey === meta && event.ctrlKey === ctrl && event.shiftKey === shift && !event.altKey;
  if (key === "s" && (mac ? only(true, true, false) : only(false, true, true))) return { kind: "sidebar" };
  if (key === "f" && (mac ? only(true, false, true) : only(false, true, true))) return { kind: "focus" };
  if (mac ? key === "k" && only(true, false, false) : key === "p" && only(false, true, true)) return { kind: "palette" };
  if (key === "," && (mac ? only(true, false, false) : only(false, true, false))) return { kind: "page", page: "settings" };
  return null;
}

/** How a shortcut is written on this system. */
export function shortcutLabel(kind: "sidebar" | "focus" | "palette" | "settings", mac: boolean = isMac()): string {
  switch (kind) {
    case "sidebar":
      return mac ? "⌃⌘S" : "Ctrl+Shift+S";
    case "focus":
      return mac ? "⇧⌘F" : "Ctrl+Shift+F";
    case "palette":
      return mac ? "⌘K" : "Ctrl+Shift+P";
    case "settings":
      return mac ? "⌘," : "Ctrl+,";
  }
}

/** ⌘3 or Ctrl+3 for the page at that place in the sidebar. */
export function pageShortcutLabel(page: PageId, mac: boolean = isMac()): string {
  const index = PAGES.findIndex((p) => p.id === page) + 1;
  return mac ? `⌘${index}` : `Ctrl+${index}`;
}
