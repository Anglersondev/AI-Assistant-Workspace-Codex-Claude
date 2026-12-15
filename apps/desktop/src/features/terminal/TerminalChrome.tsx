import { Columns2, Filter, LayoutGrid, Maximize, Maximize2, Minimize, Minus, PanelLeftClose, PanelLeftOpen, Plus, SlidersHorizontal, Square, X } from "lucide-react";
import type { ReactNode } from "react";
import { shortcutLabel } from "../../app/navigation";
import { Choice, Popover, Row, Toggle } from "../../components/Popover";
import { StatusDot } from "../../components/StatusDot";
import { useI18n, type MessageKey } from "../../i18n";
import type { Agent } from "../../lib/ipc";
import { isFiltering, NO_FILTER, type SessionFilter } from "./sessionFilter";
import {
  FONT_SIZE_MAX,
  FONT_SIZE_MIN,
  TERMINAL_THEMES,
  themeSwatch,
  type CursorStyle,
  type Layout,
  type TerminalFont,
  type TerminalPrefs,
  type TerminalTheme,
} from "./terminalPrefs";

const ICON = "size-3.5";

function IconButton({ label, onClick, pressed, children }: { label: string; onClick: () => void; pressed?: boolean; children: ReactNode }) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      aria-pressed={pressed}
      onClick={onClick}
      className={`grid size-7 place-items-center rounded-md ${pressed ? "bg-surface-raised text-ink shadow-[0_0_0_1px_var(--line)]" : "text-ink-muted hover:text-ink"}`}
    >
      {children}
    </button>
  );
}

const LAYOUTS: [Layout, MessageKey, typeof Square][] = [
  ["tabs", "term.layoutTabs", Square],
  ["columns", "term.layoutColumns", Columns2],
  ["grid", "term.layoutGrid", LayoutGrid],
];

export function LayoutPicker({ value, onChange }: { value: Layout; onChange: (layout: Layout) => void }) {
  const { t } = useI18n();
  return (
    <div role="group" aria-label={t("term.layout")} className="flex gap-0.5 rounded-md border border-line bg-canvas p-0.5">
      {LAYOUTS.map(([layout, key, Icon]) => (
        <IconButton key={layout} label={t(key)} pressed={value === layout} onClick={() => onChange(layout)}>
          <Icon aria-hidden className={ICON} strokeWidth={1.75} />
        </IconButton>
      ))}
    </div>
  );
}

export function FormToggle({ shown, onToggle }: { shown: boolean; onToggle: () => void }) {
  const { t } = useI18n();
  const Icon = shown ? PanelLeftClose : PanelLeftOpen;
  return (
    <IconButton label={t(shown ? "term.hideForm" : "term.showForm")} onClick={onToggle}>
      <Icon aria-hidden className={ICON} strokeWidth={1.75} />
    </IconButton>
  );
}

function cssVar(name: string) {
  return getComputedStyle(document.documentElement).getPropertyValue(name).trim();
}

const THEME_NAMES: Record<TerminalTheme, MessageKey> = {
  app: "term.themeApp",
  black: "term.themeBlack",
  light: "term.themeLight",
  graphite: "term.themeGraphite",
  midnight: "term.themeMidnight",
  forest: "term.themeForest",
  sand: "term.themeSand",
  contrast: "term.themeContrast",
};

/** Colours, font, size and cursor of the app's terminal. Changes apply at once. */
export function AppearanceMenu({ prefs, onChange }: { prefs: TerminalPrefs; onChange: (patch: Partial<TerminalPrefs>) => void }) {
  const { t } = useI18n();
  return (
    <Popover label={t("term.appearance")} icon={<SlidersHorizontal aria-hidden className={ICON} strokeWidth={1.75} />} width={340}>
      <TerminalAppearanceControls prefs={prefs} onChange={onChange} />
    </Popover>
  );
}

