import { ArrowLeft, FolderOpen, LogIn, LogOut, Pencil, Plus, Trash2, X } from "lucide-react";
import { lazy, Suspense, useCallback, useEffect, useRef, useState } from "react";
import { trapTab } from "../../components/ui";
import { useI18n, type MessageKey } from "../../i18n";
import {
  accountEnv,
  accountsIpc,
  agentIpc,
  errorDetail,
  loginCommand,
  pickFolder,
  type Account,
  type AccountColor,
  type AccountDraft,
  type AccountsView,
  type Agent,
  type AgentAuth,
  type LoginAction,
  type LoginMethod,
  LOGIN_METHODS,
  type SessionInfo,
  type TerminalEvent,
} from "../../lib/ipc";
import { displayCommand } from "../terminal/options";
import { openSession, type LiveSession } from "../terminal/sessions";
import { AccountChip } from "../terminal/TerminalChrome";
import { Choice } from "../../components/Popover";

const XtermView = lazy(() => import("../terminal/XtermView").then((m) => ({ default: m.XtermView })));

const AGENTS: [Agent, string][] = [
  ["claude", "Claude Code"],
  ["codex", "Codex CLI"],
];
const DEFAULT = "default";

export interface AccountsApi {
  view: () => Promise<AccountsView>;
  suggest: (name: string) => Promise<{ claude_dir: string; codex_dir: string }>;
  save: (draft: AccountDraft) => Promise<Account>;
  remove: (id: string) => Promise<void>;
  auth: (account: string | null) => Promise<AgentAuth[]>;
  login: (account: string | null, agent: Agent, action: LoginAction, method: LoginMethod, onEvent: (event: TerminalEvent) => void) => Promise<SessionInfo>;
  stop: (id: number) => Promise<void>;
}

const realApi: AccountsApi = {
  view: accountsIpc.view,
  suggest: accountsIpc.suggest,
  save: accountsIpc.save,
  remove: accountsIpc.remove,
  auth: agentIpc.auth,
  login: (account, agent, action, method, onEvent) => accountsIpc.login(account, agent, action, method, 100, 16, onEvent),
  stop: agentIpc.close,
};

/** Interface text for each error the backend can give about an account. */
const ERRORS: Record<string, MessageKey> = {
  "account.empty_name": "account.errEmptyName",
  "account.name_too_long": "account.errNameTooLong",
  "account.duplicate_name": "account.errDuplicateName",
  "account.no_folder": "account.errNoFolder",
  "account.not_absolute": "account.errNotAbsolute",
  "account.default_folder": "account.errDefaultFolder",
  "account.folder_in_use": "account.errFolderInUse",
  "account.not_a_folder": "account.errNotAFolder",
};

function errorText(error: unknown, t: (key: MessageKey, values?: Record<string, string | number>) => string): string {
  const code = typeof error === "object" && error && "code" in error ? String((error as { code: unknown }).code) : "";
  const key = ERRORS[code];
  return key ? t(key) : errorDetail(error);
}

type Mode =
  | { kind: "list" }
  | { kind: "edit"; draft: AccountDraft; touched: boolean; error: string | null; saving: boolean }
  | { kind: "remove"; account: Account; error: string | null }
  | { kind: "login"; account: Account | null; agent: Agent; action: LoginAction };

type AuthEntry = AgentAuth[] | "loading" | "error";

function StatusText({ entry, agent }: { entry: AuthEntry | undefined; agent: Agent }) {
  const { t } = useI18n();
  if (entry === undefined || entry === "loading") return <span className="text-ink-faint">{t("account.checking")}</span>;
  if (entry === "error") return <span className="text-warn">{t("account.statusError")}</span>;
  const auth = entry.find((a) => a.agent === agent)?.auth;
  if (!auth) return <span className="text-ink-faint">{t("account.notInstalled")}</span>;
  if (auth.state === "signed_in")
    return (
      <span className="text-ok">
        {t("account.signedIn")}
        {auth.method ? <span className="text-ink-faint"> · {auth.method}</span> : null}
      </span>
    );
  if (auth.state === "signed_out") return <span className="text-ink-muted">{t("account.signedOut")}</span>;
  return <span className="text-warn">{t("account.unknown")}</span>;
}

