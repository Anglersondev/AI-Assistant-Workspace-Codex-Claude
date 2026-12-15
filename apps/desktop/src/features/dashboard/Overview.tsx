import { RefreshCw, Star } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { Panel, SectionTitle } from "../../components/Panel";
import { StatusLabel, type Tone } from "../../components/StatusDot";
import { useI18n, type MessageKey } from "../../i18n";
import { agentIpc, ipc, rtkIpc, teIpc, type Agent, type AgentAuth, type AuthStatus, type Probe, type RtkStatus, type TeView, type ToolName } from "../../lib/ipc";
import { relativeTime } from "../../lib/format";
import { useCheck, type CheckRun } from "../../lib/useCheck";
import { projectsIpc, type ListedProject } from "../../lib/workspaceIpc";
import { formatCount, formatPercent, hookTone } from "../integrations/rtkView";
import { probeTone, ToolCard } from "./ToolCard";
import { TokenEconomizerCard } from "./TokenEconomizerCard";

const NO_PROBES: Probe[] = [];
const NO_AUTH: AgentAuth[] = [];
const checkDefaultTokenEconomizer = () => teIpc.view(null);

export function authTone(auth: AuthStatus): { tone: Tone; label: MessageKey } {
  switch (auth.state) {
    case "signed_in":
      return { tone: "ok", label: auth.method ? "auth.signedInWith" : "auth.signedIn" };
    case "signed_out":
      return { tone: "warn", label: "auth.signedOut" };
    case "unknown":
      return { tone: "idle", label: "auth.unknown" };
  }
}

function SignIn({ agent, run }: { agent: Agent; run: CheckRun<AgentAuth[]> }) {
  const { t } = useI18n();
  const auth = run.value.find((entry) => entry.agent === agent)?.auth;
  if (!auth) {
    const key: MessageKey = run.status === "loading" ? "status.checking" : run.status === "error" ? "status.notChecked" : "status.missing";
    return <span className="font-sans text-ink-faint">{run.status === "ready" ? "—" : t(key)}</span>;
  }
  const { tone, label } = authTone(auth);
  const text = t(label, { method: auth.method ?? "" });
  return (
    <span className="inline-flex items-center gap-1.5 font-sans" title={auth.detail || undefined}>
      <StatusLabel tone={tone}>{text}</StatusLabel>
    </span>
  );
}

function RtkHooks({ run }: { run: CheckRun<RtkStatus | null> }) {
  const { t } = useI18n();
  const hooks = run.value?.hooks ?? [];
  if (hooks.length === 0) {
    return <span className="font-sans text-ink-faint">{run.status === "loading" ? t("status.checking") : "—"}</span>;
  }
  return (
    <span className="inline-flex flex-wrap justify-end gap-x-3 font-sans">
      {(["claude", "codex"] as const).map((agent) => {
        const hook = hooks.find((h) => h.agent === agent);
        if (!hook) return null;
        const { tone, label } = hookTone(hook.state);
        return (
          <StatusLabel key={agent} tone={tone}>
            {agent === "claude" ? "Claude" : "Codex"}: {t(label)}
          </StatusLabel>
        );
      })}
    </span>
  );
}

interface OverviewProps {
  check?: () => Promise<Probe[]>;
  checkAuth?: () => Promise<AgentAuth[]>;
  checkRtk?: () => Promise<RtkStatus>;
  checkTe?: () => Promise<TeView>;
  listProjects?: () => Promise<ListedProject[]>;
  onOpenProject?: (path: string) => void;
  onOpenInstructions?: () => void;
  onOpenIntegrations?: () => void;
  /** Shown under the title, such as the offer to import version 1's data. */
  banner?: ReactNode;
}

