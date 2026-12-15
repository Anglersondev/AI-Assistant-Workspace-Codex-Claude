import { FolderOpen, Heart, RefreshCw, SquareArrowOutUpRight } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { isMac, PAGES, pageShortcutLabel, shortcutLabel } from "../../app/navigation";
import { AccentPicker, LanguageSelect, ThemePicker } from "../../components/AppearancePickers";
import { AppMark } from "../../components/AppMark";
import { Panel, SectionTitle } from "../../components/Panel";
import { Choice, Toggle } from "../../components/Popover";
import { Button, Notice } from "../../components/ui";
import { useI18n, type LanguagePreference } from "../../i18n";
import { describeError } from "../../lib/errors";
import { agentIpc, ipc, type AppLink, type ExternalTerminal } from "../../lib/ipc";
import { diagnosticsIpc } from "../../lib/diagnosticsIpc";
import type { AccentPreference, ThemePreference } from "../../lib/preferences";
import { TerminalAppearanceControls } from "../terminal/TerminalChrome";
import { loadPrefs, savePrefs, type TerminalPrefs } from "../terminal/terminalPrefs";

/** Shown under the link it belongs to; the address itself lives in the backend. */
const LINK_TEXT = { website: "anglerson.com.br", donate: "pixgg.com/Anglerson" } as const;

export interface AppearanceSettings {
  theme: ThemePreference;
  onTheme: (value: ThemePreference) => void;
  accent: AccentPreference;
  onAccent: (value: AccentPreference) => void;
  sidebar: boolean;
  onSidebar: (shown: boolean) => void;
  language: LanguagePreference;
  onLanguage: (value: LanguagePreference) => void;
  /** Forgets every interface preference and applies the defaults. */
  onReset: () => void;
}

interface SettingsPageProps {
  version: string | null;
  dataDir?: string | null;
  appearance?: AppearanceSettings;
  onOpenDiagnostics?: () => void;
  /** Opens the import of version 1's projects and preferences. */
  onImportV1?: () => void;
  openLink?: (link: AppLink) => Promise<void>;
  revealData?: () => Promise<void>;
  loadExternal?: () => Promise<ExternalTerminal | null>;
}

function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section>
      <SectionTitle>{title}</SectionTitle>
      <Panel className="divide-y divide-line">{children}</Panel>
    </section>
  );
}

/** One setting: its name and explanation on the left, the control on the right. */
function Setting({ label, hint, children, stacked = false }: { label: string; hint?: ReactNode; children: ReactNode; stacked?: boolean }) {
  return (
    <div className={`gap-x-8 gap-y-3 px-5 py-4 ${stacked ? "space-y-3" : "flex flex-wrap items-center justify-between"}`}>
      <div className="min-w-[220px] max-w-[52ch] flex-1">
        <div className="text-[13px] font-medium text-ink">{label}</div>
        {hint ? <div className="mt-0.5 text-[12px] leading-relaxed text-ink-faint">{hint}</div> : null}
      </div>
      <div className={stacked ? "" : "shrink-0"}>{children}</div>
    </div>
  );
}