/** The controls of the terminal's look, shared by its menu and by Settings. */
export function TerminalAppearanceControls({ prefs, onChange }: { prefs: TerminalPrefs; onChange: (patch: Partial<TerminalPrefs>) => void }) {
  const { t } = useI18n();
  const appDark = typeof document !== "undefined" && document.documentElement.dataset.theme !== "light";
  const cursors: [CursorStyle, string][] = [
    ["block", t("term.cursorBlock")],
    ["bar", t("term.cursorBar")],
    ["underline", t("term.cursorUnderline")],
  ];
  const fonts: [TerminalFont, string][] = [
    ["system", t("term.fontSystem")],
    ["menlo", "Menlo"],
    ["monaco", "Monaco"],
    ["courier", "Courier New"],
  ];

  return (
    <>
      <Row label={t("term.theme")}>
        <div role="radiogroup" aria-label={t("term.theme")} className="grid grid-cols-4 gap-2">
          {TERMINAL_THEMES.map((theme) => {
            const swatch = themeSwatch(theme, appDark, cssVar);
            return (
              <button
                key={theme}
                type="button"
                role="radio"
                aria-checked={prefs.theme === theme}
                onClick={() => onChange({ theme })}
                className={`space-y-1 rounded-lg p-1 text-center text-[11px] ${prefs.theme === theme ? "text-ink ring-2 ring-accent" : "text-ink-muted hover:text-ink"}`}
              >
                <span className="block h-10 rounded-md border border-line px-1.5 pt-1 text-left font-mono text-[9px] leading-tight" style={{ background: swatch.background, color: swatch.foreground }}>
                  $ ai
                  <span className="mt-1 flex gap-0.5">
                    {swatch.samples.map((color) => (
                      <span key={color} className="size-1.5 rounded-full" style={{ background: color }} />
                    ))}
                  </span>
                </span>
                <span className="line-clamp-2 block leading-tight">{t(THEME_NAMES[theme])}</span>
              </button>
            );
          })}
        </div>
      </Row>
      <Row label={t("term.font")}>
        <select
          aria-label={t("term.font")}
          value={prefs.font}
          onChange={(e) => onChange({ font: e.target.value as TerminalFont })}
          className="h-8 w-full rounded-md border border-line bg-canvas px-2 text-[12px] text-ink"
        >
          {fonts.map(([font, name]) => (
            <option key={font} value={font}>
              {name}
            </option>
          ))}
        </select>
      </Row>
      <Row label={t("term.fontSize")}>
        <div className="flex items-center gap-2">
          <IconButton label={t("term.smaller")} onClick={() => onChange({ fontSize: Math.max(FONT_SIZE_MIN, prefs.fontSize - 1) })}>
            <Minus aria-hidden className={ICON} strokeWidth={1.75} />
          </IconButton>
          <output className="w-10 text-center font-mono text-[13px] text-ink">{prefs.fontSize}</output>
          <IconButton label={t("term.larger")} onClick={() => onChange({ fontSize: Math.min(FONT_SIZE_MAX, prefs.fontSize + 1) })}>
            <Plus aria-hidden className={ICON} strokeWidth={1.75} />
          </IconButton>
        </div>
      </Row>
      <Row label={t("term.cursor")}>
        <Choice label={t("term.cursor")} value={prefs.cursor} options={cursors} onChange={(cursor) => onChange({ cursor })} />
      </Row>
      <Toggle checked={prefs.blink} onChange={(blink) => onChange({ blink })} label={t("term.blink")} />
    </>
  );
}

export function FocusButton({ on, onToggle }: { on: boolean; onToggle: () => void }) {
  const { t } = useI18n();
  const Icon = on ? Minimize : Maximize;
  return (
    <IconButton label={`${t(on ? "shell.focusExit" : "shell.focus")} (${shortcutLabel("focus")})`} pressed={on} onClick={onToggle}>
      <Icon aria-hidden className={ICON} strokeWidth={1.75} />
    </IconButton>
  );
}