/**
 * Accounts: several sign-ins kept apart by giving each its own configuration
 * folder, as Claude Code and Codex document. Sign-in and sign-out run the
 * CLI's own commands in a terminal here; the app never sees a password or token.
 */
export function AccountsDialog({ onClose, api = realApi }: { onClose: (changed: boolean) => void; api?: AccountsApi }) {
  const { t } = useI18n();
  const dialogBox = useRef<HTMLDivElement>(null);
  const [view, setView] = useState<AccountsView | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [auth, setAuth] = useState<Record<string, AuthEntry>>({});
  const [mode, setMode] = useState<Mode>({ kind: "list" });
  const changed = useRef(false);

  const readAuth = useCallback(
    (key: string) => {
      setAuth((previous) => ({ ...previous, [key]: "loading" }));
      api.auth(key === DEFAULT ? null : key).then(
        (states) => setAuth((previous) => ({ ...previous, [key]: states })),
        () => setAuth((previous) => ({ ...previous, [key]: "error" })),
      );
    },
    [api],
  );

  const load = useCallback(() => {
    api.view().then(
      (next) => {
        setView(next);
        setLoadError(null);
        readAuth(DEFAULT);
        for (const account of next.accounts) readAuth(account.id);
      },
      (error) => setLoadError(errorDetail(error)),
    );
  }, [api, readAuth]);

  useEffect(load, [load]);

  const busy = mode.kind === "login";
  const close = () => onClose(changed.current);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !busy) close();
      else if (event.key === "Tab" && dialogBox.current) trapTab(event, dialogBox.current);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  // New account: folders follow the name until the person edits them.
  const editing = mode.kind === "edit" ? mode : null;
  const suggestFor = editing && !editing.draft.id && !editing.touched ? editing.draft.name : null;
  useEffect(() => {
    if (suggestFor === null) return;
    let current = true;
    const timer = window.setTimeout(() => {
      api.suggest(suggestFor).then(
        (folders) =>
          current &&
          setMode((m) => (m.kind === "edit" && !m.touched ? { ...m, draft: { ...m.draft, claude_dir: folders.claude_dir, codex_dir: folders.codex_dir } } : m)),
        () => {},
      );
    }, 200);
    return () => {
      current = false;
      window.clearTimeout(timer);
    };
  }, [suggestFor, api]);

  const startNew = () =>
    setMode({
      kind: "edit",
      draft: { id: null, name: "", color: (view?.colors[(view.accounts.length + 1) % view.colors.length] ?? "blue") as AccountColor, claude_dir: null, codex_dir: null },
      touched: false,
      error: null,
      saving: false,
    });

  const save = () => {
    if (mode.kind !== "edit") return;
    setMode({ ...mode, saving: true, error: null });
    api.save(mode.draft).then(
      () => {
        changed.current = true;
        setMode({ kind: "list" });
        load();
      },
      (error) => setMode({ ...mode, saving: false, error: errorText(error, t) }),
    );
  };

  const remove = () => {
    if (mode.kind !== "remove") return;
    api.remove(mode.account.id).then(
      () => {
        changed.current = true;
        setMode({ kind: "list" });
        load();
      },
      (error) => setMode({ ...mode, error: errorDetail(error) }),
    );
  };

  const title =
    mode.kind === "edit" ? t(mode.draft.id ? "account.editTitle" : "account.newTitle") : mode.kind === "login" ? t(mode.action === "login" ? "account.loginTitle" : "account.logoutTitle") : t("account.title");

  return (
    <div className="fixed inset-0 z-50 grid place-items-center bg-black/40 p-6" onMouseDown={(e) => e.target === e.currentTarget && !busy && close()}>
      <div ref={dialogBox} role="dialog" aria-modal="true" aria-labelledby="accounts-title" className="flex max-h-full w-full max-w-[760px] flex-col overflow-hidden rounded-xl border border-line bg-surface shadow-2xl">
        <header className="flex items-center gap-2 border-b border-line px-5 py-3.5">
          {mode.kind !== "list" && mode.kind !== "login" ? (
            <button type="button" aria-label={t("account.back")} onClick={() => setMode({ kind: "list" })} className="grid size-7 place-items-center rounded-md text-ink-faint hover:text-ink">
              <ArrowLeft aria-hidden className="size-4" strokeWidth={1.75} />
            </button>
          ) : null}
          <h2 id="accounts-title" className="flex-1 text-[15px] font-semibold text-ink">
            {title}
          </h2>
          <button type="button" onClick={close} disabled={busy} aria-label={t("change.close")} className="grid size-7 place-items-center rounded-md text-ink-faint hover:bg-canvas hover:text-ink disabled:opacity-40">
            <X aria-hidden className="size-4" strokeWidth={1.75} />
          </button>
        </header>

        <div className="min-h-0 flex-1 space-y-3 overflow-y-auto px-5 py-4 text-[13px]">
          {loadError ? (
            <p role="alert" className="text-bad">
              {loadError === "outside_app" ? t("error.outsideApp") : loadError}
            </p>
          ) : null}
          {view && view.overriding_env.length > 0 && mode.kind === "list" ? (
            <p role="alert" className="rounded-md border border-warn/40 bg-warn/10 px-3 py-2.5 leading-relaxed text-ink">
              {t("account.overrides", { vars: view.overriding_env.join(", ") })}
            </p>
          ) : null}

          {mode.kind === "list" && view ? (
            <>
              <p className="leading-relaxed text-ink-muted">{t("account.intro")}</p>
              <ul className="space-y-2">
                <AccountRow
                  name={t("account.default")}
                  color={null}
                  folders={{ claude: view.default_claude, codex: view.default_codex }}
                  entry={auth[DEFAULT]}
                  onLogin={(agent, action) => setMode({ kind: "login", account: null, agent, action })}
                />
                {view.accounts.map((account) => (
                  <AccountRow
                    key={account.id}
                    name={account.name}
                    color={account.color}
                    folders={{ claude: account.claude_dir, codex: account.codex_dir }}
                    entry={auth[account.id]}
                    onLogin={(agent, action) => setMode({ kind: "login", account, agent, action })}
                    onEdit={() => setMode({ kind: "edit", draft: { ...account }, touched: true, error: null, saving: false })}
                    onRemove={() => setMode({ kind: "remove", account, error: null })}
                  />
                ))}
              </ul>
              <button type="button" onClick={startNew} className="inline-flex h-8 items-center gap-1.5 rounded-md border border-line px-3 text-[12px] font-medium text-ink hover:border-line-strong">
                <Plus aria-hidden className="size-3.5" strokeWidth={2} />
                {t("account.add")}
              </button>
              <p className="text-[11px] leading-relaxed text-ink-faint">{t("account.privacy")}</p>
            </>
          ) : null}

          {mode.kind === "edit" && view ? (
            <AccountForm
              draft={mode.draft}
              colors={view.colors}
              error={mode.error}
              onChange={(draft, touched) => setMode({ ...mode, draft, touched: mode.touched || touched, error: null })}
            />
          ) : null}

          {mode.kind === "remove" ? (
            <div className="space-y-2">
              <p className="leading-relaxed text-ink">{t("account.removeConfirm", { name: mode.account.name })}</p>
              <p className="leading-relaxed text-ink-muted">{t("account.removeKeeps")}</p>
              {mode.error ? (
                <p role="alert" className="text-bad">
                  {mode.error}
                </p>
              ) : null}
            </div>
          ) : null}

          {mode.kind === "login" ? (
            <LoginRunner
              api={api}
              account={mode.account}
              agent={mode.agent}
              action={mode.action}
              onDone={() => {
                const key = mode.account?.id ?? DEFAULT;
                readAuth(key);
                changed.current = true;
              }}
              onBack={() => setMode({ kind: "list" })}
              entry={auth[mode.account?.id ?? DEFAULT]}
            />
          ) : null}
        </div>

        {mode.kind === "edit" || mode.kind === "remove" ? (
          <footer className="flex items-center justify-end gap-2 border-t border-line px-5 py-3">
            <button type="button" onClick={() => setMode({ kind: "list" })} className="h-8 rounded-md border border-line px-3 text-[12px] font-medium text-ink hover:border-line-strong">
              {t("change.cancel")}
            </button>
            {mode.kind === "edit" ? (
              <button type="button" onClick={save} disabled={mode.saving} className="h-8 rounded-md bg-accent px-3 text-[12px] font-semibold text-on-accent hover:opacity-90 disabled:opacity-60">
                {t("account.save")}
              </button>
            ) : (
              <button type="button" onClick={remove} className="h-8 rounded-md bg-bad px-3 text-[12px] font-semibold text-white hover:opacity-90">
                {t("account.remove")}
              </button>
            )}
          </footer>
        ) : null}
      </div>
    </div>
  );
}

