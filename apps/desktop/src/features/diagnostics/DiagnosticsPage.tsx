import { Check, ChevronRight, Copy, FileText, FolderOpen, RefreshCw, SquareArrowOutUpRight, Stethoscope } from "lucide-react";
import { useCallback, useEffect, useState, useSyncExternalStore, type ReactNode } from "react";
import { Panel, SectionTitle } from "../../components/Panel";
import { StatusLabel } from "../../components/StatusDot";
import { Badge, Button, CodeBlock, Dialog, Notice } from "../../components/ui";
import { useI18n } from "../../i18n";
import {
  diagnosticsIpc,
  pickReportPath,
  versionText,
  type ClaudeDoctor,
  type CodexDoctor,
  type DoctorCheck,
  type SystemView,
  type UpdateTarget,
  type UpdateView,
} from "../../lib/diagnosticsIpc";
import { describeError } from "../../lib/errors";
import { clearErrors, localIso, recentErrors, subscribeErrors } from "../../lib/errorLog";
import { accountsIpc, agentIpc, ipc, type Account, type Agent, type AppLink, type Probe } from "../../lib/ipc";
import { useCheck } from "../../lib/useCheck";
import { SetupDialog } from "../integrations/SetupDialog";
import { probeTone } from "../dashboard/ToolCard";
import { checkTone, overallKey, reportFileName, splitChecks, updateState } from "./diagnosticsView";

const NO_PROBES: Probe[] = [];
const TOOL_NAMES: Record<Probe["tool"], string> = { codex: "Codex CLI", claude: "Claude Code", rtk: "RTK", git: "Git", python: "Python" };

type Run<T> = { kind: "idle" } | { kind: "running" } | { kind: "done"; value: T } | { kind: "error"; error: unknown };

interface DiagnosticsPageProps {
  version: string | null;
  onOpenIntegrations?: () => void;
}

