import { ChevronDown, ChevronRight, FolderOpen } from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import { Field, Panel, SectionTitle } from "../../components/Panel";
import { StatusLabel } from "../../components/StatusDot";
import { useI18n, type MessageKey } from "../../i18n";
import {
  type Account,
  type Agent,
  errorDetail,
  pickFolder,
  TE_MECHANISMS,
  TE_PROFILES,
  teIpc,
  type TeAgentView,
  type TeMechanism,
  type TeMechanisms,
  type TePlanRequest,
  type TeProfile,
  type TeProjectView,
  type TeView,
} from "../../lib/ipc";
import { useCheck } from "../../lib/useCheck";
import { formatCount, formatPercent } from "./rtkView";
import { TeRunDialog, type TeRunApi } from "./TeRunDialog";
import { agentActions, catalogPresent, profileOf, pluginTone, sameMechanisms, shortCommit, teErrorKey, teHeadline } from "./teView";

const AGENT_NAMES: Record<Agent, string> = { codex: "Codex CLI", claude: "Claude Code" };
const BUTTON = "h-7 shrink-0 rounded-md px-3 text-[12px] font-medium disabled:opacity-50";
const PRIMARY = `${BUTTON} bg-accent text-on-accent hover:opacity-90`;
const SECONDARY = `${BUTTON} border border-line text-ink hover:border-line-strong`;
const SELECT = "h-7 rounded-md border border-line bg-canvas px-2 text-[12px] text-ink";

const ACTION_LABELS: Record<ReturnType<typeof agentActions>[number], MessageKey> = {
  install: "setup.install",
  update: "setup.update",
  uninstall: "te.uninstall",
  refresh_catalog: "te.refreshCatalog",
};
const PROFILE_LABELS: Record<TeProfile, MessageKey> = { economy: "te.profileEconomy", balanced: "te.profileBalanced", full: "te.profileFull" };
const PROFILE_HINTS: Record<TeProfile, MessageKey> = { economy: "te.profileEconomyHint", balanced: "te.profileBalancedHint", full: "te.profileFullHint" };
const MECHANISM_LABELS: Record<TeMechanism, MessageKey> = { microskills: "te.microskills", toolprune: "te.toolprune", loopguard: "te.loopguard" };
const MECHANISM_HINTS: Record<TeMechanism, MessageKey> = { microskills: "te.microskillsHint", toolprune: "te.toolpruneHint", loopguard: "te.loopguardHint" };

export interface TeApi {
  view: typeof teIpc.view;
  project: typeof teIpc.project;
  setConfig: typeof teIpc.setConfig;
  checkUpdate: typeof teIpc.checkUpdate;
  pickFolder: () => Promise<string | null>;
  run?: TeRunApi;
}

const DEFAULT_API: TeApi = {
  view: teIpc.view,
  project: teIpc.project,
  setConfig: teIpc.setConfig,
  checkUpdate: teIpc.checkUpdate,
  pickFolder,
};

function Disclosure({ label, children }: { label: string; children: React.ReactNode }) {
  const [open, setOpen] = useState(false);
  const Chevron = open ? ChevronDown : ChevronRight;
  return (
    <div>
      <button
        type="button"
        onClick={() => setOpen(!open)}
        aria-expanded={open}
        className="inline-flex h-7 items-center gap-1 rounded-md px-1 text-[12px] font-medium text-ink-muted hover:text-ink"
      >
        <Chevron aria-hidden className="size-3.5" strokeWidth={1.75} />
        {label}
      </button>
      {open ? children : null}
    </div>
  );
}

