// @vitest-environment jsdom
import { beforeEach, describe, expect, it } from "vitest";
import { loadLanguage, saveLanguage } from "./preferences";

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