function AccountRow({
  name,
  color,
  folders,
  entry,
  onLogin,
  onEdit,
  onRemove,
}: {
  name: string;
  color: AccountColor | null;
  folders: Record<Agent, string | null>;
  entry: AuthEntry | undefined;
  onLogin: (agent: Agent, action: LoginAction) => void;
  onEdit?: () => void;
  onRemove?: () => void;
}) {
  const { t } = useI18n();
  const signedIn = (agent: Agent) => Array.isArray(entry) && entry.find((a) => a.agent === agent)?.auth?.state === "signed_in";
  const installed = (agent: Agent) => Array.isArray(entry) && !!entry.find((a) => a.agent === agent)?.auth;
  return (
    <li className="rounded-lg border border-line p-3">
      <div className="mb-2 flex items-center gap-2">
        {color ? <AccountChip name={name} color={color} /> : <span className="text-[13px] font-semibold text-ink">{name}</span>}
        <span className="flex-1" />
        {onEdit ? (
          <button type="button" aria-label={t("account.edit")} title={t("account.edit")} onClick={onEdit} className="grid size-7 place-items-center rounded-md text-ink-faint hover:text-ink">
            <Pencil aria-hidden className="size-3.5" strokeWidth={1.75} />
          </button>
        ) : null}
        {onRemove ? (
          <button type="button" aria-label={t("account.remove")} title={t("account.remove")} onClick={onRemove} className="grid size-7 place-items-center rounded-md text-ink-faint hover:text-bad">
            <Trash2 aria-hidden className="size-3.5" strokeWidth={1.75} />
          </button>
        ) : null}
      </div>
      <dl className="space-y-1.5">
        {AGENTS.map(([agent, label]) => {
          const own = folders[agent];
          return (
            <div key={agent} className="grid grid-cols-[96px_1fr_auto] items-center gap-2 text-[12px]">
              <dt className="text-ink-faint">{label}</dt>
              <dd className="min-w-0">
                {own || color === null ? (
                  <>
                    <StatusText entry={entry} agent={agent} />
                    <div className="selectable truncate font-mono text-[11px] text-ink-faint" title={own ?? ""}>
                      {own ?? "—"}
                    </div>
                  </>
                ) : (
                  <span className="text-ink-faint">{t("account.usesDefault")}</span>
                )}
              </dd>
              <dd className="flex gap-1">
                {(own || color === null) && installed(agent) ? (
                  signedIn(agent) ? (
                    <button type="button" onClick={() => onLogin(agent, "logout")} className="inline-flex h-7 items-center gap-1 rounded-md border border-line px-2 text-[11px] text-ink hover:border-line-strong">
                      <LogOut aria-hidden className="size-3" strokeWidth={2} />
                      {t("account.logout")}
                    </button>
                  ) : (
                    <button type="button" onClick={() => onLogin(agent, "login")} className="inline-flex h-7 items-center gap-1 rounded-md bg-accent px-2 text-[11px] font-semibold text-on-accent hover:opacity-90">
                      <LogIn aria-hidden className="size-3" strokeWidth={2} />
                      {t("account.login")}
                    </button>
                  )
                ) : null}
              </dd>
            </div>
          );
        })}
      </dl>
    </li>
  );
}