function AgentRow({ agent, view, onRun }: { agent: TeAgentView; view: TeView; onRun: (action: TePlanRequest["action"]) => void }) {
  const { t } = useI18n();
  const { tone, label } = pluginTone(agent.plugin);
  const plugin = agent.plugin;
  const installed = plugin?.state === "installed" ? plugin : null;
  const catalog = agent.agent === "claude" ? catalogPresent(view.doctor) : null;
  return (
    <div className="space-y-2 px-4 py-3">
      <div className="flex flex-wrap items-center justify-between gap-x-3 gap-y-2">
        <div className="flex min-w-0 flex-wrap items-center gap-x-3 gap-y-1">
          <span className="w-[110px] shrink-0 text-[13px] font-medium text-ink">{AGENT_NAMES[agent.agent]}</span>
          <StatusLabel tone={tone}>
            {t(label)}
            {installed?.version ? ` · ${installed.version}` : ""}
          </StatusLabel>
          {agent.version ? <span className="font-mono text-[11px] text-ink-faint">{agent.version}</span> : null}
        </div>
        <div className="flex shrink-0 flex-wrap items-center gap-2">
          {agentActions(agent, view).map((action) => (
            <button
              key={action}
              type="button"
              disabled={action === "install" && (!view.python?.ok || !view.git)}
              className={action === "install" ? PRIMARY : SECONDARY}
              onClick={() => onRun(action)}
            >
              {t(ACTION_LABELS[action])}
            </button>
          ))}
        </div>
      </div>
      {plugin?.state === "unknown" ? <p className="text-[12px] text-warn [overflow-wrap:anywhere]">{plugin.detail}</p> : null}
      {agent.within_tested === false && agent.tested ? (
        <p className="text-[12px] leading-relaxed text-ink-muted">{t("te.untested", { low: agent.tested.low, high: agent.tested.high })}</p>
      ) : null}
      {installed && !installed.from_app_clone ? (
        <p className="text-[12px] leading-relaxed text-ink-muted [overflow-wrap:anywhere]">{t("te.otherSource", { source: installed.source ?? "—" })}</p>
      ) : null}
      {installed ? <p className="text-[12px] leading-relaxed text-ink-muted">{t(agent.agent === "claude" ? "te.firstRunClaude" : "te.firstRunCodex")}</p> : null}
      {installed && catalog === false ? <p className="text-[12px] leading-relaxed text-ink-muted">{t("te.catalogMissing")}</p> : null}
    </div>
  );
}

function UpdateCheck({ check }: { check: TeApi["checkUpdate"] }) {
  const { t } = useI18n();
  const [state, setState] = useState<{ kind: "idle" } | { kind: "checking" } | { kind: "ready"; current: string; latest: string } | { kind: "error"; detail: string }>({ kind: "idle" });
  return (
    <div className="flex flex-wrap items-center gap-2">
      <button
        type="button"
        className={SECONDARY}
        disabled={state.kind === "checking"}
        onClick={() => {
          setState({ kind: "checking" });
          check().then(
            (r) => setState({ kind: "ready", ...r }),
            (e) => setState({ kind: "error", detail: teErrorKey(e) ? t(teErrorKey(e) as MessageKey) : errorDetail(e) }),
          );
        }}
      >
        {state.kind === "checking" ? t("setup.checkingUpdates") : t("setup.checkUpdates")}
      </button>
      <span role="status" className="text-[12px] text-ink-muted">
        {state.kind === "ready"
          ? state.current === state.latest
            ? t("te.upToDate", { commit: shortCommit(state.current) })
            : t("te.updateAvailable", { from: shortCommit(state.current), to: shortCommit(state.latest) })
          : state.kind === "error"
            ? t("change.failed", { detail: state.detail })
            : null}
      </span>
    </div>
  );
}

function Ledger({ project }: { project: TeProjectView }) {
  const { t, language } = useI18n();
  const ledger = project.status?.ledger;
  if (!ledger) return null;
  const sessions = ledger.imported_sessions ? `${formatCount(ledger.sessions, language)} + ${formatCount(ledger.imported_sessions, language)}` : formatCount(ledger.sessions, language);
  const stats = [
    { label: t("te.sessions"), value: sessions },
    { label: t("te.sessionCost"), value: formatCount(ledger.effective_tokens, language) },
    { label: t("te.overhead"), value: `${formatCount(ledger.overhead_tokens, language)} · ${formatPercent(ledger.overhead_frac * 100, language)}%` },
    { label: t("te.nudges"), value: formatCount(ledger.nudges, language) },
  ];
  return (
    <div>
      <div className="mb-2 text-[12px] font-medium text-ink-muted">{t("te.ledgerTitle")}</div>
      <dl className="grid grid-cols-2 gap-3 sm:grid-cols-4">
        {stats.map((stat) => (
          <div key={stat.label} className="min-w-0">
            <dt className="truncate text-[11px] text-ink-faint">{stat.label}</dt>
            <dd className="mt-0.5 truncate font-mono text-[15px] text-ink">{stat.value}</dd>
          </div>
        ))}
      </dl>
      <p className="mt-2 text-[11px] leading-relaxed text-ink-faint">
        {t("te.ledgerNote")} {t("metrics.source")}: <code className="font-mono">te status</code>
      </p>
      {ledger.fallback_sessions > 0 ? (
        <p className="mt-1 text-[11px] text-ink-faint">{t("te.ledgerApprox", { count: String(ledger.fallback_sessions), total: String(ledger.priced_sessions) })}</p>
      ) : null}
    </div>
  );
}

