import type { ITheme } from "@xterm/xterm";

/**
 * How the Terminal page looks and where sessions open. Interface-only
 * preferences kept in local storage; they hold no project data.
 */
export type Layout = "tabs" | "columns" | "grid";
export type TerminalTheme = "app" | "black" | "light" | "graphite" | "midnight" | "forest" | "sand" | "contrast";
export const TERMINAL_THEMES: readonly TerminalTheme[] = ["app", "black", "light", "graphite", "midnight", "forest", "sand", "contrast"];
export type TerminalFont = "system" | "menlo" | "monaco" | "courier";
export type CursorStyle = "block" | "bar" | "underline";
export type OpenIn = "app" | "system";

export interface TerminalPrefs {
  layout: Layout;
  showForm: boolean;
  theme: TerminalTheme;
  font: TerminalFont;
  fontSize: number;
  cursor: CursorStyle;
  blink: boolean;
  openIn: OpenIn;
  /** Terminal profile on macOS; `null` keeps Terminal's own default. */
  profile: string | null;
  /** Account chosen last for new sessions; `null` is the default folders. */
  account: string | null;
}

export const FONT_SIZE_MIN = 10;
export const FONT_SIZE_MAX = 22;

export const DEFAULT_PREFS: TerminalPrefs = {
  layout: "tabs",
  showForm: true,
  theme: "app",
  font: "system",
  fontSize: 13,
  cursor: "block",
  blink: true,
  openIn: "app",
  profile: null,
  account: null,
};

const KEY = "aiw.terminal";

const oneOf = <T extends string>(value: unknown, options: readonly T[], fallback: T): T =>
  typeof value === "string" && (options as readonly string[]).includes(value) ? (value as T) : fallback;

/** Reads stored preferences, keeping only values the app knows. */
export function parsePrefs(raw: string | null): TerminalPrefs {
  let data: Record<string, unknown> = {};
  try {
    const parsed: unknown = raw ? JSON.parse(raw) : {};
    if (parsed && typeof parsed === "object" && !Array.isArray(parsed)) data = parsed as Record<string, unknown>;
  } catch {
    data = {};
  }
  const size = typeof data.fontSize === "number" && Number.isFinite(data.fontSize) ? Math.round(data.fontSize) : DEFAULT_PREFS.fontSize;
  const profile = typeof data.profile === "string" && data.profile.trim() && data.profile.length <= 200 ? data.profile : null;
  return {
    layout: oneOf(data.layout, ["tabs", "columns", "grid"] as const, DEFAULT_PREFS.layout),
    showForm: typeof data.showForm === "boolean" ? data.showForm : DEFAULT_PREFS.showForm,
    theme: oneOf(data.theme, TERMINAL_THEMES, DEFAULT_PREFS.theme),
    font: oneOf(data.font, ["system", "menlo", "monaco", "courier"] as const, DEFAULT_PREFS.font),
    fontSize: Math.min(FONT_SIZE_MAX, Math.max(FONT_SIZE_MIN, size)),
    cursor: oneOf(data.cursor, ["block", "bar", "underline"] as const, DEFAULT_PREFS.cursor),
    blink: typeof data.blink === "boolean" ? data.blink : DEFAULT_PREFS.blink,
    openIn: oneOf(data.openIn, ["app", "system"] as const, DEFAULT_PREFS.openIn),
    profile,
    account: typeof data.account === "string" && /^[a-z0-9]{1,40}$/.test(data.account) ? data.account : null,
  };
}

export function loadPrefs(): TerminalPrefs {
  try {
    return parsePrefs(window.localStorage.getItem(KEY));
  } catch {
    return DEFAULT_PREFS;
  }
}

export function savePrefs(prefs: TerminalPrefs) {
  try {
    window.localStorage.setItem(KEY, JSON.stringify(prefs));
  } catch {
    // Storage can be unavailable; the choice then lasts for this session only.
  }
}

export const FONT_STACKS: Record<TerminalFont, string> = {
  system: 'ui-monospace, "SF Mono", "Cascadia Code", "JetBrains Mono", Menlo, Consolas, monospace',
  menlo: 'Menlo, ui-monospace, monospace',
  monaco: 'Monaco, ui-monospace, monospace',
  courier: '"Courier New", Courier, monospace',
};

/** Colours for text programs print, readable on a white background. */
const LIGHT_ANSI: ITheme = {
  black: "#1d1d1f",
  red: "#c4281c",
  green: "#1f7a1f",
  yellow: "#8a6d00",
  blue: "#1d4ed8",
  magenta: "#a21caf",
  cyan: "#0e7490",
  white: "#6e6e73",
  brightBlack: "#6e6e73",
  brightRed: "#d73a2f",
  brightGreen: "#2e8b2e",
  brightYellow: "#9a7b00",
  brightBlue: "#2563eb",
  brightMagenta: "#b62ec4",
  brightCyan: "#0f8aa8",
  brightWhite: "#3a3a3c",
};

type Palette = Required<Pick<ITheme, "background" | "foreground" | "cursor" | "selectionBackground">> & ITheme;