export function DiagnosticsPage({ version, onOpenIntegrations }: DiagnosticsPageProps) {
  const { t, language } = useI18n();
  const [system, setSystem] = useState<SystemView | null>(null);
  const { run: probes, refresh } = useCheck(ipc.probeTools, NO_PROBES);
  const [accounts, setAccounts] = useState<Account[]>([]);
  const [codex, setCodex] = useState<Run<CodexDoctor>>({ kind: "idle" });
  const [claude, setClaude] = useState<Run<ClaudeDoctor>>({ kind: "idle" });
  const [reporting, setReporting] = useState(false);
  const [message, setMessage] = useState<string | null>(null);

  useEffect(() => {
    diagnosticsIpc.system().then(setSystem, () => setSystem(null));
    accountsIpc.view().then(
      (view) => setAccounts(view.accounts),
      () => setAccounts([]),
    );
  }, []);

  const checkedAt =
    probes.status === "ready" && probes.value[0]
      ? new Date(probes.value[0].checked_at * 1000).toLocaleTimeString(language, { hour: "2-digit", minute: "2-digit" })
      : null;

  const reveal = () => {
    setMessage(null);
    diagnosticsIpc.revealData().catch((error) => setMessage(describeError(t, error)));
  };

  return (
    <div className="mx-auto max-w-[1120px] space-y-7">
      <header className="flex items-end justify-between gap-4">
        <div>
          <h1 className="text-[22px] font-semibold tracking-tight text-ink">{t("nav.diagnostics")}</h1>
          <p className="mt-1 max-w-[70ch] text-ink-muted">{t("diag.subtitle")}</p>
        </div>
        <Button variant="primary" onClick={() => setReporting(true)}>
          <FileText aria-hidden className="size-3.5" strokeWidth={2} />
          {t("diag.report")}
        </Button>
      </header>

      {message ? <Notice tone="bad">{message}</Notice> : null}

      <section>
        <SectionTitle
          aside={
            <span className="flex items-center gap-3">
              <span aria-live="polite" className="text-[12px] text-ink-faint">
                {probes.status === "loading" ? t("overview.checking") : checkedAt ? t("overview.checkedAt", { time: checkedAt }) : ""}
              </span>
              <Button onClick={() => void refresh()} disabled={probes.status === "loading"}>
                <RefreshCw aria-hidden className={`size-3.5 ${probes.status === "loading" ? "animate-spin" : ""}`} strokeWidth={1.75} />
                {t("overview.refresh")}
              </Button>
            </span>
          }
        >
          {t("diag.system")}
        </SectionTitle>
        <Panel className="divide-y divide-line">
          <dl className="grid grid-cols-1 gap-x-8 px-5 py-3 md:grid-cols-2">
            <Row label={t("diag.os")}>{system ? (system.os_version ?? system.os) : "—"}</Row>
            <Row label={t("diag.arch")}>{system?.arch ?? "—"}</Row>
            <Row label={t("diag.appVersion")}>{version ?? "—"}</Row>
            <Row label={t("diag.dataDir")}>
              <span className="flex min-w-0 items-center justify-end gap-2">
                <span className="truncate font-mono text-[12px]" title={system?.data_dir ?? undefined}>
                  {system?.data_dir ?? "—"}
                </span>
                {system?.data_dir ? (
                  <button type="button" onClick={reveal} className="inline-flex shrink-0 items-center gap-1 text-[12px] text-accent hover:underline">
                    <FolderOpen aria-hidden className="size-3.5" strokeWidth={1.75} />
                    {t("diag.showFolder")}
                  </button>
                ) : null}
              </span>
            </Row>
          </dl>
          <table className="w-full text-[12px]">
            <caption className="sr-only">{t("diag.tools")}</caption>
            <thead>
              <tr className="text-left text-[11px] text-ink-faint">
                <th scope="col" className="w-40 whitespace-nowrap px-5 py-2 font-medium">{t("diag.tools")}</th>
                <th scope="col" className="w-56 whitespace-nowrap px-3 py-2 font-medium">{t("card.version")}</th>
                <th scope="col" className="px-5 py-2 font-medium">{t("card.path")}</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-line">
              {probes.value.map((probe) => {
                const { tone, label } = probeTone(probe, false);
                return (
                  <tr key={probe.tool}>
                    <th scope="row" className="whitespace-nowrap px-5 py-2 text-left font-medium text-ink">
                      {TOOL_NAMES[probe.tool]}
                    </th>
                    <td className="whitespace-nowrap px-3 py-2">
                      {probe.state === "found" ? (
                        <span className="selectable font-mono text-ink-muted">{probe.version}</span>
                      ) : (
                        <StatusLabel tone={tone}>{t(label)}</StatusLabel>
                      )}
                    </td>
                    <td className="selectable max-w-0 truncate px-5 py-2 font-mono text-ink-faint" title={probe.path ?? undefined}>
                      {probe.path ?? "—"}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </Panel>
      </section>

      <Updates probes={probes.value} onOpenIntegrations={onOpenIntegrations} onChanged={() => void refresh()} />

      <section className="grid grid-cols-1 gap-4 lg:grid-cols-2">
        <DoctorPanel
          agent="codex"
          title={t("diag.codexTitle")}
          hint={t("diag.codexHint")}
          command="codex doctor --json"
          accounts={accounts.filter((a) => a.codex_dir)}
          run={codex}
          onRun={(account) => {
            setCodex({ kind: "running" });
            diagnosticsIpc.codexDoctor(account).then(
              (value) => setCodex({ kind: "done", value }),
              (error) => setCodex({ kind: "error", error }),
            );
          }}
        >
          {codex.kind === "done" ? <CodexResult doctor={codex.value} /> : null}
        </DoctorPanel>
        <DoctorPanel
          agent="claude"
          title={t("diag.claudeTitle")}
          hint={t("diag.claudeHint")}
          command="claude doctor"
          accounts={accounts.filter((a) => a.claude_dir)}
          run={claude}
          onRun={(account) => {
            setClaude({ kind: "running" });
            diagnosticsIpc.claudeDoctor(account).then(
              (value) => setClaude({ kind: "done", value }),
              (error) => setClaude({ kind: "error", error }),
            );
          }}
        >
          {claude.kind === "done" ? <ClaudeResult doctor={claude.value} /> : null}
        </DoctorPanel>
      </section>

      <Errors />

      {reporting ? (
        <ReportDialog
          version={version ?? "?"}
          codex={codex.kind === "done" ? codex.value : null}
          claude={claude.kind === "done" ? claude.value : null}
          onClose={() => setReporting(false)}
        />
      ) : null}
    </div>
  );
}

function Row({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="flex min-w-0 items-baseline justify-between gap-3 py-1.5">
      <dt className="shrink-0 text-ink-faint">{label}</dt>
      <dd className="selectable min-w-0 truncate text-right text-ink-muted">{children}</dd>
    </div>
  );
}

// ---------------------------------------------------------------------------
// Updates

const UPDATE_ROWS: { target: UpdateTarget; name: string; link: AppLink; agent: Agent | null; command: string | null }[] = [
  { target: "codex", name: "Codex CLI", link: "codex_releases", agent: "codex", command: "codex update" },
  { target: "claude", name: "Claude Code", link: "claude_changelog", agent: "claude", command: "claude update" },
  { target: "app", name: "AI Assistant Workspace", link: "app_releases", agent: null, command: null },
];

type UpdateRun = { kind: "idle" } | { kind: "checking" } | { kind: "done"; view: UpdateView } | { kind: "error"; error: unknown };

function Updates({ probes, onOpenIntegrations, onChanged }: { probes: Probe[]; onOpenIntegrations?: () => void; onChanged: () => void }) {
  const { t } = useI18n();
  const [runs, setRuns] = useState<Record<UpdateTarget, UpdateRun>>({ codex: { kind: "idle" }, claude: { kind: "idle" }, app: { kind: "idle" } });
  const [updating, setUpdating] = useState<(typeof UPDATE_ROWS)[number] | null>(null);
  const [installing, setInstalling] = useState<(typeof UPDATE_ROWS)[number] | null>(null);
  const [linkFailed, setLinkFailed] = useState(false);
  const [copied, setCopied] = useState<string | null>(null);
  const busy = Object.values(runs).some((r) => r.kind === "checking");

  const checkOne = useCallback((target: UpdateTarget) => {
    setRuns((all) => ({ ...all, [target]: { kind: "checking" } }));
    diagnosticsIpc.checkUpdate(target).then(
      (view) => setRuns((all) => ({ ...all, [target]: { kind: "done", view } })),
      (error) => setRuns((all) => ({ ...all, [target]: { kind: "error", error } })),
    );
  }, []);
  const checkAll = () => UPDATE_ROWS.forEach((row) => checkOne(row.target));
  const open = (link: AppLink) => {
    setLinkFailed(false);
    ipc.openLink(link).catch(() => setLinkFailed(true));
  };

  return (
    <section>
      <SectionTitle
        aside={
          <Button onClick={checkAll} disabled={busy}>
            <RefreshCw aria-hidden className={`size-3.5 ${busy ? "animate-spin" : ""}`} strokeWidth={1.75} />
            {busy ? t("setup.checkingUpdates") : t("diag.checkAll")}
          </Button>
        }
      >
        {t("diag.updates")}
      </SectionTitle>
      <Panel className="divide-y divide-line">
        {UPDATE_ROWS.map((row) => {
          const run = runs[row.target];
          const state = run.kind === "done" ? updateState(run.view) : null;
          const agentProbe = row.agent ? probes.find((probe) => probe.tool === row.agent) : undefined;
          const missing = (run.kind === "done" && !run.view.installed) || agentProbe?.state === "missing";
          return (
            <div key={row.target} className="flex flex-wrap items-center gap-x-4 gap-y-2 px-5 py-3">
              <div className="min-w-[180px] flex-1">
                <div className="font-medium text-ink">{row.name}</div>
                <div className="mt-0.5 text-[12px] text-ink-faint">
                  {run.kind === "done"
                    ? `${t("diag.installed")}: ${versionText(run.view.installed)} · ${t("diag.latest")}: ${versionText(run.view.latest)}`
                    : run.kind === "error"
                      ? describeError(t, run.error)
                      : run.kind === "checking"
                        ? t("setup.checkingUpdates")
                        : t("diag.notChecked")}
                </div>
              </div>
              {state ? <StatusLabel tone={state.tone}>{t(state.key)}</StatusLabel> : null}
              <div className="flex items-center gap-2">
                <Button variant="ghost" onClick={() => open(row.link)}>
                  {t("diag.whatsNew")}
                  <SquareArrowOutUpRight aria-hidden className="size-3" strokeWidth={2} />
                </Button>
                {row.agent && run.kind === "done" && run.view.installed ? (
                  <Button variant={run.view.update_available ? "primary" : "secondary"} onClick={() => setUpdating(row)}>
                    {t("setup.update")}
                  </Button>
                ) : null}
                {row.agent && missing ? (
                  <Button variant="primary" onClick={() => setInstalling(row)}>{t("diag.installCli")}</Button>
                ) : null}
              </div>
            </div>
          );
        })}
        <div className="flex flex-wrap items-center justify-between gap-2 px-5 py-2.5 text-[12px] text-ink-faint">
          <span>{t("diag.updatesHint")}</span>
          {onOpenIntegrations ? (
            <button type="button" onClick={onOpenIntegrations} className="inline-flex items-center gap-0.5 text-accent hover:underline">
              {t("diag.otherUpdates")}
              <ChevronRight aria-hidden className="size-3.5" strokeWidth={2} />
            </button>
          ) : null}
        </div>
      </Panel>
      {linkFailed ? (
        <div className="mt-2">
          <Notice tone="bad">{t("about.openFailed")}</Notice>
        </div>
      ) : null}
      {updating?.agent && updating.command ? (
        <SetupDialog
          action="update"
          manager={null}
          command={updating.command}
          title={t("diag.updateTitle", { name: updating.name })}
          checkingText={t("diag.updateChecking", { name: updating.name })}
          api={{
            start: (onEvent) => diagnosticsIpc.updateStart(updating.agent as Agent, 100, 18, onEvent),
            finish: diagnosticsIpc.updateFinish,
            stop: agentIpc.close,
          }}
          onClose={(changed) => {
            const target = updating.target;
            setUpdating(null);
            if (changed) {
              checkOne(target);
              onChanged();
            }
          }}
        />
      ) : null}
      {installing?.agent ? (
        <Dialog title={t("diag.installTitle", { name: installing.name })} onClose={() => { setInstalling(null); setCopied(null); }}>
          <p className="mb-4 text-[12px] leading-relaxed text-ink-muted">{t("diag.installHint")}</p>
          {installing.agent === "codex" ? (
            <div className="space-y-4">
              <InstallCommand label={t("diag.macLinux")} command="curl -fsSL https://chatgpt.com/codex/install.sh | sh" copied={copied === "codex-unix"} onCopy={() => copy("codex-unix", "curl -fsSL https://chatgpt.com/codex/install.sh | sh", setCopied)} />
              <InstallCommand label={t("diag.windowsPowerShell")} command="npm install -g @openai/codex@latest" copied={copied === "codex-windows"} onCopy={() => copy("codex-windows", "npm install -g @openai/codex@latest", setCopied)} />
              <InstallCommand label={t("diag.updateCommand")} command="codex update" copied={copied === "codex-update"} onCopy={() => copy("codex-update", "codex update", setCopied)} />
            </div>
          ) : (
            <div className="space-y-4">
              <InstallCommand label={t("diag.macLinux")} command="curl -fsSL https://claude.ai/install.sh | bash" copied={copied === "claude-unix"} onCopy={() => copy("claude-unix", "curl -fsSL https://claude.ai/install.sh | bash", setCopied)} />
              <InstallCommand label={t("diag.windowsPowerShell")} command="irm https://claude.ai/install.ps1 | iex" copied={copied === "claude-windows"} onCopy={() => copy("claude-windows", "irm https://claude.ai/install.ps1 | iex", setCopied)} />
              <InstallCommand label={t("diag.updateCommand")} command="claude update" copied={copied === "claude-update"} onCopy={() => copy("claude-update", "claude update", setCopied)} />
              <p className="text-[11px] leading-relaxed text-ink-faint">{t("diag.claudeAutoUpdate")}</p>
            </div>
          )}
          {copied ? <p role="status" className="mt-3 text-[12px] text-ok">{t("diag.commandCopied")}</p> : null}
          <div className="mt-5 flex gap-2">
            <Button variant="ghost" onClick={() => open(installing.agent === "codex" ? "codex_install" : "claude_install")}>
              {t("diag.officialGuide")}<SquareArrowOutUpRight aria-hidden className="size-3" />
            </Button>
            <Button variant="ghost" onClick={() => open(installing.link)}>
              {t("diag.releaseNotes")}<SquareArrowOutUpRight aria-hidden className="size-3" />
            </Button>
          </div>
        </Dialog>
      ) : null}
    </section>
  );
}

function InstallCommand({ label, command, copied, onCopy }: { label: string; command: string; copied: boolean; onCopy: () => void }) {
  const { t } = useI18n();
  return (
    <div>
      <div className="mb-1.5 flex items-center justify-between gap-2">
        <span className="text-[12px] font-medium text-ink">{label}</span>
        <Button onClick={onCopy} aria-label={`${t("diag.copyCommand")}: ${label}`}>
          {copied ? <Check aria-hidden className="size-3.5" /> : <Copy aria-hidden className="size-3.5" />}
          {copied ? t("diag.copied") : t("diag.copyCommand")}
        </Button>
      </div>
      <CodeBlock text={command} />
    </div>
  );
}

function copy(id: string, command: string, setCopied: (value: string | null) => void) {
  if (!navigator.clipboard) {
    setCopied(null);
    return;
  }
  navigator.clipboard.writeText(command).then(() => setCopied(id), () => setCopied(null));
}

// ---------------------------------------------------------------------------
// Doctors

function DoctorPanel({
  agent,
  title,
  hint,
  command,
  accounts,
  run,
  onRun,
  children,
}: {
  agent: Agent;
  title: string;
  hint: string;
  command: string;
  accounts: Account[];
  run: Run<unknown>;
  onRun: (account: string | null) => void;
  children: ReactNode;
}) {
  const { t } = useI18n();
  const [account, setAccount] = useState<string>("");
  const selectId = `doctor-account-${agent}`;
  return (
    <Panel className="flex min-w-0 flex-col">
      <div className="flex items-start gap-3 border-b border-line px-5 py-4">
        <Stethoscope aria-hidden className="mt-0.5 size-4 shrink-0 text-ink-faint" strokeWidth={1.75} />
        <div className="min-w-0 flex-1">
          <h2 className="text-[14px] font-semibold text-ink">{title}</h2>
          <p className="mt-0.5 text-[12px] leading-relaxed text-ink-muted">{hint}</p>
          <code className="mt-1.5 inline-block rounded bg-canvas px-1.5 py-0.5 font-mono text-[11px] text-ink-faint">{command}</code>
        </div>
      </div>
      <div className="flex flex-wrap items-center gap-2 px-5 py-3">
        {accounts.length > 0 ? (
          <>
            <label htmlFor={selectId} className="text-[12px] font-medium text-ink-muted">
              {t("account.label")}
            </label>
            <select
              id={selectId}
              value={account}
              onChange={(e) => setAccount(e.target.value)}
              className="h-8 rounded-md border border-line bg-canvas px-2 text-[12px] text-ink"
            >
              <option value="">{t("account.default")}</option>
              {accounts.map((a) => (
                <option key={a.id} value={a.id}>
                  {a.name}
                </option>
              ))}
            </select>
          </>
        ) : null}
        <Button variant="primary" className="ml-auto" disabled={run.kind === "running"} onClick={() => onRun(account || null)}>
          {run.kind === "running" ? t("diag.running") : run.kind === "idle" ? t("diag.run") : t("diag.runAgain")}
        </Button>
      </div>
      <div className="min-h-0 flex-1 px-5 pb-4" aria-live="polite">
        {run.kind === "error" ? <Notice tone="bad">{describeError(t, run.error)}</Notice> : null}
        {run.kind === "running" ? <p className="text-[12px] text-ink-faint">{t("diag.runningHint")}</p> : null}
        {children}
      </div>
    </Panel>
  );
}

function CheckRow({ check }: { check: DoctorCheck }) {
  const { t } = useI18n();
  const tone = checkTone(check.status);
  const statusKey = tone === "ok" ? "diag.status.ok" : tone === "warn" ? "diag.status.warning" : tone === "bad" ? "diag.status.fail" : null;
  return (
    <li className="py-2">
      <div className="flex items-start gap-2">
        <span className="mt-0.5 shrink-0">
          <StatusLabel tone={tone}>{statusKey ? t(statusKey) : check.status}</StatusLabel>
        </span>
        <div className="min-w-0 flex-1">
          <div className="selectable text-[12.5px] text-ink">{check.summary}</div>
          <div className="font-mono text-[11px] text-ink-faint">{check.id}</div>
          {check.remediation ? (
            <div className="selectable mt-1 text-[12px] leading-relaxed text-ink-muted">
              <span className="font-medium text-ink">{t("diag.fix")}: </span>
              {check.remediation}
            </div>
          ) : null}
          {check.details.length > 0 ? (
            <details className="mt-1">
              <summary className="cursor-default text-[11.5px] text-accent">{t("diag.details")}</summary>
              <dl className="selectable mt-1 space-y-0.5 font-mono text-[11px] text-ink-muted">
                {check.details.map((d) => (
                  <div key={d.name} className="[overflow-wrap:anywhere]">
                    <dt className="inline text-ink-faint">{d.name}: </dt>
                    <dd className="inline">{d.value}</dd>
                  </div>
                ))}
              </dl>
            </details>
          ) : null}
        </div>
      </div>
    </li>
  );
}

function CodexResult({ doctor }: { doctor: CodexDoctor }) {
  const { t } = useI18n();
  const { problems, passed } = splitChecks(doctor.checks);
  return (
    <div className="space-y-2">
      <div className="flex items-center gap-2">
        <StatusLabel tone={checkTone(doctor.overall)}>{t(overallKey(doctor.overall))}</StatusLabel>
        {doctor.version ? <Badge>Codex {doctor.version}</Badge> : null}
      </div>
      {problems.length > 0 ? (
        <ul className="divide-y divide-line">
          {problems.map((check) => (
            <CheckRow key={check.id} check={check} />
          ))}
        </ul>
      ) : null}
      {passed.length > 0 ? (
        <details>
          <summary className="cursor-default py-1 text-[12px] text-ink-muted">{t("diag.okCount", { count: passed.length })}</summary>
          <ul className="divide-y divide-line">
            {passed.map((check) => (
              <CheckRow key={check.id} check={check} />
            ))}
          </ul>
        </details>
      ) : null}
    </div>
  );
}

function ClaudeResult({ doctor }: { doctor: ClaudeDoctor }) {
  const { t } = useI18n();
  return (
    <div className="space-y-2">
      {doctor.warnings !== null ? (
        <StatusLabel tone={doctor.warnings > 0 ? "warn" : "ok"}>{t("diag.warnings", { count: doctor.warnings })}</StatusLabel>
      ) : null}
      <CodeBlock text={doctor.text} className="max-h-[360px] whitespace-pre-wrap [overflow-wrap:anywhere]" />
    </div>
  );
}

// ---------------------------------------------------------------------------
// Errors and the report

function Errors() {
  const { t } = useI18n();
  const errors = useSyncExternalStore(subscribeErrors, recentErrors);
  return (
    <section>
      <SectionTitle
        aside={
          errors.length > 0 ? (
            <Button variant="ghost" onClick={clearErrors}>
              {t("diag.clearErrors")}
            </Button>
          ) : undefined
        }
      >
        {t("diag.errors")}
      </SectionTitle>
      <Panel>
        {errors.length === 0 ? (
          <p className="px-5 py-4 text-[12px] text-ink-faint">{t("diag.noErrors")}</p>
        ) : (
          <ol className="divide-y divide-line">
            {[...errors].reverse().map((error, index) => (
              <li key={`${error.at}-${index}`} className="selectable flex flex-wrap items-baseline gap-x-3 px-5 py-2 text-[12px]">
                <time dateTime={error.at} className="font-mono text-[11px] text-ink-faint">
                  {error.at.slice(11, 19)}
                </time>
                <span className="font-mono text-ink">{error.code}</span>
                <span className="min-w-0 flex-1 text-ink-muted [overflow-wrap:anywhere]">{error.detail}</span>
              </li>
            ))}
          </ol>
        )}
      </Panel>
    </section>
  );
}

function ReportDialog({ version, codex, claude, onClose }: { version: string; codex: CodexDoctor | null; claude: ClaudeDoctor | null; onClose: () => void }) {
  const { t, language } = useI18n();
  const [text, setText] = useState<string | null>(null);
  const [failure, setFailure] = useState<string | null>(null);
  const [notice, setNotice] = useState<{ tone: "ok" | "bad"; text: string } | null>(null);
  const [generatedAt] = useState(() => localIso());
  const input = useCallback(
    () => ({ app_version: version, language, codex, claude, errors: recentErrors() }),
    [version, language, codex, claude],
  );

  useEffect(() => {
    diagnosticsIpc.report(input(), generatedAt).then(setText, (error) => setFailure(describeError(t, error)));
  }, [input, generatedAt, t]);

  const copy = () => {
    if (!text) return;
    setNotice(null);
    const clipboard = typeof navigator !== "undefined" ? navigator.clipboard : undefined;
    if (!clipboard) {
      setNotice({ tone: "bad", text: t("diag.copyFailed") });
      return;
    }
    clipboard.writeText(text).then(
      () => setNotice({ tone: "ok", text: t("diag.copied") }),
      () => setNotice({ tone: "bad", text: t("diag.copyFailed") }),
    );
  };
  const save = async () => {
    setNotice(null);
    try {
      const path = await pickReportPath(reportFileName());
      if (!path) return;
      await diagnosticsIpc.save(path, input(), generatedAt);
      setNotice({ tone: "ok", text: t("diag.saved", { path }) });
    } catch (error) {
      setNotice({ tone: "bad", text: describeError(t, error) });
    }
  };

  return (
    <Dialog
      title={t("diag.reportTitle")}
      onClose={onClose}
      width="max-w-[820px]"
      footer={
        <>
          <Button onClick={onClose}>{t("change.close")}</Button>
          <Button onClick={() => void save()} disabled={!text}>
            {t("diag.save")}
          </Button>
          <Button variant="primary" onClick={copy} disabled={!text}>
            {t("diag.copy")}
          </Button>
        </>
      }
    >
      <div className="space-y-3">
        <Notice>{t("diag.reportHint")}</Notice>
        {!codex || !claude ? <p className="text-[12px] text-ink-faint">{t("diag.reportNoDoctors")}</p> : null}
        {failure ? <Notice tone="bad">{failure}</Notice> : null}
        {text === null && !failure ? <p className="text-[12px] text-ink-faint">{t("diag.building")}</p> : null}
        {text ? <CodeBlock text={text} className="max-h-[48vh] whitespace-pre-wrap [overflow-wrap:anywhere]" /> : null}
        {notice ? <Notice tone={notice.tone}>{notice.text}</Notice> : null}
      </div>
    </Dialog>
  );
}
