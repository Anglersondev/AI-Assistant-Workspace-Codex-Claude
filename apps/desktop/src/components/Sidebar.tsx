import { PAGES, isMac, type PageId } from "../app/navigation";
import { useI18n } from "../i18n";
import { AppMark } from "./AppMark";

interface SidebarProps {
  current: PageId;
  onNavigate: (page: PageId) => void;
  version: string | null;
}

export function Sidebar({ current, onNavigate, version }: SidebarProps) {
  const { t } = useI18n();
  const modifier = isMac() ? "⌘" : "Ctrl+";
  return (
    <aside className="flex w-[248px] shrink-0 flex-col border-r border-line bg-sidebar">
      <div className="flex items-center gap-2.5 px-4 pt-5 pb-4">
        <AppMark className="size-8 shrink-0" />
        <div className="min-w-0 leading-tight">
          <div className="truncate text-[13px] font-semibold text-ink">AI Assistant Workspace</div>
          <div className="truncate text-[11px] text-ink-faint">{t("app.subtitle")}</div>
        </div>
      </div>

      <nav aria-label={t("nav.section")} className="flex-1 px-2">
        <div className="px-2 pt-2 pb-1.5 text-[11px] font-semibold uppercase tracking-[0.08em] text-ink-faint">
          {t("nav.section")}
        </div>
        <ul className="space-y-0.5">
          {PAGES.map((page, index) => {
            const active = page.id === current;
            const Icon = page.icon;
            return (
              <li key={page.id}>
                <button
                  type="button"
                  onClick={() => onNavigate(page.id)}
                  aria-current={active ? "page" : undefined}
                  title={`${t(page.label)} (${modifier}${index + 1})`}
                  className={`group flex w-full items-center gap-2.5 rounded-md px-2 py-1.5 text-left text-[13px] transition-colors ${
                    active ? "bg-surface-raised text-ink shadow-[0_0_0_1px_var(--line)]" : "text-ink-muted hover:bg-surface hover:text-ink"
                  }`}
                >
                  <Icon aria-hidden className={`size-4 ${active ? "text-accent" : "text-ink-faint group-hover:text-ink-muted"}`} strokeWidth={1.75} />
                  <span className="flex-1 truncate">{t(page.label)}</span>
                  <kbd className="font-mono text-[10px] text-ink-faint opacity-0 transition-opacity group-hover:opacity-100">
                    {modifier}
                    {index + 1}
                  </kbd>
                </button>
              </li>
            );
          })}
        </ul>
      </nav>

      <div className="border-t border-line px-4 py-3 text-[11px] text-ink-faint">
        {version ? t("footer.version", { version }) : " "}
      </div>
    </aside>
  );
}
