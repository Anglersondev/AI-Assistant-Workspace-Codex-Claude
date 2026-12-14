import { ChevronDown, ChevronRight, RefreshCw } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { Field, Panel, SectionTitle } from "../../components/Panel";
import { StatusLabel } from "../../components/StatusDot";
import { useI18n } from "../../i18n";
import {
  type Account,
  accountsIpc,
  type AccountsView,
  type Agent,
  type AgentHook,
  errorDetail,
  type HookAction,
  type InstallMethod,
  type Manager,
  rtkIpc,
  rtkSetupIpc,
  type RtkStatus,
  type SetupAction,
  type SetupView,
  type UpdateCheck,
} from "../../lib/ipc";
import { useCheck } from "../../lib/useCheck";
import { ChangeDialog } from "./ChangeDialog";
import { actionsFor, formatCount, formatPercent, hookTone, rtkHeadline } from "./rtkView";
import { AccountsDialog } from "../accounts/AccountsDialog";
import { SetupDialog } from "./SetupDialog";
import { type TeApi, TokenEconomizerPanel } from "./TokenEconomizerPanel";

const AGENT_NAMES: Record<Agent, string> = { codex: "Codex CLI", claude: "Claude Code" };
const AGENT_ORDER: Agent[] = ["claude", "codex"];
const MANAGER_NAMES: Record<Manager, string> = { homebrew: "Homebrew", winget: "winget", cargo: "Cargo" };

const BUTTON = "h-7 shrink-0 rounded-md px-3 text-[12px] font-medium disabled:opacity-50";
const PRIMARY = `${BUTTON} bg-accent text-on-accent hover:opacity-90`;
const SECONDARY = `${BUTTON} border border-line text-ink hover:border-line-strong`;

function methodLabel(method: InstallMethod, t: ReturnType<typeof useI18n>["t"]): string {
  switch (method.kind) {
    case "homebrew":
      return `Homebrew (${method.formula})`;
    case "winget":
      return "winget";
    case "cargo":
      return "Cargo";
    case "script":
      return t("setup.methodScript");
    case "other":
      return t("setup.methodOther");
  }
}

const versionText = (v: { major: number; minor: number; patch: number }) => `${v.major}.${v.minor}.${v.patch}`;

type Running = { action: SetupAction; manager: Manager | null; command: string };

function Command({ children }: { children: string }) {
  return <code className="selectable font-mono text-[12px] [overflow-wrap:anywhere] text-ink">{children}</code>;
}

/** Install options when RTK is missing: the package managers found, and the script to copy. */
function InstallOptions({ setup, onRun }: { setup: SetupView; onRun: (run: Running) => void }) {
  const { t } = useI18n();
  return (
    <div className="border-t border-line px-4 py-3">
      <p className="text-[12px] text-ink-muted">{t("rtk.installHint")}</p>
      <ul className="mt-2 space-y-2">
        {setup.install.map((option) => (
          <li key={option.manager} className="flex items-center justify-between gap-3">
            <div className="min-w-0">
              <div className="text-[12px] text-ink-faint">{MANAGER_NAMES[option.manager]}</div>
              <Command>{option.command}</Command>
            </div>
            <button type="button" className={PRIMARY} onClick={() => onRun({ action: "install", manager: option.manager, command: option.command })}>
              {t("setup.install")}
            </button>
          </li>
        ))}
        {setup.install.length === 0 ? <li className="text-[12px] text-ink-muted">{t("setup.noManager")}</li> : null}
        {setup.script_command ? (
          <li className="min-w-0">
            <div className="text-[12px] text-ink-faint">{t("setup.scriptLabel")}</div>
            <Command>{setup.script_command}</Command>
          </li>
        ) : null}
      </ul>
      <p className="mt-2 text-[11px] text-ink-faint">
        {t("setup.releases")}: <span className="selectable">{setup.releases_url}</span>
      </p>
    </div>
  );
}

