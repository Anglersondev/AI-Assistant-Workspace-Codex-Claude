import { describe, expect, it } from "vitest";
import { PAGES, appShortcut, pageForShortcut, pageShortcutLabel, shortcutLabel } from "./navigation";

const key = (k: string, extra: Partial<KeyboardEvent> = {}) => ({ key: k, metaKey: false, ctrlKey: true, altKey: false, shiftKey: false, ...extra });

describe("navigation", () => {
  it("has the nine sections of the reference layout, in order", () => {
    expect(PAGES.map((p) => p.id)).toEqual(["overview", "projects", "terminal", "worktrees", "integrations", "library", "diagnostics", "settings", "instructions"]);
  });

  it("maps Ctrl/Cmd + 1–9 to pages and ignores everything else", () => {
    expect(pageForShortcut(key("1"))).toBe("overview");
    expect(pageForShortcut(key("8", { ctrlKey: false, metaKey: true }))).toBe("settings");
    expect(pageForShortcut(key("9"))).toBe("instructions");
    expect(pageForShortcut(key("0"))).toBeNull();
    expect(pageForShortcut(key("1", { ctrlKey: false }))).toBeNull();
    expect(pageForShortcut(key("1", { shiftKey: true }))).toBeNull();
  });

  it("toggles the sidebar and focus mode with each system's keys", () => {
    const none = { metaKey: false, ctrlKey: false, altKey: false, shiftKey: false };
    expect(appShortcut({ ...none, key: "s", metaKey: true, ctrlKey: true }, true)).toEqual({ kind: "sidebar" });
    expect(appShortcut({ ...none, key: "F", metaKey: true, shiftKey: true }, true)).toEqual({ kind: "focus" });
    expect(appShortcut({ ...none, key: "S", ctrlKey: true, shiftKey: true }, false)).toEqual({ kind: "sidebar" });
    expect(appShortcut({ ...none, key: "F", ctrlKey: true, shiftKey: true }, false)).toEqual({ kind: "focus" });
    // Plain Ctrl+S or Ctrl+F belong to the terminal programs.
    expect(appShortcut({ ...none, key: "s", ctrlKey: true }, false)).toBeNull();
    expect(appShortcut({ ...none, key: "f", ctrlKey: true }, true)).toBeNull();
    expect(appShortcut({ ...none, key: "3", metaKey: true }, true)).toEqual({ kind: "page", page: "terminal" });
    expect(shortcutLabel("focus", true)).toBe("⇧⌘F");
    expect(shortcutLabel("sidebar", false)).toBe("Ctrl+Shift+S");
  });

  it("opens the command palette and Settings with each system's keys", () => {
    const none = { metaKey: false, ctrlKey: false, altKey: false, shiftKey: false };
    expect(appShortcut({ ...none, key: "k", metaKey: true }, true)).toEqual({ kind: "palette" });
    expect(appShortcut({ ...none, key: "P", ctrlKey: true, shiftKey: true }, false)).toEqual({ kind: "palette" });
    // Ctrl+K deletes to the end of the line in a shell; it stays with the terminal.
    expect(appShortcut({ ...none, key: "k", ctrlKey: true }, false)).toBeNull();
    expect(appShortcut({ ...none, key: "k", ctrlKey: true }, true)).toBeNull();
    expect(appShortcut({ ...none, key: ",", metaKey: true }, true)).toEqual({ kind: "page", page: "settings" });
    expect(appShortcut({ ...none, key: ",", ctrlKey: true }, false)).toEqual({ kind: "page", page: "settings" });
    expect(shortcutLabel("palette", true)).toBe("⌘K");
    expect(shortcutLabel("palette", false)).toBe("Ctrl+Shift+P");
    expect(pageShortcutLabel("diagnostics", true)).toBe("⌘7");
    expect(pageShortcutLabel("overview", false)).toBe("Ctrl+1");
  });
});
