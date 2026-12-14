import { describe, expect, it } from "vitest";
import { PAGES, appShortcut, pageForShortcut, shortcutLabel } from "./navigation";

const key = (k: string, extra: Partial<KeyboardEvent> = {}) => ({ key: k, metaKey: false, ctrlKey: true, altKey: false, shiftKey: false, ...extra });

describe("navigation", () => {
  it("has the eight sections of the reference layout, in order", () => {
    expect(PAGES.map((p) => p.id)).toEqual(["overview", "projects", "terminal", "worktrees", "integrations", "library", "diagnostics", "settings"]);
  });

  it("maps Ctrl/Cmd + 1–8 to pages and ignores everything else", () => {
    expect(pageForShortcut(key("1"))).toBe("overview");
    expect(pageForShortcut(key("8", { ctrlKey: false, metaKey: true }))).toBe("settings");
    expect(pageForShortcut(key("9"))).toBeNull();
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
});