/** Update check, update and removal for an RTK that is there. */
function Maintenance({
  setup,
  check = rtkSetupIpc.checkUpdate,
  onRun,
}: {
  setup: SetupView;
  check?: () => Promise<UpdateCheck>;
  onRun: (run: Running) => void;
}) {
  const { t } = useI18n();
  const [update, setUpdate] = useState<{ kind: "idle" } | { kind: "checking" } | { kind: "ready"; result: UpdateCheck } | { kind: "error"; detail: string }>({
    kind: "idle",
  });
  const installed = setup.installed;
  if (!installed) return null;
  const hooksOn = setup.status.hooks.some((hook) => hook.state !== "inactive");
  const method = installed.method;

  const runCheck = () => {
    setUpdate({ kind: "checking" });
    check().then(
      (result) => setUpdate({ kind: "ready", result }),
      (error) => setUpdate({ kind: "error", detail: errorDetail(error) }),
    );
  };

  return (
    <div className="space-y-2 border-t border-line px-4 py-3 text-[12px]">
      <div className="flex flex-wrap items-center gap-2">
        <button type="button" className={SECONDARY} onClick={runCheck} disabled={update.kind === "checking"}>
          {update.kind === "checking" ? t("setup.checkingUpdates") : t("setup.checkUpdates")}
        </button>
        {setup.update ? (
          <button
            type="button"
            className={update.kind === "ready" && update.result.update_available ? PRIMARY : SECONDARY}
            onClick={() => onRun({ action: "update", manager: null, command: setup.update ?? "" })}
          >
            {t("setup.update")}
          </button>
        ) : null}
        {setup.uninstall ? (
          <button
            type="button"
            className={SECONDARY}
            disabled={hooksOn}
            onClick={() => onRun({ action: "uninstall", manager: null, command: setup.uninstall ?? "" })}
          >
            {t("setup.uninstall")}
          </button>
        ) : null}
        <span role="status" className="text-ink-muted">
          {update.kind === "ready"
            ? update.result.update_available && update.result.installed
              ? t("setup.updateAvailable", { from: versionText(update.result.installed), to: versionText(update.result.latest) })
              : update.result.installed
                ? t("setup.upToDate", { version: versionText(update.result.latest) })
                : t("setup.latest", { version: versionText(update.result.latest) })
            : update.kind === "error"
              ? t("change.failed", { detail: update.detail })
              : null}
        </span>
      </div>
      {setup.uninstall && hooksOn ? <p className="text-ink-muted">{t("setup.hooksOn")}</p> : null}
      {method.kind === "script" ? (
        <div className="space-y-1 text-ink-muted">
          <p>{t("setup.scriptUpdate")}</p>
          {setup.script_command ? <Command>{setup.script_command}</Command> : null}
          <p>{t("setup.scriptRemove", { path: installed.path })}</p>
        </div>
      ) : null}
      {method.kind === "other" ? <p className="text-ink-muted">{t("setup.otherHint", { url: setup.releases_url })}</p> : null}
    </div>
  );
}

function HookRow({ hook, onChange }: { hook: AgentHook; onChange: (action: HookAction) => void }) {
  const { t } = useI18n();
  const [open, setOpen] = useState(false);
  const { tone, label } = hookTone(hook.state);
  const Chevron = open ? ChevronDown : ChevronRight;
  return (
    <div className="px-4 py-3">
      <div className="flex items-center justify-between gap-3">
        <div className="flex min-w-0 items-center gap-3">
          <span className="w-[110px] shrink-0 text-[13px] font-medium text-ink">{AGENT_NAMES[hook.agent]}</span>
          <StatusLabel tone={tone}>{t(label)}</StatusLabel>
        </div>
        <div className="flex shrink-0 items-center gap-2">
          <button
            type="button"
            onClick={() => setOpen(!open)}
            aria-expanded={open}
            className="inline-flex h-7 items-center gap-1 rounded-md px-2 text-[12px] text-ink-muted hover:bg-canvas hover:text-ink"
          >
            <Chevron aria-hidden className="size-3.5" strokeWidth={1.75} />
            {t("rtk.details")}
          </button>
          {actionsFor(hook.state).map((action) => (
            <button
              key={action}
              type="button"
              onClick={() => onChange(action)}
              className={`h-7 rounded-md px-3 text-[12px] font-medium ${
                action === "enable" ? "bg-accent text-on-accent hover:opacity-90" : "border border-line text-ink hover:border-line-strong"
              }`}
            >
              {t(action === "enable" ? "rtk.enable" : "rtk.disable")}
            </button>
          ))}
        </div>
      </div>
      {hook.state === "partial" ? <p className="mt-2 text-[12px] leading-relaxed text-ink-muted">{t("rtk.partialHint")}</p> : null}
      {hook.state === "active" && hook.agent === "codex" ? (
        <p className="mt-2 text-[12px] leading-relaxed text-ink-muted">{t("rtk.codexTrust")}</p>
      ) : null}
      {hook.error ? <p className="mt-2 text-[12px] text-ink">{t("rtk.showError", { detail: hook.error })}</p> : null}
      {open ? (
        <ul className="selectable mt-2.5 space-y-0.5 rounded-md border border-line bg-canvas p-2.5 font-mono text-[11.5px] text-ink-muted">
          {hook.lines.length === 0 ? <li>—</li> : null}
          {hook.lines.map((line, index) => (
            <li key={index} className="[overflow-wrap:anywhere]">
              <span className={line.level === "ok" ? "text-ok" : line.level === "missing" ? "text-ink-faint" : "text-warn"}>
                [{line.level === "missing" ? "--" : line.level}]
              </span>{" "}
              {line.text}
            </li>
          ))}
        </ul>
      ) : null}
    </div>
  );
}

