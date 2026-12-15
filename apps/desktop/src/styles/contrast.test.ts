import { describe, expect, it } from "vitest";

// Read as a file: Vitest does not hand CSS to tests, and the interface has no
// Node types, so the module is named at run time. Tests run from apps/desktop.
const fs: { readFileSync: (path: string, encoding: "utf8") => string } = await import("node:fs" as string);
const css = fs.readFileSync("src/styles/app.css", "utf8");

/** The custom properties of the first rule whose selector is exactly `selector`. */
function block(selector: string): Record<string, string> {
  const start = css.indexOf(`${selector} {`);
  if (start < 0) throw new Error(`no rule ${selector}`);
  const body = css.slice(css.indexOf("{", start) + 1, css.indexOf("}", start));
  return Object.fromEntries([...body.matchAll(/--([a-z-]+):\s*(#[0-9a-f]{6})/gi)].map(([, name = "", value = ""]) => [name, value]));
}

function luminance(hex: string): number {
  const [r, g, b] = [1, 3, 5].map((i) => Number.parseInt(hex.slice(i, i + 2), 16) / 255).map((c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r! + 0.7152 * g! + 0.0722 * b!;
}

export function contrast(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi! + 0.05) / (lo! + 0.05);
}

describe("interface colours", () => {
  // WCAG 2.2 AA for normal text: 4.5:1. Hints and status words are small text.
  for (const theme of [":root", '[data-theme="dark"]', '[data-theme="black"]']) {
    it(`${theme}: every text colour reads at 4.5:1 or more on every background`, () => {
      const colours = block(theme);
      for (const background of ["canvas", "surface", "sidebar"]) {
        for (const text of ["ink", "ink-muted", "ink-faint", "accent", "ok", "warn", "bad"]) {
          const ratio = contrast(colours[text]!, colours[background]!);
          expect(ratio, `${text} on ${background}`).toBeGreaterThanOrEqual(4.5);
        }
      }
      expect(contrast(colours["on-accent"]!, colours.accent!), "button text").toBeGreaterThanOrEqual(4.5);
    });
  }

  it("Increase Contrast gives every accent colour 4.5:1 with its button text", () => {
    const media = css.slice(css.indexOf("@media (prefers-contrast: more)"));
    const accents = [...media.matchAll(/^\s*\[data-accent="([a-z]+)"\] \{ --accent: (#[0-9a-f]{6});(?: --on-accent: (#[0-9a-f]{6});)? \}/gm)];
    expect(accents).toHaveLength(8);
    for (const [, name, accent = "", onAccent = "#ffffff"] of accents) {
      expect(contrast(onAccent, accent), `${name} button`).toBeGreaterThanOrEqual(4.5);
      expect(contrast(accent, "#ffffff"), `${name} as text`).toBeGreaterThanOrEqual(4.5);
    }
    const dark = [...media.matchAll(/\[data-theme="dark"\]\[data-accent="([a-z]+)"\], \[data-theme="black"\]\[data-accent="[a-z]+"\] \{ --accent: (#[0-9a-f]{6}); \}/g)];
    expect(dark).toHaveLength(8);
    for (const [, name, accent = ""] of dark) {
      expect(contrast("#0b0b0c", accent), `${name} dark button`).toBeGreaterThanOrEqual(4.5);
    }
  });
});
