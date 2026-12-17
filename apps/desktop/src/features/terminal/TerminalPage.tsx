import { ExternalLink, FolderOpen, Play, Users, X } from "lucide-react";
import { lazy, Suspense, useCallback, useEffect, useMemo, useState } from "react";
import { Panel, SectionTitle } from "../../components/Panel";
import { StatusDot } from "../../components/StatusDot";
import { useI18n, type MessageKey } from "../../i18n";
import { AccountsDialog } from "../accounts/AccountsDialog";
import {
  accountsIpc,
  agentIpc,
  errorDetail,
  type AccountsView,
  pickFolder,
  type Agent,
  type CapabilityReport,
  type ExternalTerminal,
  type LaunchRequest,
  type LaunchSpec,
  type SessionStart,
  type WorkMode,
} from "../../lib/ipc";
import { AGENT_NAMES } from "../../lib/agents";
import { displayCommand, effortChoices, modelChoices, planAvailable } from "./options";
import { startSession, type LiveSession } from "./sessions";
import { filterSessions, NO_FILTER, projectName, type SessionFilter } from "./sessionFilter";
import { AccountChip, AppearanceMenu, FilterMenu, FocusButton, FormToggle, LayoutPicker, Pane } from "./TerminalChrome";
import { columnsFor, loadPrefs, savePrefs, type TerminalPrefs } from "./terminalPrefs";

// xterm.js is most of the interface's code; load it only when a session opens.
const XtermView = lazy(() => import("./XtermView").then((module) => ({ default: module.XtermView })));

/** Pause in typing before the command preview is asked for again. */
const PLAN_DELAY_MS = 150;

const STARTS: [SessionStart, MessageKey][] = [
  ["new", "term.startNew"],
  ["continue_last", "term.startContinue"],
  ["history", "term.startHistory"],
];

function Segmented<T extends string>({ value, options, onChange, label }: { value: T; options: [T, string][]; onChange: (v: T) => void; label: string }) {
  return (
    <div role="radiogroup" aria-label={label} className="flex flex-wrap gap-1 rounded-md border border-line bg-canvas p-0.5">
      {options.map(([option, text]) => (
        <button
          key={option}
          type="button"
          role="radio"
          aria-checked={value === option}
          onClick={() => onChange(option)}
          className={`rounded px-2.5 py-1 text-[12px] ${value === option ? "bg-surface-raised text-ink shadow-[0_0_0_1px_var(--line)]" : "text-ink-muted hover:text-ink"}`}
        >
          {text}
        </button>
      ))}
    </div>
  );
}

function Labeled({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <label className="block space-y-1.5">
      <span className="text-[12px] font-medium text-ink-muted">{label}</span>
      {children}
    </label>
  );
}

const selectClass = "h-8 w-full rounded-md border border-line bg-canvas px-2 text-[12px] text-ink";