function Savings({ status }: { status: RtkStatus }) {
  const { t, language } = useI18n();
  const summary = status.savings?.summary;
  if (!summary) return null;
  const stats = [
    { label: t("savings.commands"), value: formatCount(summary.total_commands, language) },
    { label: t("savings.saved"), value: formatCount(summary.total_saved, language) },
    { label: t("savings.average"), value: `${formatPercent(summary.avg_savings_pct, language)}%` },
  ];
  return (
    <div className="border-t border-line px-4 py-3">
      <div className="mb-2 text-[12px] font-medium text-ink-muted">{t("savings.title")}</div>
      <dl className="grid grid-cols-3 gap-3">
        {stats.map((stat) => (
          <div key={stat.label}>
            <dt className="text-[11px] text-ink-faint">{stat.label}</dt>
            <dd className="mt-0.5 font-mono text-[15px] text-ink">{stat.value}</dd>
          </div>
        ))}
      </dl>
      <p className="mt-2 text-[11px] text-ink-faint">
        {t("metrics.disclaimer")} {t("metrics.source")}: <code className="font-mono">rtk gain</code>
      </p>
    </div>
  );
}

export function IntegrationsPage({
  load = rtkSetupIpc.view,
  checkUpdate,
  loadAccounts = accountsIpc.view,
  accountStatus = rtkIpc.status,
  teApi,
}: {
  load?: () => Promise<SetupView>;
  checkUpdate?: () => Promise<UpdateCheck>;
  loadAccounts?: () => Promise<AccountsView>;
  accountStatus?: (account: string) => Promise<RtkStatus>;
  teApi?: TeApi;
}) {
  const { t } = useI18n();
  const { run, refresh } = useCheck<SetupView | null>(load, null);
  const [change, setChange] = useState<{ agent: Agent; action: HookAction } | null>(null);
  const [setupRun, setSetupRun] = useState<Running | null>(null);
  const [accounts, setAccounts] = useState<Account[]>([]);
  const [account, setAccount] = useState<string | null>(null);
  const [ofAccount, setOfAccount] = useState<{ id: string; status: RtkStatus } | { id: string; error: string } | null>(null);
  const [managing, setManaging] = useState(false);
  const [generation, setGeneration] = useState(0);
  const loading = run.status === "loading";
  const setup = run.value;
  const status: RtkStatus | null = setup?.status ?? null;

  const readAccounts = useCallback(() => {
    loadAccounts().then(
      (view) => setAccounts(view.accounts),
      () => setAccounts([]),
    );
  }, [loadAccounts]);
  useEffect(readAccounts, [readAccounts]);

  const readAccount = useCallback(
    (id: string) => {
      setOfAccount(null);
      accountStatus(id).then(
        (value) => setOfAccount({ id, status: value }),
        (error) => setOfAccount({ id, error: errorDetail(error) }),
      );
    },
    [accountStatus],
  );
  useEffect(() => {
    if (account) readAccount(account);
  }, [account, readAccount]);

  // The hooks shown: the default folders', or the chosen account's.
  const hooks = account ? (ofAccount && ofAccount.id === account && "status" in ofAccount ? ofAccount.status.hooks : []) : (status?.hooks ?? []);
  const headline = rtkHeadline(status, loading);
  const probe = status?.probe;

  return (
    <div className="mx-auto max-w-[1120px] space-y-7">
      <header className="flex items-end justify-between gap-4">
        <div>
          <h1 className="text-[22px] font-semibold tracking-tight text-ink">{t("nav.integrations")}</h1>
          <p className="mt-1 max-w-[70ch] text-ink-muted">{t("integrations.subtitle")}</p>
        </div>
        <button
          type="button"
          onClick={() => {
            void refresh();
            setGeneration((g) => g + 1);
          }}
          disabled={loading}
          className="inline-flex h-8 shrink-0 items-center gap-1.5 rounded-md border border-line bg-surface px-3 text-[12px] font-medium text-ink hover:border-line-strong disabled:opacity-60"
        >
          <RefreshCw aria-hidden className={`size-3.5 ${loading ? "animate-spin" : ""}`} strokeWidth={1.75} />
          {t("overview.refresh")}
        </button>
      </header>

      {run.status === "error" ? (
        <div role="alert" className="rounded-lg border border-warn/40 bg-warn/10 px-4 py-3 text-[13px] text-ink">
          {run.reason === "outside_app" ? t("error.outsideApp") : t("error.generic", { detail: run.detail })}
        </div>
      ) : null}

      <section>
        <SectionTitle>RTK</SectionTitle>
        <Panel>
          <div className="flex items-start justify-between gap-6 px-4 pt-4 pb-3">
            <div className="min-w-0 flex-1">
              <p className="text-[13px] text-ink-muted">{t("integrations.rtkDesc")}</p>
              <dl className="mt-2 text-[12px]">
                <Field label={t("card.version")}>{probe?.state === "found" ? probe.version : probe?.state === "unreadable" ? probe.detail : "—"}</Field>
                <Field label={t("card.path")}>{probe?.path ?? "—"}</Field>
                {setup?.installed ? <Field label={t("setup.method")}>{methodLabel(setup.installed.method, t)}</Field> : null}
              </dl>
            </div>
            <StatusLabel tone={headline.tone}>{t(headline.label)}</StatusLabel>
          </div>

          {status?.identity?.state === "not_rtk" ? (
            <p role="alert" className="mx-4 mb-3 rounded-md border border-bad/40 bg-bad/10 px-3 py-2 text-[12px] text-ink">
              {t("rtk.notRtk", { detail: status.identity.detail })}
            </p>
          ) : null}

          {probe?.state === "missing" && setup ? <InstallOptions setup={setup} onRun={setSetupRun} /> : null}

          {accounts.length > 0 && status?.identity?.state === "confirmed" ? (
            <div className="flex flex-wrap items-center gap-2 border-t border-line px-4 py-2.5 text-[12px]">
              <label htmlFor="rtk-account" className="font-medium text-ink-muted">
                {t("account.label")}
              </label>
              <select
                id="rtk-account"
                value={account ?? ""}
                onChange={(e) => setAccount(e.target.value || null)}
                className="h-7 rounded-md border border-line bg-canvas px-2 text-[12px] text-ink"
              >
                <option value="">{t("account.default")}</option>
                {accounts.map((a) => (
                  <option key={a.id} value={a.id}>
                    {a.name}
                  </option>
                ))}
              </select>
              <button type="button" onClick={() => setManaging(true)} className="h-7 rounded-md border border-line px-2 text-[12px] text-ink hover:border-line-strong">
                {t("account.manage")}
              </button>
              <span className="text-ink-faint">{t("account.rtkHint")}</span>
              {ofAccount && "error" in ofAccount && ofAccount.id === account ? <span className="text-warn">{ofAccount.error}</span> : null}
            </div>
          ) : null}

          {hooks.length > 0 ? (
            <div className="divide-y divide-line border-t border-line">
              {AGENT_ORDER.map((agent) => {
                const hook = hooks.find((h) => h.agent === agent);
                return hook ? <HookRow key={agent} hook={hook} onChange={(action) => setChange({ agent, action })} /> : null;
              })}
            </div>
          ) : null}

          {status ? <Savings status={status} /> : null}
          {setup ? <Maintenance setup={setup} check={checkUpdate} onRun={setSetupRun} /> : null}
        </Panel>
      </section>

      <TokenEconomizerPanel accounts={accounts} onManageAccounts={() => setManaging(true)} generation={generation} api={teApi} />

      {change ? (
        <ChangeDialog
          agent={change.agent}
          action={change.action}
          account={account}
          onClose={(changed) => {
            setChange(null);
            if (!changed) return;
            void refresh();
            if (account) readAccount(account);
          }}
        />
      ) : null}

      {managing ? (
        <AccountsDialog
          onClose={(changed) => {
            setManaging(false);
            if (changed) readAccounts();
          }}
        />
      ) : null}

      {setupRun ? (
        <SetupDialog
          action={setupRun.action}
          manager={setupRun.manager}
          command={setupRun.command}
          onClose={(changed) => {
            setSetupRun(null);
            if (changed) void refresh();
          }}
        />
      ) : null}
    </div>
  );
}
