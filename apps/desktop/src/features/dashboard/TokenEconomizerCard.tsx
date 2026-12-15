import { Field, Panel } from "../../components/Panel";
import { StatusLabel } from "../../components/StatusDot";
import { Button, Notice } from "../../components/ui";
import { useI18n } from "../../i18n";
import type { TeView } from "../../lib/ipc";
import type { CheckRun } from "../../lib/useCheck";
import { pluginTone } from "../integrations/teView";

export function TokenEconomizerCard({ run, onOpenIntegrations }: { run: CheckRun<TeView | null>; onOpenIntegrations?: () => void }) {
  const { t } = useI18n();
  const view = run.value;
  const installed = view?.agents.filter((agent) => agent.plugin?.state === "installed") ?? [];
  const sources = [...new Set(installed.flatMap((agent) => agent.plugin?.state === "installed" && agent.plugin.source ? [agent.plugin.source] : []))];
  const unknown = view?.agents.some((agent) => agent.plugin?.state === "unknown");

  return (
    <Panel className="flex flex-col gap-3 p-4">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <h3 className="text-[14px] font-semibold text-ink">TokenEconomizer</h3>
        {run.status === "loading" ? (
          <StatusLabel tone="busy">{t("status.checking")}</StatusLabel>
        ) : installed.length > 0 ? (
          <StatusLabel tone="ok">{t("te.headInstalled", { count: installed.length, total: view!.agents.length })}</StatusLabel>
        ) : unknown ? (
          <StatusLabel tone="warn">{t("te.pluginUnknown")}</StatusLabel>
        ) : (
          <StatusLabel tone="idle">{t(view ? "te.headNone" : "status.notChecked")}</StatusLabel>
        )}
      </div>
      <p className="text-[11px] text-ink-faint">{t("account.label")}: {t("account.default")}</p>
      <dl className="text-[12px]">
        {view?.agents.map((agent) => {
          const { tone, label } = pluginTone(agent.plugin);
          return (
            <Field key={agent.agent} label={agent.agent === "codex" ? "Codex CLI" : "Claude Code"}>
              <span className="inline-flex items-center gap-2 font-sans" title={agent.plugin?.state === "unknown" ? agent.plugin.detail : undefined}>
                <StatusLabel tone={tone}>{t(label)}</StatusLabel>
                {agent.plugin?.state === "installed" && agent.plugin.version ? <code>{agent.plugin.version}</code> : null}
              </span>
            </Field>
          );
        })}
        <Field label={t("card.path")}>{sources.join(" · ") || "—"}</Field>
        <Field label="Python">{view?.python?.version ?? "—"}</Field>
      </dl>
      {run.status === "error" && run.reason !== "outside_app" ? <Notice tone="warn">{t("error.generic", { detail: run.detail })}</Notice> : null}
      {view && !view.python?.ok ? <Notice tone="warn">{t("te.pythonNeeded")}</Notice> : null}
      <div className="mt-auto border-t border-line pt-3 text-[12px] text-ink-faint">
        {onOpenIntegrations ? <Button onClick={onOpenIntegrations}>{t("nav.integrations")}</Button> : t("card.teSeeIntegrations")}
      </div>
    </Panel>
  );
}
