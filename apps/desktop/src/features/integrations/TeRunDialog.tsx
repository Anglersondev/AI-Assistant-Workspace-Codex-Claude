import { X } from "lucide-react";
import { lazy, Suspense, useCallback, useEffect, useRef, useState } from "react";
import { trapTab } from "../../components/ui";
import { useI18n, type MessageKey } from "../../i18n";
import { agentIpc, errorDetail, teIpc, type Agent, type TeAction, type TeOutcome, type TePlanRequest } from "../../lib/ipc";
import { openSession, type LiveSession } from "../terminal/sessions";
import { teErrorKey } from "./teView";

const XtermView = lazy(() => import("../terminal/XtermView").then((m) => ({ default: m.XtermView })));

const AGENT_NAMES: Record<Agent, string> = { codex: "Codex", claude: "Claude Code" };
/** Exits are followed by `ExitWatch`; the view only shows output. */
const IGNORE_EXIT = () => {};

export interface TeRunApi {
  plan: (request: TePlanRequest) => Promise<{ id: number; steps: string[] }>;
  start: (id: number, index: number, onEvent: Parameters<typeof teIpc.stepStart>[4]) => ReturnType<typeof teIpc.stepStart>;
  finish: typeof teIpc.finish;
  discard: (id: number) => Promise<void>;
  stop: (session: number) => Promise<void>;
}

const TITLES: Record<TeAction, MessageKey> = {
  install: "te.titleInstall",
  update: "te.titleUpdate",
  uninstall: "te.titleUninstall",
  refresh_catalog: "te.titleCatalog",
  restore: "te.titleRestore",
  apply_proposal: "te.titleApply",
};

type StepState = { kind: "waiting" } | { kind: "running" } | { kind: "done" } | { kind: "failed"; code: number | null } | { kind: "skipped" };

type Phase =
  | { kind: "planning" }
  | { kind: "plan_error"; detail: string; code: string | null }
  | { kind: "ready" }
  | { kind: "running"; index: number }
  | { kind: "checking" }
  | { kind: "done"; outcome: TeOutcome }
  | { kind: "error"; detail: string };

/** Text and tone of an outcome. Only the state read again afterwards decides it. */
export function teOutcomeMessage(outcome: TeOutcome, agent: Agent): { key: MessageKey; values: Record<string, string>; good: boolean } {
  const name = AGENT_NAMES[agent];
  switch (outcome.kind) {
    case "installed":
      return { key: outcome.enabled ? "te.outInstalled" : "te.outInstalledOff", values: { agent: name, version: outcome.version ?? "—" }, good: true };
    case "not_installed_yet":
      return { key: "te.outNotInstalledYet", values: { agent: name }, good: false };
    case "updated":
      return { key: "te.outUpdated", values: { from: outcome.from.slice(0, 7), to: outcome.to.slice(0, 7) }, good: true };
    case "unchanged":
      return { key: "te.outUnchanged", values: { commit: outcome.commit.slice(0, 7) }, good: true };
    case "removed":
      return { key: "te.outRemoved", values: { agent: name }, good: true };
    case "still_installed":
      return { key: "te.outStillInstalled", values: { agent: name }, good: false };
    case "catalog_recorded":
      return { key: "te.outCatalog", values: {}, good: true };
    case "restored":
      return { key: "te.outRestored", values: {}, good: true };
    case "proposal_applied":
      return { key: "te.outApplied", values: { count: String(outcome.applied) }, good: true };
    case "failed":
      return { key: "te.outFailed", values: { step: String(outcome.step + 1), code: outcome.code === null ? "—" : String(outcome.code) }, good: false };
    case "not_confirmed":
      return { key: "te.outNotConfirmed", values: {}, good: false };
  }
}

/** What to do next in the agent itself, after a confirmed install or update. */
function nextKey(outcome: TeOutcome, agent: Agent): MessageKey | null {
  if (outcome.kind === "installed") return agent === "claude" ? "te.nextClaude" : "te.nextCodex";
  if (outcome.kind === "updated") return agent === "claude" ? "te.nextUpdateClaude" : "te.nextUpdateCodex";
  return null;
}