/** Which sessions the tabs and panes show. Hidden sessions keep running. */
export function FilterMenu({
  filter,
  onChange,
  agents,
  accounts,
  projects,
  shown,
  total,
}: {
  filter: SessionFilter;
  onChange: (filter: SessionFilter) => void;
  agents: [Agent, string][];
  accounts: [string, string][];
  projects: [string, string][];
  shown: number;
  total: number;
}) {
  const { t } = useI18n();
  const active = isFiltering(filter);
  const select = (label: string, all: string, value: string, options: [string, string][], change: (value: string) => void) => (
    <Row label={label}>
      <select aria-label={label} value={value} onChange={(e) => change(e.target.value)} className="h-8 w-full rounded-md border border-line bg-canvas px-2 text-[12px] text-ink">
        <option value="all">{all}</option>
        {options.map(([option, text]) => (
          <option key={option} value={option}>
            {text}
          </option>
        ))}
      </select>
    </Row>
  );
  return (
    <div className="flex items-center gap-1">
      {active ? (
        <span className="rounded-full bg-accent-soft px-2 py-0.5 font-mono text-[11px] text-accent" aria-live="polite">
          {t("filter.count", { shown, total })}
        </span>
      ) : null}
      <Popover label={t("filter.label")} icon={<Filter aria-hidden className={ICON} strokeWidth={1.75} />} width={260}>
        <Row label={t("filter.agent")}>
          <Choice
            label={t("filter.agent")}
            value={filter.agent}
            options={[["all", t("filter.allAgents")], ...agents] as [SessionFilter["agent"], string][]}
            onChange={(agent) => onChange({ ...filter, agent })}
          />
        </Row>
        {accounts.length > 1 ? select(t("filter.account"), t("filter.allAccounts"), filter.account, accounts, (account) => onChange({ ...filter, account })) : null}
        {projects.length > 1 ? select(t("filter.project"), t("filter.allProjects"), filter.project, projects, (project) => onChange({ ...filter, project })) : null}
        <Toggle checked={filter.running} onChange={(running) => onChange({ ...filter, running })} label={t("filter.running")} />
        {active ? (
          <button type="button" onClick={() => onChange(NO_FILTER)} className="h-7 w-full rounded-md border border-line text-[12px] text-ink hover:border-line-strong">
            {t("filter.clear")}
          </button>
        ) : null}
      </Popover>
    </div>
  );
}

/** A small coloured label with the account's name. */
/**
 * The account a session runs as. In a narrow tab (`collapsible`) only the dot
 * stays, so the title keeps the room; the name is still read out and shown on hover.
 */
export function AccountChip({ name, color, collapsible = false }: { name: string; color: string; collapsible?: boolean }) {
  return (
    <span
      title={name}
      className={`inline-flex max-w-[120px] shrink-0 items-center gap-1 rounded-full px-1.5 py-px text-[10px] font-medium ${collapsible ? "@max-[11rem]:px-1" : ""}`}
      style={{ color: `var(--account-${color})`, background: `color-mix(in srgb, var(--account-${color}) 14%, transparent)` }}
    >
      <span aria-hidden className="size-1.5 shrink-0 rounded-full" style={{ background: `var(--account-${color})` }} />
      <span className={`truncate ${collapsible ? "@max-[11rem]:sr-only" : ""}`}>{name}</span>
    </span>
  );
}

/** One session in the side-by-side or grid layouts. */
export function Pane({
  title,
  badge,
  running,
  active,
  onFocus,
  onMaximize,
  onClose,
  footer,
  children,
}: {
  title: string;
  badge?: ReactNode;
  running: boolean;
  active: boolean;
  onFocus: () => void;
  onMaximize: () => void;
  onClose: () => void;
  footer?: ReactNode;
  children: ReactNode;
}) {
  const { t } = useI18n();
  return (
    <section
      aria-label={title}
      onMouseDown={onFocus}
      className={`flex min-h-0 min-w-0 flex-col overflow-hidden rounded-lg border ${active ? "border-accent" : "border-line"} bg-surface`}
    >
      <header className="flex items-center justify-between gap-2 border-b border-line px-2 py-1">
        <span className="flex min-w-0 items-center gap-2 truncate text-[12px] text-ink">
          <StatusDot tone={running ? "ok" : "idle"} />
          <span className="truncate">{title}</span>
          {badge}
        </span>
        <span className="flex shrink-0 items-center">
          <IconButton label={t("term.maximize")} onClick={onMaximize}>
            <Maximize2 aria-hidden className="size-3" strokeWidth={1.75} />
          </IconButton>
          <IconButton label={t("term.close")} onClick={onClose}>
            <X aria-hidden className="size-3.5" strokeWidth={1.75} />
          </IconButton>
        </span>
      </header>
      <div className="min-h-0 flex-1">{children}</div>
      {footer}
    </section>
  );
}
