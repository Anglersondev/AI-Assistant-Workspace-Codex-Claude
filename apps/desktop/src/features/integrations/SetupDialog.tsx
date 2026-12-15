import { X } from "lucide-react";
import { lazy, Suspense, useCallback, useEffect, useRef, useState } from "react";
import { useI18n, type MessageKey } from "../../i18n";
import { agentIpc, errorDetail, rtkSetupIpc, type Manager, type SetupAction, type SetupOutcome } from "../../lib/ipc";
import { trapTab } from "../../components/ui";
import { openSession, type LiveSession } from "../terminal/sessions";

const XtermView = lazy(() => import("../terminal/XtermView").then((m) => ({ default: m.XtermView })));

type Step =
  | { kind: "ready" }
  | { kind: "starting" }
  | { kind: "running"; session: LiveSession<null> }
  | { kind: "checking"; session: LiveSession<null> }
  | { kind: "done"; session: LiveSession<null>; outcome: SetupOutcome }
  | { kind: "error"; detail: string; session?: LiveSession<null> };

export interface SetupApi {
  start: (onEvent: Parameters<typeof rtkSetupIpc.start>[4]) => ReturnType<typeof rtkSetupIpc.start>;
  finish: (id: number, exit: number | null) => Promise<SetupOutcome>;
  stop: (id: number) => Promise<void>;
}

const TITLES: Record<SetupAction, MessageKey> = {
  install: "setup.titleInstall",
  update: "setup.titleUpdate",
  uninstall: "setup.titleUninstall",
};

/** Text and tone of an outcome. Only `rtk --version` and `rtk gain`, run again afterwards, decide it. */
export function outcomeMessage(outcome: SetupOutcome): { key: MessageKey; values: Record<string, string>; good: boolean } {
  switch (outcome.kind) {
    case "installed":
      return { key: "setup.outInstalled", values: { version: outcome.version, path: outcome.path }, good: true };
    case "not_found_yet":
      return { key: "setup.outNotFoundYet", values: {}, good: false };
    case "updated":
      return { key: "setup.outUpdated", values: { from: outcome.from, to: outcome.to }, good: true };
    case "unchanged":
      return { key: "setup.outUnchanged", values: { version: outcome.version }, good: true };
    case "removed":
      return { key: "setup.outRemoved", values: {}, good: true };
    case "still_present":
      return { key: "setup.outStillPresent", values: { path: outcome.path }, good: false };
    case "failed":
      return { key: "setup.outFailed", values: { code: outcome.code === null ? "—" : String(outcome.code) }, good: false };
  }
}

interface SetupDialogProps {
  action: SetupAction;
  manager: Manager | null;
  /** The command as shown in the panel; the backend chooses what runs. */
  command: string;
  onClose: (changed: boolean) => void;
  api?: SetupApi;
  /** For tools other than RTK: the dialog title and the "checking again" line. */
  title?: string;
  checkingText?: string;
}

/**
 * Runs one official install, update or removal command in a terminal inside
 * the dialog, so the person sees every line and can answer questions. The
 * result shown is RTK's state checked again afterwards.
 */