export function TerminalPage({
  sessions,
  onSessions,
  focusMode = false,
  onFocusMode = () => {},
}: {
  sessions: LiveSession[];
  /** Takes a function of the current list, so a change made while a session was starting is not undone. */
  onSessions: (change: (list: LiveSession[]) => LiveSession[]) => void;
  /** Only the terminals: no form, full width. */
  focusMode?: boolean;
  onFocusMode?: () => void;
}) {
  const { t } = useI18n();
  const [agent, setAgent] = useState<Agent>("codex");
  const [project, setProject] = useState<string | null>(null);
  const [start, setStart] = useState<SessionStart>("new");
  const [mode, setMode] = useState<WorkMode>("work");
  const [model, setModel] = useState<string>("");
  const [effort, setEffort] = useState<string>("");
  const [prompt, setPrompt] = useState("");
  const [report, setReport] = useState<CapabilityReport | null>(null);
  const [reportError, setReportError] = useState<string | null>(null);
  const [plan, setPlan] = useState<LaunchSpec | null>(null);
  const [planError, setPlanError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [active, setActive] = useState<number | null>(sessions.at(-1)?.info.id ?? null);
  const [, setTick] = useState(0);
  const [prefs, setPrefsState] = useState<TerminalPrefs>(loadPrefs);
  const [external, setExternal] = useState<ExternalTerminal | null>(null);
  const [profiles, setProfiles] = useState<{ kind: "idle" } | { kind: "loading" } | { kind: "ready"; names: string[] } | { kind: "error"; detail: string }>({
    kind: "idle",
  });
  const [opened, setOpened] = useState<string | null>(null);
  const [accountsView, setAccountsView] = useState<AccountsView | null>(null);
  const [managing, setManaging] = useState(false);
  const [filter, setFilter] = useState<SessionFilter>(NO_FILTER);

  const setPrefs = useCallback((patch: Partial<TerminalPrefs>) => {
    setPrefsState((previous) => {
      const next = { ...previous, ...patch };
      savePrefs(next);
      return next;
    });
  }, []);
  const appearance = useMemo(
    () => ({ theme: prefs.theme, font: prefs.font, fontSize: prefs.fontSize, cursor: prefs.cursor, blink: prefs.blink }),
    [prefs.theme, prefs.font, prefs.fontSize, prefs.cursor, prefs.blink],
  );
  const openIn = external ? prefs.openIn : "app";
  const accounts = useMemo(() => accountsView?.accounts ?? [], [accountsView]);
  const account = accounts.find((a) => a.id === prefs.account) ?? null;
  const accountId = account?.id ?? null;

  const loadAccounts = useCallback(() => {
    accountsIpc.view().then(setAccountsView, () => setAccountsView(null));
  }, []);
  useEffect(loadAccounts, [loadAccounts]);

  useEffect(() => {
    let current = true;
    agentIpc.external().then(
      (value) => current && setExternal(value),
      () => current && setExternal(null),
    );
    return () => {
      current = false;
    };
  }, []);

  const loadProfiles = () => {
    setProfiles({ kind: "loading" });
    agentIpc.profiles().then(
      (names) => setProfiles({ kind: "ready", names }),
      (error) => setProfiles({ kind: "error", detail: errorDetail(error) }),
    );
  };

  useEffect(() => {
    let current = true;
    setReport(null);
    setReportError(null);
    setModel("");
    setEffort("");
    agentIpc.capabilities(agent, accountId).then(
      (value) => current && setReport(value),
      (error) => current && setReportError(errorDetail(error)),
    );
    return () => {
      current = false;
    };
  }, [agent, accountId]);

  const caps = report?.capabilities ?? null;
  const models = useMemo(() => modelChoices(caps), [caps]);
  const efforts = useMemo(() => effortChoices(caps, model || null), [caps, model]);
  const canPlan = planAvailable(caps);

  const request: LaunchRequest | null = project
    ? { agent, project, start, mode, model: model || null, effort: effort || null, prompt: start === "new" && prompt.trim() ? prompt : null, account: accountId }
    : null;
  const requestKey = JSON.stringify(request);

  useEffect(() => {
    if (!request || !caps) {
      setPlan(null);
      setPlanError(null);
      return;
    }
    let current = true;
    // Typing the first message changes the request on every key. The preview
    // is asked for once the typing pauses, not once per key.
    const timer = window.setTimeout(() => {
      agentIpc.plan(request).then(
        (spec) => {
          if (!current) return;
          setPlan(spec);
          setPlanError(null);
        },
        (error) => {
          if (!current) return;
          setPlan(null);
          setPlanError(errorDetail(error));
        },
      );
    }, PLAN_DELAY_MS);
    return () => {
      current = false;
      window.clearTimeout(timer);
    };
    // requestKey captures every field of the request.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [requestKey, caps]);

  const choose = async () => {
    const folder = await pickFolder().catch(() => null);
    if (folder) setProject(folder);
  };

  const launch = async () => {
    if (!request || !plan) return;
    setBusy(true);
    setOpened(null);
    try {
      if (openIn === "system" && external) {
        await agentIpc.openExternal(request, external.has_profiles ? prefs.profile : null);
        setOpened(t("term.openedExternal", { app: external.name }));
        setPrompt("");
        return;
      }
      const session = await startSession(request);
      onSessions((list) => [...list, session]);
      setActive(session.info.id);
      setPrompt("");
    } catch (error) {
      setPlanError(t("term.error", { detail: errorDetail(error) }));
    } finally {
      setBusy(false);
    }
  };

  const onExit = useCallback(() => setTick((n) => n + 1), []);
  // A session that ends while its tab is not the one shown has no view to
  // report it; its tab must still stop showing it as running.
  useEffect(() => {
    const stops = sessions.filter((s) => s.exitCode === undefined).map((s) => s.onExit(onExit));
    return () => stops.forEach((stop) => stop());
  }, [sessions, onExit]);
  const close = (session: LiveSession) => {
    if (session.exitCode === undefined) void agentIpc.close(session.info.id).catch(() => {});
    const rest = sessions.filter((s) => s !== session);
    onSessions((list) => list.filter((s) => s !== session));
    if (active === session.info.id) setActive(rest.at(-1)?.info.id ?? null);
  };
  const visible = filterSessions(sessions, filter);
  const current = visible.find((s) => s.info.id === active) ?? visible.at(-1) ?? null;
  const title = (s: LiveSession) => `${AGENT_NAMES[s.request.agent]} · ${projectName(s.request.project)}`;
  const accountOf = (s: LiveSession) => accounts.find((a) => a.id === s.request.account) ?? null;
  const chip = (s: LiveSession, inTab = false) => {
    const owner = accountOf(s);
    return owner ? <AccountChip name={owner.name} color={owner.color} collapsible={inTab} /> : null;
  };
  const projectOptions = [...new Set(sessions.map((s) => s.request.project))].map((path) => [path, projectName(path)] as [string, string]);
  const accountOptions: [string, string][] = [["default", t("account.default")], ...accounts.map((a) => [a.id, a.name] as [string, string])];
  // With no session open the form is the only way forward, so it stays visible.
  const showForm = (prefs.showForm || sessions.length === 0) && !focusMode;
  const exited = (s: LiveSession) =>
    s.exitCode !== undefined ? <p className="px-2 py-1 text-[12px] text-ink-faint">{t("term.exited", { code: s.exitCode ?? "—" })}</p> : null;
  const profileNames = profiles.kind === "ready" ? profiles.names : [];
  const profileOptions = prefs.profile && !profileNames.includes(prefs.profile) ? [prefs.profile, ...profileNames] : profileNames;

  return (
    <div className={`mx-auto flex h-full ${focusMode ? "gap-2" : "gap-5"} ${prefs.layout === "tabs" && !focusMode ? "max-w-[1280px]" : ""}`}>
      {managing ? (
        <AccountsDialog
          onClose={(changed) => {
            setManaging(false);
            if (changed) loadAccounts();
          }}
        />
      ) : null}
      {showForm ? (
      <Panel className="w-[340px] shrink-0 space-y-4 self-start p-4">
        <SectionTitle>{t("term.new")}</SectionTitle>
        <Segmented label={t("term.agent")} value={agent} onChange={setAgent} options={[["codex", AGENT_NAMES.codex], ["claude", AGENT_NAMES.claude]]} />
        <Labeled label={t("account.label")}>
          <div className="flex gap-1.5">
            <select className={selectClass} value={accountId ?? ""} onChange={(e) => setPrefs({ account: e.target.value || null })}>
              <option value="">{t("account.default")}</option>
              {accounts.map((a) => (
                <option key={a.id} value={a.id}>
                  {a.name}
                </option>
              ))}
            </select>
            <button
              type="button"
              onClick={() => setManaging(true)}
              title={t("account.manage")}
              aria-label={t("account.manage")}
              className="grid h-8 w-9 shrink-0 place-items-center rounded-md border border-line text-ink-muted hover:border-line-strong hover:text-ink"
            >
              <Users aria-hidden className="size-3.5" strokeWidth={1.75} />
            </button>
          </div>
        </Labeled>
        {account && !(agent === "claude" ? account.claude_dir : account.codex_dir) ? (
          <p className="text-[11px] text-ink-faint">{t("account.agentUsesDefault", { agent: AGENT_NAMES[agent] })}</p>
        ) : null}
        {reportError ? (
          <p role="alert" className="text-[12px] text-warn">
            {reportError === "outside_app" ? t("error.outsideApp") : t("term.missingAgent", { agent: AGENT_NAMES[agent] })}
          </p>
        ) : !report ? (
          <p className="text-[12px] text-ink-faint">{t("term.loading")}</p>
        ) : report.problems.length ? (
          <p className="text-[12px] text-warn">{t("term.capsProblem", { detail: report.problems.join("; ") })}</p>
        ) : null}

        <Labeled label={t("term.project")}>
          <button type="button" onClick={() => void choose()} className="flex h-8 w-full items-center gap-2 rounded-md border border-line bg-canvas px-2 text-left text-[12px] text-ink hover:border-line-strong">
            <FolderOpen aria-hidden className="size-3.5 shrink-0 text-ink-faint" strokeWidth={1.75} />
            <span className={`truncate ${project ? "font-mono" : "text-ink-faint"}`}>{project ?? t("term.chooseFolder")}</span>
          </button>
        </Labeled>

        <Labeled label={t("term.start")}>
          <Segmented label={t("term.start")} value={start} onChange={setStart} options={STARTS.map(([v, k]) => [v, t(k)])} />
        </Labeled>

        <Labeled label={t("term.mode")}>
          <Segmented
            label={t("term.mode")}
            value={mode}
            onChange={setMode}
            options={canPlan ? [["work", t("term.modeWork")], ["plan", t("term.modePlan")]] : [["work", t("term.modeWork")]]}
          />
        </Labeled>

        <div className="grid grid-cols-2 gap-3">
          <Labeled label={t("term.model")}>
            <select className={selectClass} value={model} onChange={(e) => { setModel(e.target.value); setEffort(""); }} disabled={!caps}>
              <option value="">{t("term.default")}</option>
              {models.map((m) => (
                <option key={m.value} value={m.value}>{m.label}</option>
              ))}
            </select>
          </Labeled>
          <Labeled label={t("term.effort")}>
            <select className={selectClass} value={effort} onChange={(e) => setEffort(e.target.value)} disabled={!caps || efforts.length === 0}>
              <option value="">{t("term.default")}</option>
              {efforts.map((level) => (
                <option key={level} value={level}>{level}</option>
              ))}
            </select>
          </Labeled>
        </div>

        {start === "new" ? (
          <Labeled label={t("term.prompt")}>
            <textarea value={prompt} onChange={(e) => setPrompt(e.target.value)} rows={3} className="w-full resize-y rounded-md border border-line bg-canvas p-2 text-[12px] text-ink" />
          </Labeled>
        ) : null}

        {external ? (
          <Labeled label={t("term.openIn")}>
            <Segmented
              label={t("term.openIn")}
              value={openIn}
              onChange={(value) => setPrefs({ openIn: value })}
              options={[
                ["app", t("term.openApp")],
                ["system", external.name],
              ]}
            />
          </Labeled>
        ) : null}

        {openIn === "system" && external?.has_profiles ? (
          <div className="space-y-1.5">
            <Labeled label={t("term.profile")}>
              <select className={selectClass} value={prefs.profile ?? ""} onChange={(e) => setPrefs({ profile: e.target.value || null })}>
                <option value="">{t("term.profileDefault")}</option>
                {profileOptions.map((name) => (
                  <option key={name} value={name}>
                    {name}
                  </option>
                ))}
              </select>
            </Labeled>
            <button
              type="button"
              onClick={loadProfiles}
              disabled={profiles.kind === "loading"}
              className="h-7 rounded-md border border-line px-2.5 text-[12px] text-ink hover:border-line-strong disabled:opacity-50"
            >
              {profiles.kind === "loading" ? t("term.loadingProfiles") : t("term.loadProfiles")}
            </button>
            <p className="text-[11px] leading-relaxed text-ink-faint">
              {t("term.profileHint")} {profileNames.includes("Pro") ? t("term.profileBlack") : null}
            </p>
            {profiles.kind === "error" ? <p className="text-[12px] text-warn">{t("term.profilesError", { detail: profiles.detail })}</p> : null}
          </div>
        ) : null}

        {plan ? (
          <div className="space-y-1.5">
            <span className="text-[12px] font-medium text-ink-muted">{t("term.command")}</span>
            <pre className="selectable max-h-28 overflow-auto rounded-md border border-line bg-canvas p-2 font-mono text-[11px] whitespace-pre-wrap [overflow-wrap:anywhere] text-ink-muted">{displayCommand(plan.program, plan.args, plan.env ?? [])}</pre>
          </div>
        ) : null}
        {planError ? <p role="alert" className="text-[12px] text-bad">{planError}</p> : null}

        <button
          type="button"
          onClick={() => void launch()}
          disabled={!plan || busy}
          className="inline-flex h-8 w-full items-center justify-center gap-1.5 rounded-md bg-accent text-[12px] font-semibold text-on-accent disabled:opacity-40"
        >
          {openIn === "system" && external ? (
            <ExternalLink aria-hidden className="size-3.5" strokeWidth={2} />
          ) : (
            <Play aria-hidden className="size-3.5" strokeWidth={2} />
          )}
          {openIn === "system" && external ? t("term.launchExternal", { app: external.name }) : t("term.launch")}
        </button>
        {opened ? (
          <p role="status" className="text-[12px] text-ink-muted">
            {opened}
          </p>
        ) : null}
      </Panel>
      ) : null}

      <div className="flex min-w-0 flex-1 flex-col">
        <div className="mb-2 flex items-center gap-2">
          {focusMode || sessions.length === 0 ? null : <FormToggle shown={prefs.showForm} onToggle={() => setPrefs({ showForm: !prefs.showForm })} />}
          <div role="tablist" className="flex min-w-0 flex-1 gap-1 overflow-x-auto">
            {visible.map((s) => (
              <div key={s.info.id} className={`@container flex min-w-28 shrink grow-0 basis-56 items-center rounded-md border ${s.info.id === current?.info.id ? "border-line-strong bg-surface" : "border-transparent"}`}>
                <button type="button" role="tab" aria-selected={s.info.id === current?.info.id} title={title(s)} onClick={() => setActive(s.info.id)} className="flex min-w-0 flex-1 items-center gap-2 px-2.5 py-1 text-[12px] text-ink">
                  <StatusDot tone={s.exitCode === undefined ? "ok" : "idle"} />
                  <span className="truncate">{title(s)}</span>
                  {chip(s, true)}
                </button>
                <button type="button" aria-label={t("term.close")} title={t("term.close")} onClick={() => close(s)} className="px-1.5 text-ink-faint hover:text-ink">
                  <X aria-hidden className="size-3.5" />
                </button>
              </div>
            ))}
          </div>
          {sessions.length > 1 ? (
            <FilterMenu
              filter={filter}
              onChange={setFilter}
              agents={[["codex", "Codex"], ["claude", "Claude"]]}
              accounts={accountOptions}
              projects={projectOptions}
              shown={visible.length}
              total={sessions.length}
            />
          ) : null}
          <LayoutPicker value={prefs.layout} onChange={(layout) => setPrefs({ layout })} />
          <AppearanceMenu prefs={prefs} onChange={setPrefs} />
          <FocusButton on={focusMode} onToggle={onFocusMode} />
        </div>
        <div className="min-h-[420px] flex-1">
          {sessions.length === 0 ? (
            <Panel className="grid h-full place-items-center p-8 text-center text-ink-faint">{t("term.empty")}</Panel>
          ) : visible.length === 0 ? (
            <Panel className="grid h-full place-items-center p-8 text-center text-ink-faint">{t("filter.none")}</Panel>
          ) : prefs.layout === "tabs" ? (
            current ? (
              <div className="flex h-full flex-col">
                <div className="min-h-0 flex-1">
                  <Suspense fallback={null}>
                    <XtermView key={current.info.id} session={current} onExit={onExit} appearance={appearance} />
                  </Suspense>
                </div>
                {exited(current)}
              </div>
            ) : null
          ) : (
            <div
              className="grid h-full gap-2"
              style={{ gridTemplateColumns: `repeat(${columnsFor(prefs.layout, visible.length)}, minmax(0, 1fr))`, gridAutoRows: "minmax(220px, 1fr)" }}
            >
              {visible.map((s) => (
                <Pane
                  key={s.info.id}
                  title={title(s)}
                  badge={chip(s)}
                  running={s.exitCode === undefined}
                  active={s.info.id === current?.info.id}
                  onFocus={() => setActive(s.info.id)}
                  onMaximize={() => {
                    setActive(s.info.id);
                    setPrefs({ layout: "tabs" });
                  }}
                  onClose={() => close(s)}
                  footer={exited(s)}
                >
                  <Suspense fallback={null}>
                    <XtermView session={s} onExit={onExit} appearance={appearance} focus={s.info.id === current?.info.id} />
                  </Suspense>
                </Pane>
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