function Mechanisms({
  view,
  project,
  current,
  set,
  onSaved,
}: {
  view: TeView;
  project: string;
  current: TeMechanisms;
  set: TeApi["setConfig"];
  onSaved: (values: TeMechanisms) => void;
}) {
  const { t } = useI18n();
  const [draft, setDraft] = useState<TeMechanisms>(current);
  const [global, setGlobal] = useState(false);
  const [save, setSave] = useState<{ kind: "idle" } | { kind: "saving" } | { kind: "saved"; values: TeMechanisms } | { kind: "error"; detail: string }>({ kind: "idle" });
  useEffect(() => setDraft(current), [current]);
  const profile = profileOf(draft, view.profiles);
  const callsModel = (mechanism: TeMechanism, value: string) => view.values.find(([m]) => m === mechanism)?.[1].find(([v]) => v === value)?.[1] ?? false;
  const anyModel = TE_MECHANISMS.some((m) => callsModel(m, draft[m]));
  const changed = global || !sameMechanisms(draft, current);

  const apply = () => {
    setSave({ kind: "saving" });
    const values = TE_MECHANISMS.map((m) => [m, draft[m]] as [TeMechanism, string]);
    set(project, values, global).then(
      (read) => {
        setSave({ kind: "saved", values: read });
        onSaved(read);
      },
      (e) => setSave({ kind: "error", detail: errorDetail(e) }),
    );
  };

  return (
    <div className="space-y-3">
      <div className="text-[12px] font-medium text-ink-muted">{t("te.mechanisms")}</div>
      <div role="radiogroup" aria-label={t("te.profile")} className="grid grid-cols-2 gap-2 sm:grid-cols-4">
        {TE_PROFILES.map((p) => {
          const values = view.profiles.find((v) => v.profile === p)?.values;
          const on = profile === p;
          return (
            <button
              key={p}
              type="button"
              role="radio"
              aria-checked={on}
              disabled={!values}
              onClick={() => values && setDraft(values)}
              className={`rounded-lg border px-3 py-2 text-left ${on ? "border-accent bg-accent/10" : "border-line hover:border-line-strong"}`}
            >
              <div className="text-[12px] font-semibold text-ink">{t(PROFILE_LABELS[p])}</div>
              <div className="mt-0.5 text-[11px] leading-snug text-ink-muted">{t(PROFILE_HINTS[p])}</div>
            </button>
          );
        })}
        <div role="radio" aria-checked={profile === null} aria-disabled className={`rounded-lg border px-3 py-2 ${profile === null ? "border-accent bg-accent/10" : "border-line opacity-60"}`}>
          <div className="text-[12px] font-semibold text-ink">{t("te.profileCustom")}</div>
          <div className="mt-0.5 text-[11px] leading-snug text-ink-muted">{t("te.profileCustomHint")}</div>
        </div>
      </div>

      <div className="space-y-2">
        {TE_MECHANISMS.map((m) => {
          const options = view.values.find(([key]) => key === m)?.[1] ?? [];
          return (
            <div key={m} className="grid gap-x-3 gap-y-1 sm:grid-cols-[150px_220px_1fr] sm:items-center">
              <label htmlFor={`te-${m}`} className="text-[12px] font-medium text-ink">
                {t(MECHANISM_LABELS[m])}
              </label>
              <select id={`te-${m}`} value={draft[m]} onChange={(e) => setDraft({ ...draft, [m]: e.target.value })} className={SELECT}>
                {options.some(([v]) => v === draft[m]) ? null : <option value={draft[m]}>{draft[m]}</option>}
                {options.map(([value, model]) => (
                  <option key={value} value={value}>
                    {model ? `${value} · ${t("te.callsModel")}` : value}
                  </option>
                ))}
              </select>
              <p className="text-[11px] leading-snug text-ink-faint">{t(MECHANISM_HINTS[m])}</p>
            </div>
          );
        })}
      </div>
      {anyModel ? <p className="text-[12px] leading-relaxed text-ink-muted">{t("te.callsModelNote")}</p> : null}

      <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
        <fieldset className="flex flex-wrap items-center gap-3 text-[12px] text-ink">
          <legend className="sr-only">{t("te.scope")}</legend>
          <label className="inline-flex items-center gap-1.5">
            <input type="radio" name="te-scope" checked={!global} onChange={() => setGlobal(false)} />
            {t("te.scopeProject")}
          </label>
          <label className="inline-flex items-center gap-1.5">
            <input type="radio" name="te-scope" checked={global} onChange={() => setGlobal(true)} />
            {t("te.scopeGlobal")}
          </label>
        </fieldset>
        <button type="button" className={PRIMARY} disabled={!changed || save.kind === "saving"} onClick={apply}>
          {save.kind === "saving" ? t("te.saving") : t("te.apply")}
        </button>
        <span role="status" className="text-[12px] text-ink-muted [overflow-wrap:anywhere]">
          {save.kind === "saved"
            ? t("te.saved", { values: TE_MECHANISMS.map((m) => `${m}=${save.values[m]}`).join(" · ") })
            : save.kind === "error"
              ? t("change.failed", { detail: save.detail })
              : null}
        </span>
      </div>
      {global ? <p className="text-[11px] text-ink-faint">{t("te.scopeGlobalHint")}</p> : null}
    </div>
  );
}