export function SettingsPage({
  version,
  dataDir = null,
  appearance,
  onOpenDiagnostics,
  onImportV1,
  openLink = ipc.openLink,
  revealData = diagnosticsIpc.revealData,
  loadExternal = agentIpc.external,
}: SettingsPageProps) {
  const { t } = useI18n();
  const mac = isMac();
  const [failed, setFailed] = useState(false);
  const [message, setMessage] = useState<{ tone: "ok" | "bad"; text: string } | null>(null);
  const [confirmReset, setConfirmReset] = useState(false);
  const [terminal, setTerminal] = useState<TerminalPrefs>(loadPrefs);
  const [external, setExternal] = useState<ExternalTerminal | null>(null);

  useEffect(() => {
    let current = true;
    loadExternal().then(
      (found) => current && setExternal(found),
      () => current && setExternal(null),
    );
    return () => {
      current = false;
    };
  }, [loadExternal]);

  const changeTerminal = (patch: Partial<TerminalPrefs>) => {
    setTerminal((previous) => {
      const next = { ...previous, ...patch };
      savePrefs(next);
      return next;
    });
  };
  const open = (link: AppLink) => {
    setFailed(false);
    openLink(link).catch(() => setFailed(true));
  };
  const reveal = () => {
    setMessage(null);
    revealData().catch((error) => setMessage({ tone: "bad", text: describeError(t, error) }));
  };
  const reset = () => {
    appearance?.onReset();
    setTerminal(loadPrefs());
    setConfirmReset(false);
    setMessage({ tone: "ok", text: t("settings.resetDone") });
  };

  const shortcuts: [string, string][] = [
    [t("settings.shortcutPalette"), shortcutLabel("palette", mac)],
    [t("settings.shortcutPages"), `${pageShortcutLabel(PAGES[0]!.id, mac)} … ${pageShortcutLabel(PAGES[PAGES.length - 1]!.id, mac)}`],
    [t("nav.settings"), shortcutLabel("settings", mac)],
    [t("shell.sidebar"), shortcutLabel("sidebar", mac)],
    [t("shell.focus"), shortcutLabel("focus", mac)],
  ];

  return (
    <div className="mx-auto max-w-[1120px] space-y-7">
      <h1 className="text-[22px] font-semibold tracking-tight text-ink">{t("nav.settings")}</h1>

      {message ? <Notice tone={message.tone}>{message.text}</Notice> : null}

      {appearance ? (
        <Section title={t("theme.appearance")}>
          <Setting label={t("theme.label")} hint={t("theme.contrastHint")} stacked>
            <div className="max-w-[520px]">
              <ThemePicker value={appearance.theme} onChange={appearance.onTheme} />
            </div>
          </Setting>
          <Setting label={t("theme.accent")}>
            <AccentPicker value={appearance.accent} onChange={appearance.onAccent} />
          </Setting>
          <Setting label={t("shell.sidebar")} hint={shortcutLabel("sidebar", mac)}>
            <div className="w-[220px]">
              <Toggle checked={appearance.sidebar} onChange={appearance.onSidebar} label={t(appearance.sidebar ? "settings.shown" : "settings.hidden")} />
            </div>
          </Setting>
          <Setting label={t("language.label")} hint={t("settings.languageHint")}>
            <LanguageSelect
              id="settings-language"
              value={appearance.language}
              onChange={appearance.onLanguage}
              className="h-8 min-w-[200px] rounded-md border border-line bg-canvas px-2 text-[12px] text-ink"
            />
          </Setting>
        </Section>
      ) : null}

      <Section title={t("nav.terminal")}>
        {external ? (
          <Setting label={t("settings.openSessions")} hint={t("settings.openSessionsHint")}>
            <Choice
              label={t("term.openIn")}
              value={terminal.openIn}
              onChange={(openIn) => changeTerminal({ openIn })}
              options={[
                ["app", t("term.openApp")],
                ["system", external.name],
              ]}
            />
          </Setting>
        ) : null}
        <Setting label={t("term.appearance")} hint={t("settings.terminalHint")} stacked>
          <div className="max-w-[520px] space-y-3.5">
            <TerminalAppearanceControls prefs={terminal} onChange={changeTerminal} />
          </div>
        </Setting>
      </Section>

      <Section title={t("settings.shortcuts")}>
        <dl className="grid grid-cols-1 gap-x-10 px-5 py-3 md:grid-cols-2">
          {shortcuts.map(([label, keys]) => (
            <div key={label} className="flex items-center justify-between gap-3 py-1.5">
              <dt className="text-ink-muted">{label}</dt>
              <dd>
                <kbd className="rounded border border-line bg-canvas px-1.5 py-0.5 font-mono text-[11px] text-ink">{keys}</kbd>
              </dd>
            </div>
          ))}
        </dl>
        <p className="px-5 py-2.5 text-[12px] text-ink-faint">{t("settings.shortcutsHint")}</p>
      </Section>

      <Section title={t("settings.privacy")}>
        <ul className="list-disc space-y-1.5 py-4 pl-10 pr-5 text-[12.5px] leading-relaxed text-ink-muted marker:text-ink-faint">
          <li>{t("settings.privacyTelemetry")}</li>
          <li>{t("settings.privacyNetwork")}</li>
          <li>{t("settings.privacyCredentials")}</li>
        </ul>
        <Setting label={t("settings.dataFolder")} hint={<span className="selectable font-mono [overflow-wrap:anywhere]">{dataDir ?? "—"}</span>}>
          <Button onClick={reveal} disabled={!dataDir}>
            <FolderOpen aria-hidden className="size-3.5" strokeWidth={1.75} />
            {t("diag.showFolder")}
          </Button>
        </Setting>
        {appearance ? (
          <Setting label={t("settings.reset")} hint={t("settings.resetHint")}>
            {confirmReset ? (
              <span className="flex gap-2">
                <Button onClick={() => setConfirmReset(false)}>{t("change.cancel")}</Button>
                <Button variant="danger" onClick={reset}>
                  {t("settings.resetConfirm")}
                </Button>
              </span>
            ) : (
              <Button onClick={() => setConfirmReset(true)}>{t("settings.reset")}</Button>
            )}
          </Setting>
        ) : null}
      </Section>

      {onImportV1 ? (
        <Section title={t("mig.section")}>
          <Setting label={t("mig.settingsRow")} hint={t("mig.settingsHint")}>
            <Button onClick={onImportV1}>{t("mig.settingsButton")}</Button>
          </Setting>
        </Section>
      ) : null}

      <div>
        <SectionTitle>{t("about.title")}</SectionTitle>
        <Panel className="p-6">
          <div className="flex flex-wrap items-center gap-4">
            <AppMark className="size-14 shrink-0" />
            <div className="min-w-0 flex-1">
              <div className="text-[17px] font-semibold tracking-tight text-ink">AI Assistant Workspace</div>
              <div className="text-ink-muted">{t("app.subtitle")}</div>
              <div className="mt-0.5 font-mono text-[11px] text-ink-faint">{version ? t("footer.version", { version }) : " "}</div>
            </div>
            {onOpenDiagnostics ? (
              <Button onClick={onOpenDiagnostics}>
                <RefreshCw aria-hidden className="size-3.5" strokeWidth={1.75} />
                {t("diag.checkAll")}
              </Button>
            ) : null}
          </div>

          <div className="mt-5 flex flex-wrap items-center gap-x-6 gap-y-3 border-t border-line pt-5">
            <div className="min-w-0">
              <div className="text-ink">{t("about.developedBy", { name: "Anglerson" })}</div>
              <button
                type="button"
                onClick={() => open("website")}
                className="mt-0.5 inline-flex items-center gap-1 text-[12px] text-accent hover:underline"
              >
                {LINK_TEXT.website}
                <SquareArrowOutUpRight aria-hidden className="size-3" strokeWidth={2} />
              </button>
            </div>
            <div className="ml-auto flex items-center gap-3">
              <p className="max-w-[34ch] text-right text-[12px] leading-relaxed text-ink-muted">{t("about.donateText")}</p>
              <button
                type="button"
                onClick={() => open("donate")}
                title={LINK_TEXT.donate}
                className="inline-flex h-8 shrink-0 items-center gap-1.5 rounded-md bg-accent px-3 text-[12px] font-semibold text-on-accent hover:opacity-90"
              >
                <Heart aria-hidden className="size-3.5" strokeWidth={2.25} />
                {t("about.donate")}
              </button>
            </div>
          </div>

          {failed ? (
            <p role="alert" className="mt-4 rounded-md border border-bad/40 bg-bad/10 px-3 py-2 text-[12px] text-ink">
              {t("about.openFailed")}
            </p>
          ) : null}

          <p className="mt-5 text-[11px] text-ink-faint">{t("about.license")}</p>
        </Panel>
      </div>
    </div>
  );
}