function AccountForm({
  draft,
  colors,
  error,
  onChange,
}: {
  draft: AccountDraft;
  colors: AccountColor[];
  error: string | null;
  onChange: (draft: AccountDraft, touchedFolders: boolean) => void;
}) {
  const { t } = useI18n();
  const folder = (agent: Agent, label: string) => {
    const key = agent === "claude" ? "claude_dir" : "codex_dir";
    const value = draft[key];
    return (
      <div className="space-y-1.5">
        <label className="flex items-center gap-2 text-[12px] font-medium text-ink">
          <input type="checkbox" checked={value !== null} onChange={(e) => onChange({ ...draft, [key]: e.target.checked ? "" : null }, true)} />
          {t("account.useFolder", { agent: label })}
        </label>
        {value !== null ? (
          <div className="flex gap-1.5">
            <input
              aria-label={t("account.folderFor", { agent: label })}
              value={value}
              onChange={(e) => onChange({ ...draft, [key]: e.target.value }, true)}
              className="h-8 min-w-0 flex-1 rounded-md border border-line bg-canvas px-2 font-mono text-[12px] text-ink"
            />
            <button
              type="button"
              onClick={() => void pickFolder().then((chosen) => chosen && onChange({ ...draft, [key]: chosen }, true), () => {})}
              className="inline-flex h-8 items-center gap-1 rounded-md border border-line px-2 text-[12px] text-ink hover:border-line-strong"
            >
              <FolderOpen aria-hidden className="size-3.5" strokeWidth={1.75} />
              {t("account.choose")}
            </button>
          </div>
        ) : null}
      </div>
    );
  };
  return (
    <div className="space-y-4">
      <label className="block space-y-1.5">
        <span className="text-[12px] font-medium text-ink-muted">{t("account.name")}</span>
        <input
          autoFocus
          value={draft.name}
          maxLength={40}
          placeholder={t("account.namePlaceholder")}
          onChange={(e) => onChange({ ...draft, name: e.target.value }, false)}
          className="h-8 w-full rounded-md border border-line bg-canvas px-2 text-[13px] text-ink"
        />
      </label>
      <div className="space-y-1.5">
        <span className="text-[12px] font-medium text-ink-muted">{t("account.color")}</span>
        <div role="radiogroup" aria-label={t("account.color")} className="flex gap-2">
          {colors.map((color) => (
            <button
              key={color}
              type="button"
              role="radio"
              aria-checked={draft.color === color}
              aria-label={t(`accent.${color}` as MessageKey)}
              onClick={() => onChange({ ...draft, color }, false)}
              className={`size-6 rounded-full ${draft.color === color ? "ring-2 ring-ink ring-offset-2 ring-offset-surface" : ""}`}
              style={{ background: `var(--account-${color})` }}
            />
          ))}
        </div>
      </div>
      {folder("claude", "Claude Code")}
      {folder("codex", "Codex CLI")}
      <p className="text-[11px] leading-relaxed text-ink-faint">{t("account.folderHint")}</p>
      {error ? (
        <p role="alert" className="rounded-md border border-bad/40 bg-bad/10 px-3 py-2 text-ink">
          {error}
        </p>
      ) : null}
    </div>
  );
}