function Pruning({ project, onRun }: { project: TeProjectView; onRun: (action: "restore" | "apply_proposal") => void }) {
  const { t } = useI18n();
  const status = project.status;
  if (!status) return null;
  const list = (items: string[]) =>
    items.length === 0 ? (
      <span className="text-ink-faint">—</span>
    ) : (
      <span className="flex flex-wrap gap-1">
        {items.map((item) => (
          <code key={item} className="rounded border border-line bg-canvas px-1.5 py-px font-mono text-[11px] text-ink">
            {item}
          </code>
        ))}
      </span>
    );
  const waiting = status.proposal.filter((item) => !status.applied.includes(item));
  return (
    <div className="space-y-2 text-[12px]">
      <div className="font-medium text-ink-muted">{t("te.pruning")}</div>
      <div className="grid gap-x-3 gap-y-1.5 sm:grid-cols-[150px_1fr]">
        <span className="text-ink-faint">{t("te.proposal")}</span>
        {list(status.proposal)}
        <span className="text-ink-faint">{t("te.applied")}</span>
        {list(status.applied)}
      </div>
      <div className="flex flex-wrap gap-2">
        {status.toolprune === "propose" && waiting.length > 0 ? (
          <button type="button" className={PRIMARY} onClick={() => onRun("apply_proposal")}>
            {t("te.applyProposal")}
          </button>
        ) : null}
        {status.applied.length > 0 ? (
          <button type="button" className={SECONDARY} onClick={() => onRun("restore")}>
            {t("te.restore")}
          </button>
        ) : null}
      </div>
    </div>
  );
}

type ProjectRead = { kind: "idle" } | { kind: "loading" } | { kind: "ready"; value: TeProjectView } | { kind: "error"; detail: string };