interface TeRunDialogProps {
  request: TePlanRequest;
  /** The account's name, shown so the person sees which folder changes. */
  accountName: string;
  onClose: (changed: boolean) => void;
  api?: TeRunApi;
}

/**
 * Shows the official steps of one action, then runs them one by one in a
 * terminal inside the dialog. A step that fails stops the rest. The result
 * comes from the agent's plugin list, `te doctor` or `te status` read again.
 */
export function TeRunDialog({ request, accountName, onClose, api }: TeRunDialogProps) {
  const { t } = useI18n();
  const dialogBox = useRef<HTMLDivElement>(null);
  const calls = useRef<TeRunApi>(
    api ?? {
      plan: teIpc.plan,
      start: (id, index, onEvent) => teIpc.stepStart(id, index, 100, 16, onEvent),
      finish: teIpc.finish,
      discard: teIpc.discard,
      stop: agentIpc.close,
    },
  ).current;
  const [phase, setPhase] = useState<Phase>({ kind: "planning" });
  const [plan, setPlan] = useState<{ id: number; steps: string[] } | null>(null);
  const [states, setStates] = useState<StepState[]>([]);
  const [sessions, setSessions] = useState<(LiveSession<null> | null)[]>([]);
  const [shown, setShown] = useState(0);
  const primary = useRef<HTMLButtonElement>(null);
  const busy = phase.kind === "running" || phase.kind === "checking";
  const ran = phase.kind === "checking" || phase.kind === "done" || (phase.kind === "error" && sessions.some(Boolean));

  useEffect(() => {
    let live = true;
    calls.plan(request).then(
      (value) => {
        if (!live) {
          void calls.discard(value.id).catch(() => {});
          return;
        }
        setPlan(value);
        setStates(value.steps.map(() => ({ kind: "waiting" })));
        setSessions(value.steps.map(() => null));
        setPhase({ kind: "ready" });
      },
      (error) => live && setPhase({ kind: "plan_error", detail: errorDetail(error), code: teErrorKey(error) }),
    );
    return () => {
      live = false;
    };
  }, [calls, request]);

  useEffect(() => {
    primary.current?.focus();
  }, [phase.kind]);

  const close = () => {
    if (busy) return;
    if (plan && phase.kind === "ready") void calls.discard(plan.id).catch(() => {});
    onClose(ran);
  };

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") close();
      else if (event.key === "Tab" && dialogBox.current) trapTab(event, dialogBox.current);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  const setStep = (index: number, state: StepState) => setStates((all) => all.map((s, i) => (i === index ? state : s)));

  const finish = useCallback(
    (failed: { step: number; code: number | null } | null) => {
      if (!plan) return;
      setPhase({ kind: "checking" });
      calls.finish(plan.id, failed).then(
        (outcome) => setPhase({ kind: "done", outcome }),
        (error) => setPhase({ kind: "error", detail: errorDetail(error) }),
      );
    },
    [calls, plan],
  );

  const startStep = useCallback(
    (index: number) => {
      if (!plan) return;
      setPhase({ kind: "running", index });
      setStep(index, { kind: "running" });
      setShown(index);
      openSession(null, (onEvent) => calls.start(plan.id, index, onEvent)).then(
        (session) => setSessions((all) => all.map((s, i) => (i === index ? session : s))),
        (error) => {
          setStep(index, { kind: "failed", code: null });
          setStates((all) => all.map((s, i) => (i > index ? { kind: "skipped" } : s)));
          setPhase({ kind: "error", detail: errorDetail(error) });
        },
      );
    },
    [calls, plan],
  );

  // A view can report the same exit twice (it replays history when it mounts again).
  const exited = useRef(new Set<number>());
  const onExit = useCallback(
    (index: number, code: number | null) => {
      if (!plan || exited.current.has(index)) return;
      exited.current.add(index);
      if (code === 0) {
        setStep(index, { kind: "done" });
        if (index + 1 < plan.steps.length) startStep(index + 1);
        else finish(null);
        return;
      }
      setStep(index, { kind: "failed", code });
      setStates((all) => all.map((s, i) => (i > index ? { kind: "skipped" } : s)));
      finish({ step: index, code });
    },
    [plan, startStep, finish],
  );

  // One stable handler per step, so watching an exit never restarts a view.
  const onExitRef = useRef(onExit);
  onExitRef.current = onExit;
  const handlers = useRef(new Map<number, (code: number | null) => void>());
  const exitFor = (index: number) => {
    let handler = handlers.current.get(index);
    if (!handler) {
      handler = (code) => onExitRef.current(index, code);
      handlers.current.set(index, handler);
    }
    return handler;
  };

  const shownSession = sessions[shown] ?? null;
  const result = phase.kind === "done" ? teOutcomeMessage(phase.outcome, request.agent) : null;
  const next = phase.kind === "done" ? nextKey(phase.outcome, request.agent) : null;
  const runningIndex = phase.kind === "running" ? phase.index : -1;
  const runningSession = runningIndex >= 0 ? (sessions[runningIndex] ?? null) : null;

  return (
    <div className="fixed inset-0 z-50 grid place-items-center bg-black/40 p-6" onMouseDown={(e) => e.target === e.currentTarget && close()}>
      <div ref={dialogBox}
        role="dialog"
        aria-modal="true"
        aria-labelledby="te-run-title"
        className="flex max-h-full w-full max-w-[780px] flex-col overflow-hidden rounded-xl border border-line bg-surface shadow-2xl"
      >
        <header className="flex items-center justify-between gap-3 border-b border-line px-5 py-3.5">
          <div className="min-w-0">
            <h2 id="te-run-title" className="text-[15px] font-semibold text-ink">
              {t(TITLES[request.action], { agent: AGENT_NAMES[request.agent] })}
            </h2>
            <p className="mt-0.5 truncate text-[12px] text-ink-muted">
              {t("te.forAccount", { account: accountName })}
              {request.project ? ` · ${request.project}` : ""}
            </p>
          </div>
          <button
            type="button"
            onClick={close}
            disabled={busy}
            aria-label={t("change.close")}
            className="grid size-7 shrink-0 place-items-center rounded-md text-ink-faint hover:bg-canvas hover:text-ink disabled:opacity-40"
          >
            <X aria-hidden className="size-4" strokeWidth={1.75} />
          </button>
        </header>

        <div className="min-h-0 flex-1 space-y-3 overflow-y-auto px-5 py-4 text-[13px]">
          {phase.kind === "planning" ? (
            <p role="status" className="text-ink-muted">
              {t("te.planning")}
            </p>
          ) : null}
          {phase.kind === "plan_error" ? (
            <p role="alert" className="rounded-md border border-warn/40 bg-warn/10 px-3 py-2.5 text-ink">
              {phase.code ? t(phase.code as MessageKey) : t("change.failed", { detail: phase.detail })}
            </p>
          ) : null}

          {plan ? (
            <div>
              <div className="mb-1 text-[12px] font-medium text-ink-muted">{t("te.steps")}</div>
              <ol className="space-y-1">
                {plan.steps.map((step, index) => {
                  const state = states[index] ?? { kind: "waiting" };
                  const viewable = sessions[index] !== null && sessions[index] !== undefined;
                  return (
                    <li key={index}>
                      <button
                        type="button"
                        disabled={!viewable}
                        onClick={() => setShown(index)}
                        aria-current={viewable && shown === index ? "step" : undefined}
                        className={`flex w-full items-start gap-2.5 rounded-md border px-2.5 py-2 text-left disabled:cursor-default ${
                          viewable && shown === index ? "border-line-strong bg-canvas" : "border-line"
                        }`}
                      >
                        <span className="mt-px w-4 shrink-0 text-right font-mono text-[11px] text-ink-faint">{index + 1}</span>
                        <code className="selectable min-w-0 flex-1 font-mono text-[11.5px] [overflow-wrap:anywhere] text-ink">{step}</code>
                        <StepBadge state={state} />
                      </button>
                    </li>
                  );
                })}
              </ol>
            </div>
          ) : null}

          {phase.kind === "ready" ? (
            <>
              <p className="leading-relaxed text-ink-muted">{t("te.runsHere")}</p>
              {request.action === "uninstall" ? <p className="leading-relaxed text-ink-muted">{t("te.uninstallKeeps")}</p> : null}
            </>
          ) : null}

          {shownSession ? (
            <div className="h-[260px]">
              <Suspense fallback={null}>
                <XtermView key={shown} session={shownSession} onExit={IGNORE_EXIT} />
              </Suspense>
            </div>
          ) : null}
          {/* The running step reports its exit whether or not it is on screen. */}
          {runningSession ? <ExitWatch key={runningIndex} session={runningSession} onExit={exitFor(runningIndex)} /> : null}

          {phase.kind === "checking" ? (
            <p role="status" className="text-ink-muted">
              {t("te.checking")}
            </p>
          ) : null}
          {result ? (
            <div
              role="status"
              className={`space-y-1.5 rounded-md border px-3 py-2.5 ${result.good ? "border-ok/40 bg-ok/10" : "border-warn/40 bg-warn/10"} text-ink [overflow-wrap:anywhere]`}
            >
              <p>{t(result.key, result.values)}</p>
              {next ? <p className="text-ink-muted">{t(next)}</p> : null}
            </div>
          ) : null}
          {phase.kind === "error" ? (
            <p role="alert" className="rounded-md border border-bad/40 bg-bad/10 px-3 py-2.5 text-ink">
              {t("change.failed", { detail: phase.detail })}
            </p>
          ) : null}
        </div>

        <footer className="flex items-center justify-end gap-2 border-t border-line px-5 py-3">
          {phase.kind === "ready" || phase.kind === "planning" ? (
            <>
              <button
                type="button"
                onClick={close}
                className="h-8 rounded-md border border-line px-3 text-[12px] font-medium text-ink hover:border-line-strong"
              >
                {t("change.cancel")}
              </button>
              <button
                ref={primary}
                type="button"
                onClick={() => startStep(0)}
                disabled={phase.kind !== "ready" || !plan || plan.steps.length === 0}
                className="h-8 rounded-md bg-accent px-3 text-[12px] font-semibold text-on-accent hover:opacity-90 disabled:opacity-60"
              >
                {t("te.run")}
              </button>
            </>
          ) : phase.kind === "running" ? (
            <button
              type="button"
              disabled={!sessions[phase.index]}
              onClick={() => {
                const session = sessions[phase.index];
                if (session) void calls.stop(session.info.id).catch(() => {});
              }}
              className="h-8 rounded-md border border-line px-3 text-[12px] font-medium text-ink hover:border-line-strong disabled:opacity-50"
            >
              {t("setup.stop")}
            </button>
          ) : (
            <button
              ref={primary}
              type="button"
              onClick={close}
              disabled={busy}
              className="h-8 rounded-md border border-line px-3 text-[12px] font-medium text-ink hover:border-line-strong disabled:opacity-50"
            >
              {t("change.close")}
            </button>
          )}
        </footer>
      </div>
    </div>
  );
}

/** Follows the exit of a step whose terminal is not on screen. */
function ExitWatch({ session, onExit }: { session: LiveSession<null>; onExit: (code: number | null) => void }) {
  useEffect(() => session.subscribe((event) => event.kind === "exit" && onExit(event.code)), [session, onExit]);
  return null;
}

function StepBadge({ state }: { state: StepState }) {
  const { t } = useI18n();
  const [label, tone] =
    state.kind === "running"
      ? [t("te.stepRunning"), "text-accent"]
      : state.kind === "done"
        ? [t("te.stepDone"), "text-ok"]
        : state.kind === "failed"
          ? [t("te.stepFailed", { code: state.code === null ? "—" : String(state.code) }), "text-bad"]
          : state.kind === "skipped"
            ? [t("te.stepSkipped"), "text-ink-faint"]
            : [t("te.stepWaiting"), "text-ink-faint"];
  return <span className={`shrink-0 text-[11px] font-medium ${tone}`}>{label}</span>;
}