/** Full colour sets of the fixed themes. Made for this app; readable at 4.5:1 or more. */
const PALETTES: Record<Exclude<TerminalTheme, "app" | "light">, Palette> = {
  black: { background: "#000000", foreground: "#e8e8ea", cursor: "#e8e8ea", cursorAccent: "#000000", selectionBackground: "#3a3a3c" },
  graphite: {
    background: "#1c1c1e", foreground: "#e5e5ea", cursor: "#e5e5ea", cursorAccent: "#1c1c1e", selectionBackground: "#3a3a3c",
    black: "#48484a", red: "#ff6961", green: "#7ed491", yellow: "#f5d76e", blue: "#6cb6ff", magenta: "#d7a6ff", cyan: "#6fd6d6", white: "#d1d1d6",
    brightBlack: "#8e8e93", brightRed: "#ff8a84", brightGreen: "#9be3aa", brightYellow: "#ffe38f", brightBlue: "#8fc8ff", brightMagenta: "#e3bfff", brightCyan: "#92e4e4", brightWhite: "#f2f2f7",
  },
  midnight: {
    background: "#0b1020", foreground: "#d6deeb", cursor: "#7fa8ff", cursorAccent: "#0b1020", selectionBackground: "#24304f",
    black: "#2a3350", red: "#ff7a90", green: "#8fd694", yellow: "#f2c879", blue: "#7fa8ff", magenta: "#c9a0ff", cyan: "#78d5e3", white: "#c8d0e0",
    brightBlack: "#5d6a8a", brightRed: "#ff9aab", brightGreen: "#aee3b2", brightYellow: "#f7d89e", brightBlue: "#a2c0ff", brightMagenta: "#dabdff", brightCyan: "#9de3ed", brightWhite: "#eef2f8",
  },
  forest: {
    background: "#0f1a14", foreground: "#d8e6dc", cursor: "#7fd1a0", cursorAccent: "#0f1a14", selectionBackground: "#22382b",
    black: "#2b3d31", red: "#ef7f7f", green: "#87d19b", yellow: "#d9c77e", blue: "#82b1e0", magenta: "#c89fd8", cyan: "#7ccfc4", white: "#c2d1c6",
    brightBlack: "#5e7566", brightRed: "#f59d9d", brightGreen: "#a6dfb5", brightYellow: "#e6d79e", brightBlue: "#a3c6ea", brightMagenta: "#d8bae4", brightCyan: "#9cdcd3", brightWhite: "#eef5f0",
  },
  sand: {
    background: "#f7f3ea", foreground: "#3b3428", cursor: "#3b3428", cursorAccent: "#f7f3ea", selectionBackground: "#e6dcc5",
    black: "#3b3428", red: "#b3391f", green: "#4d7a1f", yellow: "#8a6a00", blue: "#2f5f9e", magenta: "#8e3c8a", cyan: "#1f7a7a", white: "#6b6358",
    brightBlack: "#6b6358", brightRed: "#c64a2e", brightGreen: "#5c8c2a", brightYellow: "#9c7a0a", brightBlue: "#3d70b3", brightMagenta: "#a34c9e", brightCyan: "#2a8c8c", brightWhite: "#2a251d",
  },
  contrast: {
    background: "#000000", foreground: "#ffffff", cursor: "#ffd60a", cursorAccent: "#000000", selectionBackground: "#5e5ce6",
    black: "#000000", red: "#ff5c5c", green: "#5cff7a", yellow: "#ffe14d", blue: "#66a3ff", magenta: "#ff7af5", cyan: "#5cf2ff", white: "#ffffff",
    brightBlack: "#a0a0a0", brightRed: "#ff8080", brightGreen: "#8cff9f", brightYellow: "#fff080", brightBlue: "#99c2ff", brightMagenta: "#ffa3f8", brightCyan: "#99f7ff", brightWhite: "#ffffff",
  },
};

/**
 * xterm colours for a theme. "app" follows the window's light or dark look;
 * `css` reads the app's colour variables.
 */
export function xtermTheme(theme: TerminalTheme, appDark: boolean, css: (name: string) => string): ITheme {
  if (theme !== "app" && theme !== "light") return PALETTES[theme];
  if (theme === "light" || !appDark) {
    const base =
      theme === "light"
        ? { background: "#ffffff", foreground: "#1d1d1f", cursor: "#1d1d1f", cursorAccent: "#ffffff", selectionBackground: "#cfe3ff" }
        : { background: css("--surface"), foreground: css("--ink"), cursor: css("--accent"), selectionBackground: css("--accent-soft") };
    return { ...LIGHT_ANSI, ...base };
  }
  return { background: css("--surface"), foreground: css("--ink"), cursor: css("--accent"), selectionBackground: css("--accent-soft") };
}

/** Background, text and four sample colours of a theme, for the picker. */
export function themeSwatch(theme: TerminalTheme, appDark: boolean, css: (name: string) => string): { background: string; foreground: string; samples: string[] } {
  const colors = xtermTheme(theme, appDark, css);
  const pick = (value: string | undefined, fallback: string) => value || fallback;
  return {
    background: pick(colors.background, "#000"),
    foreground: pick(colors.foreground, "#fff"),
    samples: [pick(colors.green, "#4ade80"), pick(colors.blue, "#60a5fa"), pick(colors.yellow, "#facc15"), pick(colors.red, "#f87171")],
  };
}

/** Grid columns for `count` panes in a layout. */
export function columnsFor(layout: Layout, count: number): number {
  if (layout === "tabs" || count <= 1) return 1;
  if (layout === "columns") return Math.min(count, 4);
  if (count <= 4) return 2;
  return 3;
}