export function SetupDialog({ action, manager, command, onClose, api, title, checkingText }: SetupDialogProps) {
  const { t } = useI18n();
  const [step, setStep] = useState<Step>({ kind: "ready" });
  const primary = useRef<HTMLButtonElement>(null);
  const box = useRef<HTMLDivElement>(null);
  const busy = step.kind === "starting" || step.kind === "running" || step.kind === "checking";
  const ran = step.kind !== "ready" && step.kind !== "starting" && !(step.kind === "error" && !step.session);
  const calls: SetupApi = api ?? {
    start: (onEvent) => rtkSetupIpc.start(action, manager, 100, 18, onEvent),
    finish: rtkSetupIpc.finish,
    stop: agentIpc.close,
  };

  useEffect(() => {
    primary.current?.focus();
  }, [step.kind]);

  const close = () => {
    if (!busy) onClose(ran);
  };

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") close();
      else if (event.key === "Tab" && box.current) trapTab(event, box.current);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  const run = () => {
    setStep({ kind: "starting" });
    openSession(null, calls.start).then(
      (session) => setStep({ kind: "running", session }),
      (error) => setStep({ kind: "error", detail: errorDetail(error) }),
    );
  };

  const session = "session" in step ? step.session : undefined;
  const finish = calls.finish;
  // A view can report the same exit twice (it replays history when it mounts again).
  const finished = useRef(false);
  const onExit = useCallback(
    (code: number | null) => {
      if (!session || finished.current) return;
      finished.current = true;
      setStep({ kind: "checking", session });
      finish(session.info.id, code).then(
        (outcome) => setStep({ kind: "done", session, outcome }),
        (error) => setStep({ kind: "error", detail: errorDetail(error), session }),
      );
    },
    [session, finish],
  );

  const result = step.kind === "done" ? outcomeMessage(step.outcome) : null;

  return (
    <div className="fixed inset-0 z-50 grid place-items-center bg-black/40 p-6" onMouseDown={(e) => e.target === e.currentTarget && close()}>
      <div
        ref={box}
        role="dialog"
        aria-modal="true"
        aria-labelledby="setup-title"
        className="flex max-h-full w-full max-w-[760px] flex-col overflow-hidden rounded-xl border border-line bg-surface shadow-2xl"
      >
        <header className="flex items-center justify-between gap-3 border-b border-line px-5 py-3.5">
          <h2 id="setup-title" className="text-[15px] font-semibold text-ink">
            {title ?? t(TITLES[action])}
          </h2>
          <button
            type="button"
            onClick={close}
            disabled={busy}
            aria-label={t("change.close")}
            className="grid size-7 place-items-center rounded-md text-ink-faint hover:bg-canvas hover:text-ink disabled:opacity-40"
          >
            <X aria-hidden className="size-4" strokeWidth={1.75} />
          </button>
        </header>

        <div className="min-h-0 flex-1 space-y-3 overflow-y-auto px-5 py-4 text-[13px]">
          <div>
            <div className="mb-1 text-[12px] font-medium text-ink-muted">{t("term.command")}</div>
            <pre className="selectable rounded-md border border-line bg-canvas p-2.5 font-mono text-[12px] whitespace-pre-wrap [overflow-wrap:anywhere] text-ink">
              {command}
            </pre>
          </div>
          {step.kind === "ready" || step.kind === "starting" ? (
            <>
              <p className="leading-relaxed text-ink-muted">{t("setup.runsHere")}</p>
              {action === "uninstall" ? <p className="leading-relaxed text-ink-muted">{t("setup.keepsData")}</p> : null}
            </>
          ) : null}
          {session ? (
            <div className="h-[300px]">
              <Suspense fallback={null}>
                <XtermView session={session} onExit={onExit} />
              </Suspense>
            </div>
          ) : null}
          {step.kind === "checking" ? (
            <p role="status" className="text-ink-muted">
              {checkingText ?? t("setup.checking")}
            </p>
          ) : null}
          {result ? (
            <p
              role="status"
              className={`rounded-md border px-3 py-2.5 ${result.good ? "border-ok/40 bg-ok/10" : "border-warn/40 bg-warn/10"} text-ink [overflow-wrap:anywhere]`}
            >
              {t(result.key, result.values)}
            </p>
          ) : null}
          {step.kind === "error" ? (
            <p role="alert" className="rounded-md border border-bad/40 bg-bad/10 px-3 py-2.5 text-ink">
              {t("change.failed", { detail: step.detail })}
            </p>
          ) : null}
        </div>

        <footer className="flex items-center justify-end gap-2 border-t border-line px-5 py-3">
          {step.kind === "ready" || step.kind === "starting" ? (
            <>
              <button
                type="button"
                onClick={close}
                disabled={busy}
                className="h-8 rounded-md border border-line px-3 text-[12px] font-medium text-ink hover:border-line-strong disabled:opacity-50"
              >
                {t("change.cancel")}
              </button>
              <button
                ref={primary}
                type="button"
                onClick={run}
                disabled={busy}
                className="h-8 rounded-md bg-accent px-3 text-[12px] font-semibold text-on-accent hover:opacity-90 disabled:opacity-60"
              >
                {t("setup.run")}
              </button>
            </>
          ) : step.kind === "running" ? (
            <button
              type="button"
              onClick={() => void calls.stop(step.session.info.id).catch(() => {})}
              className="h-8 rounded-md border border-line px-3 text-[12px] font-medium text-ink hover:border-line-strong"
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
