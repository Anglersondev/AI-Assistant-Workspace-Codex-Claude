import { describe, expect, it } from "vitest";
import { columnsFor, DEFAULT_PREFS, parsePrefs, TERMINAL_THEMES, themeSwatch, xtermTheme } from "./terminalPrefs";

describe("terminal preferences", () => {
  it("starts from the defaults and keeps only known values", () => {
    expect(parsePrefs(null)).toEqual(DEFAULT_PREFS);
    expect(parsePrefs("not json")).toEqual(DEFAULT_PREFS);
    expect(parsePrefs("[1,2]")).toEqual(DEFAULT_PREFS);
    const stored = parsePrefs(
      JSON.stringify({ layout: "grid", theme: "black", font: "menlo", fontSize: 99, cursor: "bar", blink: false, openIn: "system", profile: "Pro", showForm: false }),
    );
    expect(stored).toEqual({ layout: "grid", theme: "black", font: "menlo", fontSize: 22, cursor: "bar", blink: false, openIn: "system", profile: "Pro", showForm: false, account: null });
    expect(parsePrefs(JSON.stringify({ account: "a18f3c" })).account).toBe("a18f3c");
    expect(parsePrefs(JSON.stringify({ account: "../x" })).account).toBeNull();
    const odd = parsePrefs(JSON.stringify({ layout: "mosaic", theme: 3, fontSize: 2, profile: "  ", openIn: "elsewhere" }));
    expect(odd.layout).toBe("tabs");
    expect(odd.theme).toBe("app");
    expect(odd.fontSize).toBe(10);
    expect(odd.profile).toBeNull();
    expect(odd.openIn).toBe("app");
  });

  it("lays panes out in columns or a grid", () => {
    expect(columnsFor("tabs", 4)).toBe(1);
    expect(columnsFor("columns", 1)).toBe(1);
    expect(columnsFor("columns", 3)).toBe(3);
    expect(columnsFor("columns", 6)).toBe(4);
    expect(columnsFor("grid", 2)).toBe(2);
    expect(columnsFor("grid", 4)).toBe(2);
    expect(columnsFor("grid", 5)).toBe(3);
  });

  it("gives black and light themes fixed colours, and the app theme the app's colours", () => {
    const css = (name: string) => ({ "--surface": "#15161a", "--ink": "#ececef", "--accent": "#10a37f", "--accent-soft": "#123" })[name] ?? "";
    expect(xtermTheme("black", false, css).background).toBe("#000000");
    const light = xtermTheme("light", true, css);
    expect(light.background).toBe("#ffffff");
    // Light backgrounds get dark text colours, so program output stays readable.
    expect(light.white).not.toBe("#e5e5e5");
    expect(xtermTheme("app", true, css).background).toBe("#15161a");
    expect(xtermTheme("app", false, css).yellow).toBeDefined();
  });

  it("keeps text and the six program colours readable on every fixed theme", () => {
    const lum = (hex: string) => {
      const [r, g, b] = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255).map((c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
      return 0.2126 * r! + 0.7152 * g! + 0.0722 * b!;
    };
    const ratio = (a: string, b: string) => {
      const [hi, lo] = [lum(a), lum(b)].sort((x, y) => y - x);
      return (hi! + 0.05) / (lo! + 0.05);
    };
    const css = () => "";
    for (const theme of TERMINAL_THEMES.filter((t) => t !== "app" && t !== "light" && t !== "black")) {
      const colors = xtermTheme(theme, true, css);
      for (const name of ["foreground", "red", "green", "yellow", "blue", "magenta", "cyan"] as const) {
        expect(ratio(colors[name] as string, colors.background as string), `${theme} ${name}`).toBeGreaterThanOrEqual(4.5);
      }
      expect(themeSwatch(theme, true, css).samples).toHaveLength(4);
    }
  });
});
