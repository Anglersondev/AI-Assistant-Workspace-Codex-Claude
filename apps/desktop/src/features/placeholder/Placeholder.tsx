import { Construction } from "lucide-react";
import { Panel } from "../../components/Panel";
import { useI18n, type MessageKey } from "../../i18n";

/** Shown for sections that are not built yet. Says so plainly; no mock data. */
export function Placeholder({ title, body }: { title: MessageKey; body: MessageKey }) {
  const { t } = useI18n();
  return (
    <div className="mx-auto max-w-[1120px]">
      <h1 className="text-[22px] font-semibold tracking-tight text-ink">{t(title)}</h1>
      <Panel className="mt-6 flex items-start gap-3 p-5">
        <Construction aria-hidden className="mt-0.5 size-4 text-ink-faint" strokeWidth={1.75} />
        <div>
          <div className="text-[13px] font-medium text-ink">{t("placeholder.title")}</div>
          <p className="mt-1 max-w-[64ch] leading-relaxed text-ink-muted">{t(body)}</p>
        </div>
      </Panel>
    </div>
  );
}
