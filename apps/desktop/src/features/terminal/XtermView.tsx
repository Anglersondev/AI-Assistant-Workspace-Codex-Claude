import { FitAddon } from "@xterm/addon-fit";
import { Terminal } from "@xterm/xterm";
import "@xterm/xterm/css/xterm.css";
import { useEffect, useRef, useState } from "react";
import { appShortcut } from "../../app/navigation";
import { useI18n } from "../../i18n";
import { agentIpc } from "../../lib/ipc";
import { dropText, isWindows, registerDropTarget } from "./fileDrop";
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
  const { t } = useI18n();
  const host = useRef<HTMLDivElement>(null);
  // Files dragged from Finder are over this session.
  const [dropping, setDropping] = useState(false);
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
    // The size last sent to the program. A resize makes it redraw its whole
    // screen, so it is only told when the number of columns or rows changed.
    let sent = "";
    const fit = () => {
      try {
        fitAddon.fit();
        const size = `${terminal.cols}x${terminal.rows}`;
        if (size === sent) return;
        sent = size;
        void agentIpc.resize(session.info.id, terminal.cols, terminal.rows).catch(() => {});
      } catch {
        // The view may be hidden while switching tabs.
      }
    };
    fit();
    terminalRef.current = { terminal, fit };
    // Dragging the window edge reports a new size many times per frame; the
    // terminal is measured once per frame.
    let frame = 0;
    const observer = new ResizeObserver(() => {
      if (frame) return;
      frame = requestAnimationFrame(() => {
        frame = 0;
        fit();
      });
    });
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
    // Files dropped on the session are typed in as paths, as Terminal does.
    // A paste, so an agent that reads pasted paths (images in Claude Code)
    // sees them as one block.
    const stopDrop = registerDropTarget({
      element: host.current,
      onHover: setDropping,
      onDrop: (paths) => {
        if (session.exitCode !== undefined) return;
        const text = dropText(paths, isWindows());
        if (!text) return;
        terminal.paste(text);
        terminal.focus();
      },
    });
    return () => {
      stopDrop();
      themeWatch.disconnect();
      terminalRef.current = null;
      unsubscribe();
      input.dispose();
      observer.disconnect();
      if (frame) cancelAnimationFrame(frame);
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
    <div className="relative h-full w-full">
      <div ref={host} className="h-full w-full overflow-hidden rounded-lg p-2" style={{ background: optionsFor(appearance).theme.background }} />
      {dropping ? (
        <div className="pointer-events-none absolute inset-0 grid place-items-center rounded-lg border-2 border-dashed border-accent bg-accent-soft">
          <span className="rounded-md bg-surface-raised px-2.5 py-1 text-[12px] font-medium text-ink shadow-[0_0_0_1px_var(--line)]">{t("term.dropFiles")}</span>
        </div>
      ) : null}
    </div>
  );
}
