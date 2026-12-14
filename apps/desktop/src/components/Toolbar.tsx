import { Check, Maximize, PanelLeft, Palette } from "lucide-react";
import { isMac, shortcutLabel } from "../app/navigation";
import { LANGUAGES, LANGUAGE_NAMES, useI18n, type LanguagePreference, type MessageKey } from "../i18n";
import { ACCENTS, THEMES, type AccentPreference, type ThemePreference } from "../lib/preferences";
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
}

const THEME_LABELS: Record<ThemePreference, MessageKey> = {
  system: "theme.system",
  light: "theme.light",
  dark: "theme.dark",
  black: "theme.black",
};

/** Window, sidebar and content colours of each look, for the small previews. */
const PREVIEW: Record<Exclude<ThemePreference, "system">, [string, string, string]> = {
  light: ["#f7f7f8", "#efeff1", "#ffffff"],
  dark: ["#0e0f11", "#0a0b0c", "#1b1d21"],
  black: ["#000000", "#000000", "#141416"],
};

/** The accent each choice shows in the picker (the light variant). */
export const ACCENT_SWATCH: Record<AccentPreference, string> = {
  default: "#10a37f",
  blue: "#007aff",
  purple: "#af52de",
  pink: "#ff2d55",
  red: "#ff3b30",
  orange: "#ff9500",
  yellow: "#ffcc00",
  green: "#28cd41",
  graphite: "#8e8e93",
};

function ThemePreview({ theme }: { theme: ThemePreference }) {
  if (theme === "system") {
    return (
      <span className="flex h-9 w-full overflow-hidden rounded-md border border-line">
        <ThemeHalf colors={PREVIEW.light} />
        <ThemeHalf colors={PREVIEW.dark} />
      </span>
    );
  }
  return (
    <span className="flex h-9 w-full overflow-hidden rounded-md border border-line">
      <ThemeHalf colors={PREVIEW[theme]} />
    </span>
  );
}

function ThemeHalf({ colors: [canvas, sidebar, card] }: { colors: [string, string, string] }) {
  return (
    <span className="flex flex-1" style={{ background: canvas }}>
      <span className="w-1/3" style={{ background: sidebar }} />
      <span className="m-1.5 flex-1 rounded-sm" style={{ background: card }}>
        <span className="mt-1 ml-1 block h-1 w-3 rounded-full bg-accent" />
      </span>
    </span>
  );
}

export function Toolbar({ theme, onTheme, accent, onAccent, sidebar, onSidebar, onFocus, language, onLanguage }: ToolbarProps) {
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
      <div className="flex-1" />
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
          <div role="radiogroup" aria-label={t("theme.label")} className="grid grid-cols-4 gap-2">
            {THEMES.map((value) => (
              <button
                key={value}
                type="button"
                role="radio"
                aria-checked={theme === value}
                onClick={() => onTheme(value)}
                className={`space-y-1 rounded-lg p-1 text-center text-[11px] ${theme === value ? "text-ink ring-2 ring-accent" : "text-ink-muted hover:text-ink"}`}
              >
                <ThemePreview theme={value} />
                <span className="block truncate">{t(THEME_LABELS[value])}</span>
              </button>
            ))}
          </div>
        </Row>
        <Row label={t("theme.accent")}>
          <div role="radiogroup" aria-label={t("theme.accent")} className="flex flex-wrap gap-2">
            {ACCENTS.map((value) => (
              <button
                key={value}
                type="button"
                role="radio"
                aria-checked={accent === value}
                aria-label={t(`accent.${value}` as MessageKey)}
                title={t(`accent.${value}` as MessageKey)}
                onClick={() => onAccent(value)}
                className="grid size-6 place-items-center rounded-full shadow-[inset_0_0_0_1px_rgba(0,0,0,0.15)]"
                style={{ background: ACCENT_SWATCH[value] }}
              >
                {accent === value ? <Check aria-hidden className="size-3.5 text-white drop-shadow" strokeWidth={3} /> : null}
              </button>
            ))}
          </div>
        </Row>
        <div className="space-y-2.5 border-t border-line pt-3">
          <Toggle checked={sidebar} onChange={onSidebar} label={t("shell.sidebar")} hint={shortcutLabel("sidebar", mac)} />
          <p className="text-[11px] leading-relaxed text-ink-faint">{t("theme.contrastHint")}</p>
        </div>
      </Popover>
      <label className="sr-only" htmlFor="language">
        {t("language.label")}
      </label>
      <select
        id="language"
        value={language}
        onChange={(event) => onLanguage(event.target.value as LanguagePreference)}
        className="h-7 rounded-md border border-line bg-surface px-2 text-[12px] text-ink-muted hover:text-ink"
      >
        {LANGUAGES.map((code) => (
          <option key={code} value={code}>
            {LANGUAGE_NAMES[code]}
          </option>
        ))}
        <option value="auto">{t("language.auto")}</option>
      </select>
    </div>
  );
}
