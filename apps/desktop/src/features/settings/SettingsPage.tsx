import { Construction, Heart, SquareArrowOutUpRight } from "lucide-react";
import { useState } from "react";
import { AppMark } from "../../components/AppMark";
import { Panel, SectionTitle } from "../../components/Panel";
import { useI18n } from "../../i18n";
import { ipc, type AppLink } from "../../lib/ipc";

/** Shown under the link it belongs to; the address itself lives in the backend. */
const LINK_TEXT: Record<AppLink, string> = { website: "anglerson.com.br", donate: "pixgg.com/Anglerson" };

export function SettingsPage({ version, openLink = ipc.openLink }: { version: string | null; openLink?: (link: AppLink) => Promise<void> }) {
  const { t } = useI18n();
  const [failed, setFailed] = useState(false);
  const open = (link: AppLink) => {
    setFailed(false);
    openLink(link).catch(() => setFailed(true));
  };

  return (
    <div className="mx-auto max-w-[1120px]">
      <h1 className="text-[22px] font-semibold tracking-tight text-ink">{t("nav.settings")}</h1>

      <Panel className="mt-6 flex items-start gap-3 p-5">
        <Construction aria-hidden className="mt-0.5 size-4 text-ink-faint" strokeWidth={1.75} />
        <div>
          <div className="text-[13px] font-medium text-ink">{t("placeholder.title")}</div>
          <p className="mt-1 max-w-[64ch] leading-relaxed text-ink-muted">{t("placeholder.settings")}</p>
        </div>
      </Panel>

      <div className="mt-8">
        <SectionTitle>{t("about.title")}</SectionTitle>
        <Panel className="p-6">
          <div className="flex items-center gap-4">
            <AppMark className="size-14 shrink-0" />
            <div className="min-w-0">
              <div className="text-[17px] font-semibold tracking-tight text-ink">AI Assistant Workspace</div>
              <div className="text-ink-muted">{t("app.subtitle")}</div>
              <div className="mt-0.5 font-mono text-[11px] text-ink-faint">{version ? t("footer.version", { version }) : " "}</div>
            </div>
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
