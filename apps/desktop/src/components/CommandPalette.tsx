import { CornerDownLeft, Search } from "lucide-react";
import { useEffect, useId, useMemo, useRef, useState, type ReactNode } from "react";
import { useI18n } from "../i18n";

export interface Command {
  id: string;
  /** What the person reads, already translated. */
  label: string;
  /** The group it is listed under, already translated. */
  group: string;
  /** Extra words that should find it (an English word, a path). */
  keywords?: string;
  hint?: string;
  icon?: ReactNode;
  run: () => void;
}

/** Lower case, no accents: "Configurações" is found by "configuracoes". */
export function normalize(text: string): string {
  return text.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
}

/**
 * Commands whose label, group or keywords hold every typed word. Groups keep
 * their order; inside a group, labels that start with the first word come
 * first, then the given order.
 */
export function filterCommands(commands: Command[], query: string): Command[] {
  const words = normalize(query).split(/\s+/).filter(Boolean);
  if (words.length === 0) return commands;
  const groups = [...new Set(commands.map((c) => c.group))];
  const scored: [Command, number, number][] = [];
  commands.forEach((command, index) => {
    const label = normalize(command.label);
    const haystack = `${label} ${normalize(command.group)} ${normalize(command.keywords ?? "")}`;
    if (!words.every((word) => haystack.includes(word))) return;
    const first = words[0] ?? "";
    const rank = label.startsWith(first) ? 0 : label.split(/[\s/:·-]+/).some((part) => part.startsWith(first)) ? 1 : 2;
    scored.push([command, rank, index]);
  });
  const group = (command: Command) => groups.indexOf(command.group);
  return scored.sort((a, b) => group(a[0]) - group(b[0]) || a[1] - b[1] || a[2] - b[2]).map(([command]) => command);
}

/**
 * Every page, action and project, reached by typing. ↑ ↓ to move, Enter to
 * run, Escape to close. Built as a combobox with a list box for screen readers.
 */
export function CommandPalette({ commands, onClose }: { commands: Command[]; onClose: () => void }) {
  const { t } = useI18n();
  const [query, setQuery] = useState("");
  const [active, setActive] = useState(0);
  const input = useRef<HTMLInputElement>(null);
  const list = useRef<HTMLUListElement>(null);
  const id = useId();
  const shown = useMemo(() => filterCommands(commands, query), [commands, query]);
  const current = Math.min(active, Math.max(0, shown.length - 1));

  useEffect(() => {
    const previous = document.activeElement as HTMLElement | null;
    input.current?.focus();
    return () => previous?.focus?.();
  }, []);

  useEffect(() => {
    list.current?.querySelector<HTMLElement>(`[data-index="${current}"]`)?.scrollIntoView?.({ block: "nearest" });
  }, [current]);

  const run = (command: Command | undefined) => {
    if (!command) return;
    onClose();
    command.run();
  };

  const onKey = (event: React.KeyboardEvent) => {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      setActive(shown.length ? (current + 1) % shown.length : 0);
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      setActive(shown.length ? (current - 1 + shown.length) % shown.length : 0);
    } else if (event.key === "Enter") {
      event.preventDefault();
      run(shown[current]);
    } else if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      onClose();
    }
  };

  let lastGroup = "";
  return (
    <div className="fixed inset-0 z-50 flex items-start justify-center bg-black/30 px-6 pt-[12vh]" onMouseDown={(e) => e.target === e.currentTarget && onClose()}>
      <div role="dialog" aria-modal="true" aria-label={t("palette.title")} className="flex max-h-[62vh] w-full max-w-[600px] flex-col overflow-hidden rounded-xl border border-line bg-surface shadow-2xl">
        <div className="flex items-center gap-2.5 border-b border-line px-4">
          <Search aria-hidden className="size-4 shrink-0 text-ink-faint" strokeWidth={1.75} />
          <input
            ref={input}
            value={query}
            onChange={(e) => {
              setQuery(e.target.value);
              setActive(0);
            }}
            onKeyDown={onKey}
            role="combobox"
            aria-expanded="true"
            aria-controls={`${id}-list`}
            aria-activedescendant={shown.length ? `${id}-${current}` : undefined}
            aria-autocomplete="list"
            aria-label={t("palette.title")}
            placeholder={t("palette.placeholder")}
            spellCheck={false}
            className="h-12 min-w-0 flex-1 bg-transparent text-[14px] text-ink placeholder:text-ink-faint focus:outline-none"
          />
        </div>
        <ul ref={list} id={`${id}-list`} role="listbox" aria-label={t("palette.title")} className="min-h-0 flex-1 overflow-y-auto p-1.5">
          {shown.length === 0 ? <li className="px-3 py-6 text-center text-[12px] text-ink-faint">{t("palette.none")}</li> : null}
          {shown.map((command, index) => {
            const header = command.group !== lastGroup ? command.group : null;
            lastGroup = command.group;
            const selected = index === current;
            return (
              <li key={command.id} role="presentation">
                {header ? (
                  <div role="presentation" className="px-3 pb-1 pt-2.5 text-[10.5px] font-semibold uppercase tracking-[0.08em] text-ink-faint">
                    {header}
                  </div>
                ) : null}
                <div
                  id={`${id}-${index}`}
                  data-index={index}
                  role="option"
                  aria-selected={selected}
                  onMouseMove={() => setActive(index)}
                  onClick={() => run(command)}
                  className={`flex cursor-default items-center gap-2.5 rounded-lg px-3 py-2 text-[13px] ${selected ? "bg-accent text-on-accent" : "text-ink"}`}
                >
                  <span className={`grid size-4 shrink-0 place-items-center ${selected ? "" : "text-ink-faint"}`}>{command.icon}</span>
                  <span className="min-w-0 flex-1 truncate">{command.label}</span>
                  {command.hint ? (
                    <span className={`shrink-0 truncate font-mono text-[11px] ${selected ? "opacity-80" : "text-ink-faint"}`}>{command.hint}</span>
                  ) : null}
                  {selected ? <CornerDownLeft aria-hidden className="size-3.5 shrink-0 opacity-80" strokeWidth={2} /> : null}
                </div>
              </li>
            );
          })}
        </ul>
      </div>
    </div>
  );
}
