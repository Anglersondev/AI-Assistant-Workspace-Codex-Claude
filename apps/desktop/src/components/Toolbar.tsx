import { Maximize, PanelLeft, Palette, Search } from "lucide-react";
import { isMac, shortcutLabel } from "../app/navigation";
import { useI18n, type LanguagePreference } from "../i18n";
import type { AccentPreference, ThemePreference } from "../lib/preferences";
import { AccentPicker, LanguageSelect, ThemePicker } from "./AppearancePickers";
import { Popover, Row, Toggle } from "./Popover";

interface ToolbarProps {
  theme: ThemePreference;
  onTheme: (value: ThemePreference) => void;
  accent: AccentPreference;
  onAccent: (value: AccentPreference) => void;
  sidebar: boolean;
  onSidebar: (shown: boolean) => void;
  onFocus: () => void;
  language: LanguagePreference;
  onLanguage: (value: LanguagePreference) => void;
  onPalette?: () => void;
}

export function Toolbar({ theme, onTheme, accent, onAccent, sidebar, onSidebar, onFocus, language, onLanguage, onPalette }: ToolbarProps) {
  const { t } = useI18n();
  const mac = isMac();
  return (
    <div className="flex w-full items-center gap-2">
      <button
        type="button"
        aria-label={t(sidebar ? "shell.hideSidebar" : "shell.showSidebar")}
        title={`${t(sidebar ? "shell.hideSidebar" : "shell.showSidebar")} (${shortcutLabel("sidebar", mac)})`}
        aria-pressed={!sidebar}
        onClick={() => onSidebar(!sidebar)}
        className="grid size-7 place-items-center rounded-md text-ink-muted hover:text-ink"
      >
        <PanelLeft aria-hidden className="size-4" strokeWidth={1.75} />
      </button>
      <div className="flex flex-1 justify-center">
        {onPalette ? (
          <button
            type="button"
            onClick={onPalette}
            aria-label={t("palette.title")}
            aria-keyshortcuts={mac ? "Meta+K" : "Control+Shift+P"}
            className="inline-flex h-7 w-full max-w-[320px] items-center gap-2 rounded-md border border-line bg-canvas px-2.5 text-[12px] text-ink-faint hover:border-line-strong hover:text-ink-muted"
          >
            <Search aria-hidden className="size-3.5" strokeWidth={1.75} />
            <span className="flex-1 truncate text-left">{t("palette.search")}</span>
            <kbd className="font-mono text-[11px]">{shortcutLabel("palette", mac)}</kbd>
          </button>
        ) : null}
      </div>
      <button
        type="button"
        aria-label={t("shell.focus")}
        title={`${t("shell.focusHint")} (${shortcutLabel("focus", mac)})`}
        onClick={onFocus}
        className="grid size-7 place-items-center rounded-md text-ink-muted hover:text-ink"
      >
        <Maximize aria-hidden className="size-3.5" strokeWidth={1.75} />
      </button>
      <Popover label={t("theme.appearance")} icon={<Palette aria-hidden className="size-4" strokeWidth={1.75} />} width={320}>
        <Row label={t("theme.label")}>
          <ThemePicker value={theme} onChange={onTheme} />
        </Row>
        <Row label={t("theme.accent")}>
          <AccentPicker value={accent} onChange={onAccent} />
        </Row>
        <div className="space-y-2.5 border-t border-line pt-3">
          <Toggle checked={sidebar} onChange={onSidebar} label={t("shell.sidebar")} hint={shortcutLabel("sidebar", mac)} />
          <p className="text-[11px] leading-relaxed text-ink-faint">{t("theme.contrastHint")}</p>
        </div>
      </Popover>
      <label className="sr-only" htmlFor="language">
        {t("language.label")}
      </label>
      <LanguageSelect
        id="language"
        value={language}
        onChange={onLanguage}
        className="h-7 rounded-md border border-line bg-surface px-2 text-[12px] text-ink-muted hover:text-ink"
      />
    </div>
  );
}