function ProjectBlock({
  view,
  account,
  api,
  reload,
  onRun,
}: {
  view: TeView;
  account: string | null;
  api: TeApi;
  /** Bumped after an action on this project, to read it again. */
  reload: number;
  onRun: (request: TePlanRequest) => void;
}) {
  const { t } = useI18n();
  const [folder, setFolder] = useState<string | null>(null);
  const firstInstalled = view.agents.find((a) => a.plugin?.state === "installed")?.agent ?? "claude";
  const [agent, setAgent] = useState<Agent>(firstInstalled);
  const [read, setRead] = useState<ProjectRead>({ kind: "idle" });
  const generation = useRef(0);

  const load = useCallback(() => {
    if (!folder) return;
    const mine = ++generation.current;
    setRead({ kind: "loading" });
    api.project(folder, agent, account).then(
      (value) => mine === generation.current && setRead({ kind: "ready", value }),
      (e) => mine === generation.current && setRead({ kind: "error", detail: teErrorKey(e) ? t(teErrorKey(e) as MessageKey) : errorDetail(e) }),
    );
  }, [api, folder, agent, account, t]);
  useEffect(() => load(), [load, reload]);

  const value = read.kind === "ready" ? read.value : null;
  return (
    <div className="space-y-4 border-t border-line px-4 py-3">
      <div className="flex flex-wrap items-center gap-2 text-[12px]">
        <span className="font-medium text-ink-muted">{t("te.project")}</span>
        <code className="min-w-0 flex-1 truncate font-mono text-[12px] text-ink" title={folder ?? undefined}>
          {folder ?? t("term.noFolder")}
        </code>
        <button
          type="button"
          className={`${SECONDARY} inline-flex items-center gap-1.5`}
          onClick={() => void api.pickFolder().then((chosen) => chosen && setFolder(chosen), () => {})}
        >
          <FolderOpen aria-hidden className="size-3.5" strokeWidth={1.75} />
          {t("term.chooseFolder")}
        </button>
        <label htmlFor="te-agent" className="text-ink-muted">
          {t("te.seenBy")}
        </label>
        <select id="te-agent" value={agent} onChange={(e) => setAgent(e.target.value as Agent)} className={SELECT}>
          {view.agents.map((a) => (
            <option key={a.agent} value={a.agent}>
              {AGENT_NAMES[a.agent]}
            </option>
          ))}
        </select>
      </div>
      {!folder ? <p className="text-[12px] text-ink-faint">{t("te.projectHint")}</p> : null}
      {read.kind === "loading" ? (
        <p role="status" className="text-[12px] text-ink-muted">
          {t("status.checking")}
        </p>
      ) : null}
      {read.kind === "error" ? (
        <p role="alert" className="text-[12px] text-warn [overflow-wrap:anywhere]">
          {read.detail}
        </p>
      ) : null}
      {value ? (
        <>
          {value.status_error ? <p className="text-[12px] text-warn [overflow-wrap:anywhere]">{t("te.statusFailed", { detail: value.status_error })}</p> : null}
          {value.status?.warnings.map((w) => (
            <p key={w} className="text-[12px] text-warn [overflow-wrap:anywhere]">
              {w}
            </p>
          ))}
          <Ledger project={value} />
          {value.mechanisms && folder ? (
            <Mechanisms
              view={view}
              project={folder}
              current={value.mechanisms}
              set={api.setConfig}
              onSaved={(values) => setRead({ kind: "ready", value: { ...value, mechanisms: values, profile: profileOf(values, view.profiles) } })}
            />
          ) : null}
          <Pruning project={value} onRun={(action) => onRun({ action, agent, account, project: folder })} />
          {value.microskills ? (
            <Disclosure label={t("te.facts")}>
              <pre className="selectable mt-1 max-h-56 overflow-auto rounded-md border border-line bg-canvas p-2.5 font-mono text-[11.5px] whitespace-pre-wrap [overflow-wrap:anywhere] text-ink-muted">
                {value.microskills}
              </pre>
            </Disclosure>
          ) : null}
        </>
      ) : null}
    </div>
  );
}

/**
 * TokenEconomizer: Microsoft's official plugin, installed per agent and per
 * account folder by its own commands. Everything shown is read from the
 * agent's plugin list, `te doctor`, `te status` and `te config show`.
 */
