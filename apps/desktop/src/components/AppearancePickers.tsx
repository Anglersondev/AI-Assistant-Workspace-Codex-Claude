import { Check } from "lucide-react";
import { LANGUAGES, LANGUAGE_NAMES, useI18n, type LanguagePreference, type MessageKey } from "../i18n";
import { ACCENTS, THEMES, type AccentPreference, type ThemePreference } from "../lib/preferences";

export const THEME_LABELS: Record<ThemePreference, MessageKey> = {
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
  default: "#0c795e",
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

/** The four looks, each with a small picture of the window. */
export function ThemePicker({ value, onChange, columns = "grid-cols-4" }: { value: ThemePreference; onChange: (value: ThemePreference) => void; columns?: string }) {
  const { t } = useI18n();
  return (
    <div role="radiogroup" aria-label={t("theme.label")} className={`grid ${columns} gap-2`}>
      {THEMES.map((theme) => (
        <button
          key={theme}
          type="button"
          role="radio"
          aria-checked={value === theme}
          onClick={() => onChange(theme)}
          className={`space-y-1 rounded-lg p-1 text-center text-[11px] ${value === theme ? "text-ink ring-2 ring-accent" : "text-ink-muted hover:text-ink"}`}
        >
          <ThemePreview theme={theme} />
          <span className="block truncate">{t(THEME_LABELS[theme])}</span>
        </button>
      ))}
    </div>
  );
}

/** The app's green and the eight macOS accent colours. */
export function AccentPicker({ value, onChange }: { value: AccentPreference; onChange: (value: AccentPreference) => void }) {
  const { t } = useI18n();
  return (
    <div role="radiogroup" aria-label={t("theme.accent")} className="flex flex-wrap gap-2">
      {ACCENTS.map((accent) => (
        <button
          key={accent}
          type="button"
          role="radio"
          aria-checked={value === accent}
          aria-label={t(`accent.${accent}` as MessageKey)}
          title={t(`accent.${accent}` as MessageKey)}
          onClick={() => onChange(accent)}
          className="grid size-6 place-items-center rounded-full shadow-[inset_0_0_0_1px_rgba(0,0,0,0.15)]"
          style={{ background: ACCENT_SWATCH[accent] }}
        >
          {value === accent ? <Check aria-hidden className="size-3.5 text-white drop-shadow" strokeWidth={3} /> : null}
        </button>
      ))}
    </div>
  );
}

/** The ten interface languages, each in its own name, and "Automatic". */
export function LanguageSelect({ id, value, onChange, className }: { id: string; value: LanguagePreference; onChange: (value: LanguagePreference) => void; className: string }) {
  const { t } = useI18n();
  return (
    <select id={id} aria-label={t("language.label")} value={value} onChange={(event) => onChange(event.target.value as LanguagePreference)} className={className}>
      {LANGUAGES.map((code) => (
        <option key={code} value={code}>
          {LANGUAGE_NAMES[code]}
        </option>
      ))}
      <option value="auto">{t("language.auto")}</option>
    </select>
  );
}
