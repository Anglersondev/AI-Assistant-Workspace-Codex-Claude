import { FitAddon } from "@xterm/addon-fit";
import { Terminal } from "@xterm/xterm";
import "@xterm/xterm/css/xterm.css";
import { useEffect, useRef } from "react";
import { appShortcut } from "../../app/navigation";
import { agentIpc } from "../../lib/ipc";
import type { LiveSession } from "./sessions";
import { DEFAULT_PREFS, FONT_STACKS, xtermTheme, type TerminalPrefs } from "./terminalPrefs";

export type Appearance = Pick<TerminalPrefs, "theme" | "font" | "fontSize" | "cursor" | "blink">;

function cssVar(name: string) {
  return getComputedStyle(document.documentElement).getPropertyValue(name).trim();
}

function optionsFor(appearance: Appearance) {
  const dark = document.documentElement.dataset.theme !== "light";
  return {
    fontFamily: FONT_STACKS[appearance.font],
    fontSize: appearance.fontSize,
    cursorStyle: appearance.cursor,
    cursorBlink: appearance.blink,
    theme: xtermTheme(appearance.theme, dark, cssVar),
  } as const;
}

export function XtermView({
  session,
  onExit,
  appearance = DEFAULT_PREFS,
  focus = true,
}: {
  session: LiveSession<unknown>;
  onExit: (code: number | null) => void;
  appearance?: Appearance;
  /** Whether the view takes the keyboard when it opens. */
  focus?: boolean;
}) {
  const host = useRef<HTMLDivElement>(null);
  const terminalRef = useRef<{ terminal: Terminal; fit: () => void } | null>(null);
  const first = useRef(appearance);
  const latest = useRef(appearance);
  latest.current = appearance;
  const focusRef = useRef(focus);
  focusRef.current = focus;

  useEffect(() => {
    if (!host.current) return;
    const terminal = new Terminal({ ...optionsFor(first.current), allowProposedApi: false, scrollback: 10_000 });
    const fitAddon = new FitAddon();
    terminal.loadAddon(fitAddon);
    // App shortcuts (pages, sidebar, focus mode) pass through to the window
    // instead of reaching the program as control characters.
    terminal.attachCustomKeyEventHandler((event) => event.type !== "keydown" || appShortcut(event) === null);
    terminal.open(host.current);
    const fit = () => {
      try {
        fitAddon.fit();
        void agentIpc.resize(session.info.id, terminal.cols, terminal.rows).catch(() => {});
      } catch {
        // The view may be hidden while switching tabs.
      }
    };
    fit();
    terminalRef.current = { terminal, fit };
    const observer = new ResizeObserver(fit);
    observer.observe(host.current);
    const input = terminal.onData((data) => {
      if (session.exitCode === undefined) void agentIpc.write(session.info.id, data).catch(() => {});
    });
    const unsubscribe = session.subscribe((event) => {
      if (event.kind === "output") terminal.write(event.data);
      else onExit(event.code);
    });
    if (focusRef.current) terminal.focus();
    // "Same as app" follows the window when it switches between light and dark.
    const themeWatch = new MutationObserver(() => {
      terminal.options = optionsFor(latest.current);
    });
    themeWatch.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
    return () => {
      themeWatch.disconnect();
      terminalRef.current = null;
      unsubscribe();
      input.dispose();
      observer.disconnect();
      terminal.dispose();
    };
  }, [session, onExit]);

  // Appearance changes apply to the open terminal without restarting it.
  useEffect(() => {
    const current = terminalRef.current;
    if (!current) return;
    current.terminal.options = optionsFor(appearance);
    current.fit();
  }, [appearance]);

  return (
    <div
      ref={host}
      className="h-full w-full overflow-hidden rounded-lg p-2"
      style={{ background: optionsFor(appearance).theme.background }}
    />
  );
}
