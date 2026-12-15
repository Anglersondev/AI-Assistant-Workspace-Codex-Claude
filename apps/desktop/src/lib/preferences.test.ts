// @vitest-environment jsdom
import { beforeEach, describe, expect, it } from "vitest";
import { hideV1Notice, languageChosen, loadLanguage, loadProjectParent, resetInterfacePrefs, saveLanguage, saveProjectParent, v1NoticeShown } from "./preferences";

describe("language preference", () => {
  beforeEach(() => window.localStorage.clear());

  it("defaults to English", () => {
    expect(loadLanguage()).toBe("en");
  });

  it("keeps a supported choice, including Automatic", () => {
    saveLanguage("ja");
    expect(loadLanguage()).toBe("ja");
    saveLanguage("auto");
    expect(loadLanguage()).toBe("auto");
  });

  it("falls back to English for an unknown stored value", () => {
    window.localStorage.setItem("aiw.language", "xx");
    expect(loadLanguage()).toBe("en");
  });
});

describe("resetting interface preferences", () => {
  beforeEach(() => window.localStorage.clear());

  it("forgets the look, language and terminal and keeps everything else", async () => {
    const { loadAccent, loadSidebar, loadTheme, resetInterfacePrefs, saveAccent, saveSidebar, saveTheme } = await import("./preferences");
    saveTheme("black");
    saveAccent("pink");
    saveSidebar(false);
    saveLanguage("pt-BR");
    window.localStorage.setItem("aiw.terminal", JSON.stringify({ fontSize: 18 }));
    window.localStorage.setItem("other.app", "kept");
    resetInterfacePrefs();
    expect(loadTheme()).toBe("system");
    expect(loadAccent()).toBe("default");
    expect(loadSidebar()).toBe(true);
    expect(loadLanguage()).toBe("en");
    expect(window.localStorage.getItem("aiw.terminal")).toBeNull();
    expect(window.localStorage.getItem("other.app")).toBe("kept");
  });
});

describe("version 1 import and the folder for new projects", () => {
  beforeEach(() => window.localStorage.clear());

  it("knows whether the person picked a language", () => {
    expect(languageChosen()).toBe(false);
    saveLanguage("en");
    expect(languageChosen()).toBe(true);
  });

  it("remembers the folder for new projects, and a reset of the interface keeps it", () => {
    expect(loadProjectParent()).toBeNull();
    saveProjectParent("/home/ana/Projetos");
    resetInterfacePrefs();
    expect(loadProjectParent()).toBe("/home/ana/Projetos");
  });

  it("offers version 1's data until it is imported or declined", () => {
    expect(v1NoticeShown()).toBe(true);
    hideV1Notice();
    expect(v1NoticeShown()).toBe(false);
  });
});