export function TokenEconomizerPanel({
  accounts,
  onManageAccounts,
  generation = 0,
  api = DEFAULT_API,
}: {
  accounts: Account[];
  onManageAccounts: () => void;
  /** Bumped by the page's refresh button. */
  generation?: number;
  api?: TeApi;
}) {
  const { t } = useI18n();
  const [account, setAccount] = useState<string | null>(null);
  const load = useCallback(() => api.view(account), [api, account]);
  const { run, refresh } = useCheck<TeView | null>(load, null);
  const [running, setRunning] = useState<TePlanRequest | null>(null);
  const [projectKey, setProjectKey] = useState(0);
  const view = run.value;
  const headline = teHeadline(view, run.status === "loading");
  const accountName = accounts.find((a) => a.id === account)?.name ?? t("account.default");

  // The page's refresh button; a new account already reads again by itself.
  const refreshRef = useRef(refresh);
  refreshRef.current = refresh;
  const first = useRef(true);
  useEffect(() => {
    if (first.current) {
      first.current = false;
      return;
    }
    void refreshRef.current();
  }, [generation]);

  const python = view?.python;
  return (
    <section>
      <SectionTitle>TokenEconomizer</SectionTitle>
      <Panel>
        <div className="flex items-start justify-between gap-6 px-4 pt-4 pb-3">
          <div className="min-w-0 flex-1">
            <p className="text-[13px] text-ink-muted">{t("te.desc")}</p>
            <dl className="mt-2 text-[12px]">
              <Field label="Python">{python ? `${python.version}${python.ok ? "" : ` (${t("te.pythonOld")})`}` : view ? t("te.pythonMissing") : "—"}</Field>
              <Field label={t("te.clone")}>
                {!view
                  ? "—"
                  : view.clone.state === "official"
                    ? `${t("te.cloneOfficial")} · ${shortCommit(view.clone.commit)}`
                    : view.clone.state === "missing"
                      ? t("te.cloneMissing")
                      : t("te.cloneOther")}
              </Field>
              <Field label={t("card.path")}>{view?.clone_dir ?? "—"}</Field>
            </dl>
          </div>
          <StatusLabel tone={headline.tone}>{t(headline.label, headline.values)}</StatusLabel>
        </div>

        {run.status === "error" ? (
          <p role="alert" className="mx-4 mb-3 rounded-md border border-warn/40 bg-warn/10 px-3 py-2 text-[12px] text-ink">
            {run.reason === "outside_app" ? t("error.outsideApp") : t("error.generic", { detail: run.detail })}
          </p>
        ) : null}
        {view?.clone.state === "other" ? (
          <p role="alert" className="mx-4 mb-3 rounded-md border border-bad/40 bg-bad/10 px-3 py-2 text-[12px] text-ink [overflow-wrap:anywhere]">
            {t("te.cloneOtherHint", { path: view.clone_dir, detail: view.clone.detail })}
          </p>
        ) : null}
        {view && !python?.ok ? <p className="mx-4 mb-3 text-[12px] leading-relaxed text-warn">{t("te.pythonNeeded")}</p> : null}
        {view && !view.git ? <p className="mx-4 mb-3 text-[12px] leading-relaxed text-warn">{t("te.errNoGit")}</p> : null}

        {view ? (
        <div className="flex flex-wrap items-center gap-2 border-t border-line px-4 py-2.5 text-[12px]">
          <label htmlFor="te-account" className="font-medium text-ink-muted">
            {t("account.label")}
          </label>
          <select id="te-account" value={account ?? ""} onChange={(e) => setAccount(e.target.value || null)} className={SELECT}>
            <option value="">{t("account.default")}</option>
            {accounts.map((a) => (
              <option key={a.id} value={a.id}>
                {a.name}
              </option>
            ))}
          </select>
          <button type="button" onClick={onManageAccounts} className="h-7 rounded-md border border-line px-2 text-[12px] text-ink hover:border-line-strong">
            {t("account.manage")}
          </button>
          <span className="text-ink-faint">{t("te.accountHint")}</span>
        </div>
        ) : null}

        {view ? (
          <div className="divide-y divide-line border-t border-line">
            {view.agents.map((agent) => (
              <AgentRow key={agent.agent} agent={agent} view={view} onRun={(action) => setRunning({ action, agent: agent.agent, account, project: null })} />
            ))}
          </div>
        ) : null}

        {view?.clone.state === "official" ? (
          <div className="space-y-2 border-t border-line px-4 py-3">
            <UpdateCheck check={api.checkUpdate} />
            {view.doctor ? (
              <Disclosure label={t("te.doctor")}>
                <ul className="selectable mt-1 space-y-0.5 rounded-md border border-line bg-canvas p-2.5 font-mono text-[11.5px] text-ink-muted">
                  {view.doctor.map(([name, text], index) => (
                    <li key={index} className="[overflow-wrap:anywhere]">
                      <span className="inline-block w-[92px] text-ink-faint">{name}</span>
                      {text}
                    </li>
                  ))}
                </ul>
              </Disclosure>
            ) : null}
          </div>
        ) : null}

        {view?.clone.state === "official" && python?.ok ? <ProjectBlock view={view} account={account} api={api} reload={projectKey} onRun={setRunning} /> : null}
      </Panel>

      {running ? (
        <TeRunDialog
          request={running}
          accountName={accountName}
          api={api.run}
          onClose={(changed) => {
            const project = running.project;
            setRunning(null);
            if (!changed) return;
            void refresh();
            if (project) setProjectKey((k) => k + 1);
          }}
        />
      ) : null}
    </section>
  );
}