export function Overview({ check = ipc.probeTools, checkAuth = agentIpc.auth, checkRtk = rtkIpc.status, checkTe = checkDefaultTokenEconomizer, listProjects = projectsIpc.list, onOpenProject, onOpenInstructions, onOpenIntegrations, banner }: OverviewProps) {
  const { t, language } = useI18n();
  const [recents, setRecents] = useState<ListedProject[] | null>(null);
  useEffect(() => {
    let current = true;
    listProjects().then(
      (list) => current && setRecents(list.filter((p) => p.exists).slice(0, 6)),
      () => current && setRecents([]),
    );
    return () => {
      current = false;
    };
  }, [listProjects]);
  const { run, refresh: refreshProbes } = useCheck(check, NO_PROBES);
  const { run: authRun, refresh: refreshAuth } = useCheck(checkAuth, NO_AUTH);
  const { run: rtkRun, refresh: refreshRtk } = useCheck<RtkStatus | null>(checkRtk, null);
  const { run: teRun, refresh: refreshTe } = useCheck<TeView | null>(checkTe, null);
  const refresh = () => Promise.all([refreshProbes(), refreshAuth(), refreshRtk(), refreshTe()]);
  const rtkSavings = rtkRun.value?.savings?.summary;
  const loading = run.status === "loading" || teRun.status === "loading" || authRun.status === "loading" || rtkRun.status === "loading";
  const probes = run.value;
  const byTool = (tool: ToolName) => probes.find((probe) => probe.tool === tool);
  const checkedAt = run.status === "ready" && probes[0]
    ? new Date(probes[0].checked_at * 1000).toLocaleTimeString(language, { hour: "2-digit", minute: "2-digit" })
    : null;
  const signIn = (agent: Agent): { label: MessageKey; value: ReactNode }[] => [
    { label: "card.login", value: <SignIn agent={agent} run={authRun} /> },
  ];

  return (
    <div className="mx-auto max-w-[1120px] space-y-7">
      <header className="flex items-end justify-between gap-4">
        <div>
          <h1 className="text-[22px] font-semibold tracking-tight text-ink">{t("nav.overview")}</h1>
          <p className="mt-1 text-ink-muted">{t("overview.subtitle")}</p>
        </div>
        <div className="flex items-center gap-3">
          <span aria-live="polite" className="text-[12px] text-ink-faint">
            {loading ? t("overview.checking") : checkedAt ? t("overview.checkedAt", { time: checkedAt }) : ""}
          </span>
          <button
            type="button"
            onClick={() => void refresh()}
            disabled={loading}
            className="inline-flex h-8 items-center gap-1.5 rounded-md border border-line bg-surface px-3 text-[12px] font-medium text-ink hover:border-line-strong disabled:opacity-60"
          >
            <RefreshCw aria-hidden className={`size-3.5 ${loading ? "animate-spin" : ""}`} strokeWidth={1.75} />
            {t("overview.refresh")}
          </button>
        </div>
      </header>

      {banner}

      {run.status === "error" ? (
        <div role="alert" className="rounded-lg border border-warn/40 bg-warn/10 px-4 py-3 text-[13px] text-ink">
          {run.reason === "outside_app" ? t("error.outsideApp") : t("error.generic", { detail: run.detail })}
        </div>
      ) : null}

      <section>
        <SectionTitle>{t("overview.agents")}</SectionTitle>
        <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
          <ToolCard name="Codex CLI" probe={byTool("codex")} loading={loading} rows={signIn("codex")} />
          <ToolCard name="Claude Code" probe={byTool("claude")} loading={loading} rows={signIn("claude")} />
        </div>
      </section>

      <section>
        <SectionTitle aside={onOpenInstructions ? (
          <button type="button" onClick={onOpenInstructions} className="text-[12px] font-medium text-accent hover:underline">
            {t("nav.instructions")}
          </button>
        ) : undefined}>
          {t("overview.integrations")}
        </SectionTitle>
        <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
          <ToolCard
            name="RTK"
            probe={byTool("rtk")}
            loading={loading}
            rows={[{ label: "card.hooks", value: <RtkHooks run={rtkRun} /> }]}
            note={rtkRun.value?.identity?.state === "not_rtk" ? t("rtk.notRtkShort") : undefined}
          />
          <TokenEconomizerCard run={teRun} onOpenIntegrations={onOpenIntegrations} />
        </div>
      </section>

      <div className="grid grid-cols-1 gap-3 lg:grid-cols-[1fr_1fr]">
        <section>
          <SectionTitle>{t("metrics.title")}</SectionTitle>
          <Panel className="divide-y divide-line">
            {[
              {
                name: "RTK",
                command: "rtk gain",
                value: rtkSavings
                  ? t("metrics.rtkValue", {
                      saved: formatCount(rtkSavings.total_saved, language),
                      commands: formatCount(rtkSavings.total_commands, language),
                      pct: formatPercent(rtkSavings.avg_savings_pct, language),
                    })
                  : null,
              },
              { name: "TokenEconomizer", command: "te status", value: null },
            ].map(({ name, command, value }) => (
              <div key={name} className="px-4 py-3">
                <div className="flex items-baseline justify-between gap-3">
                  <div className="text-[13px] font-medium text-ink">{name}</div>
                  {value ? <div className="font-mono text-[12px] text-ink">{value}</div> : null}
                </div>
                <div className="mt-0.5 text-[12px] text-ink-faint">
                  {value ? null : `${t("metrics.empty")} `}
                  {t("metrics.source")}: <code className="selectable font-mono text-ink-muted">{command}</code>
                </div>
              </div>
            ))}
            <p className="px-4 py-3 text-[11px] leading-relaxed text-ink-faint">{t("metrics.disclaimer")}</p>
          </Panel>
        </section>

        <section>
          <SectionTitle>{t("overview.base")}</SectionTitle>
          <Panel className="divide-y divide-line">
            {(["git", "python"] as const).map((tool) => {
              const probe = byTool(tool);
              const { tone, label } = probeTone(probe, loading);
              return (
                <div key={tool} className="flex items-center justify-between gap-3 px-4 py-3">
                  <div className="min-w-0">
                    <div className="text-[13px] font-medium capitalize text-ink">{tool === "python" ? "Python" : "Git"}</div>
                    <div className="selectable truncate font-mono text-[12px] text-ink-faint">
                      {probe?.state === "found" ? probe.version : "—"}
                    </div>
                  </div>
                  <StatusLabel tone={tone}>{t(label)}</StatusLabel>
                </div>
              );
            })}
          </Panel>
          <div className="mt-6">
            <SectionTitle>{t("recent.title")}</SectionTitle>
            {recents && recents.length > 0 ? (
              <Panel className="divide-y divide-line">
                {recents.map((p) => (
                  <button
                    key={p.path}
                    type="button"
                    onClick={() => onOpenProject?.(p.path)}
                    className="flex w-full items-center gap-2 px-4 py-2.5 text-left hover:bg-canvas"
                  >
                    {p.favorite ? <Star aria-label={t("proj.favorites")} className="size-3 shrink-0 text-warn" fill="currentColor" /> : null}
                    <span className="min-w-0 flex-1">
                      <span className="block truncate text-[13px] font-medium text-ink">{p.name}</span>
                      <span className="block truncate font-mono text-[11px] text-ink-faint">{p.path}</span>
                    </span>
                    <span className="shrink-0 text-[11px] text-ink-faint">{relativeTime(p.last_opened, language)}</span>
                  </button>
                ))}
              </Panel>
            ) : (
              <Panel className="px-4 py-3 text-[12px] text-ink-faint">{recents === null ? t("status.checking") : t("recent.empty")}</Panel>
            )}
          </div>
        </section>
      </div>
    </div>
  );
}