const METHOD_NAMES: Record<Exclude<LoginMethod, "default">, MessageKey> = {
  device_code: "account.methodDevice",
  console: "account.methodConsole",
  sso: "account.methodSso",
};
const methodName = (agent: Agent, method: LoginMethod): MessageKey =>
  method === "default" ? (agent === "claude" ? "account.methodClaude" : "account.methodChatgpt") : METHOD_NAMES[method];

/** Shows the official command, runs it in a terminal on request and reads the status again after. */
function LoginRunner({
  api,
  account,
  agent,
  action,
  onDone,
  onBack,
  entry,
}: {
  api: AccountsApi;
  account: Account | null;
  agent: Agent;
  action: LoginAction;
  onDone: () => void;
  onBack: () => void;
  entry: AuthEntry | undefined;
}) {
  const { t } = useI18n();
  const [session, setSession] = useState<LiveSession<null> | null>(null);
  const [state, setState] = useState<"ready" | "starting" | "running" | "done" | "error">("ready");
  const [error, setError] = useState<string | null>(null);
  const [method, setMethod] = useState<LoginMethod>("default");
  const env = accountEnv(account, agent);
  const [program, ...args] = loginCommand(agent, action, method);
  const finished = useRef(false);

  const run = () => {
    setState("starting");
    openSession(null, (onEvent) => api.login(account?.id ?? null, agent, action, method, onEvent)).then(
      (opened) => {
        setSession(opened);
        setState("running");
      },
      (failure) => {
        setError(errorDetail(failure));
        setState("error");
      },
    );
  };
  const onExit = useCallback(() => {
    if (finished.current) return;
    finished.current = true;
    setState("done");
    onDone();
  }, [onDone]);

  return (
    <div className="space-y-3">
      <div className="flex items-center gap-2 text-[12px] text-ink-muted">
        {account ? <AccountChip name={account.name} color={account.color} /> : <span className="font-medium text-ink">{t("account.default")}</span>}
        <span>· {agent === "claude" ? "Claude Code" : "Codex CLI"}</span>
      </div>
      {action === "login" && state === "ready" ? (
        <div>
          <div className="mb-1 text-[12px] font-medium text-ink-muted">{t("account.method")}</div>
          <Choice label={t("account.method")} value={method} onChange={setMethod} options={LOGIN_METHODS[agent].map((m) => [m, t(methodName(agent, m))] as [LoginMethod, string])} />
          {method === "device_code" || method === "console" ? (
            <p className="mt-1.5 text-[12px] leading-relaxed text-ink-muted">{t(method === "console" ? "account.methodConsoleHint" : "account.methodDeviceHint")}</p>
          ) : null}
        </div>
      ) : null}
      <div>
        <div className="mb-1 text-[12px] font-medium text-ink-muted">{t("term.command")}</div>
        <pre className="selectable rounded-md border border-line bg-canvas p-2.5 font-mono text-[12px] whitespace-pre-wrap [overflow-wrap:anywhere] text-ink">
          {displayCommand(program ?? "", args, env ? [env] : [])}
        </pre>
      </div>
      {state === "ready" || state === "starting" ? <p className="leading-relaxed text-ink-muted">{t(action === "logout" ? "account.logoutExplain" : method === "device_code" ? "account.loginExplainDevice" : "account.loginExplain")}</p> : null}
      {session ? (
        <div className="h-[260px]">
          <Suspense fallback={null}>
            <XtermView session={session} onExit={onExit} />
          </Suspense>
        </div>
      ) : null}
      {state === "done" ? (
        <p role="status" className="rounded-md border border-line px-3 py-2.5 text-ink">
          {t("account.after")} <StatusText entry={entry} agent={agent} />
        </p>
      ) : null}
      {error ? (
        <p role="alert" className="rounded-md border border-bad/40 bg-bad/10 px-3 py-2.5 text-ink">
          {t("change.failed", { detail: error })}
        </p>
      ) : null}
      <div className="flex justify-end gap-2">
        {state === "running" && session ? (
          <button type="button" onClick={() => void api.stop(session.info.id).catch(() => {})} className="h-8 rounded-md border border-line px-3 text-[12px] font-medium text-ink hover:border-line-strong">
            {t("setup.stop")}
          </button>
        ) : (
          <button type="button" onClick={onBack} disabled={state === "starting"} className="h-8 rounded-md border border-line px-3 text-[12px] font-medium text-ink hover:border-line-strong disabled:opacity-50">
            {t("account.back")}
          </button>
        )}
        {state === "ready" || state === "starting" ? (
          <button type="button" onClick={run} disabled={state === "starting"} className="h-8 rounded-md bg-accent px-3 text-[12px] font-semibold text-on-accent hover:opacity-90 disabled:opacity-60">
            {t("setup.run")}
          </button>
        ) : null}
      </div>
    </div>
  );
}
