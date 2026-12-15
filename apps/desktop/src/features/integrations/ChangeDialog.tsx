import { FileText, ShieldCheck, Undo2, X } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { StatusLabel } from "../../components/StatusDot";
import { trapTab } from "../../components/ui";
import { useI18n } from "../../i18n";
import {
  backupIpc,
  errorDetail,
  rtkIpc,
  type Agent,
  type ApplyReport,
  type HookAction,
  type PlanView,
  type RestoreReport,
} from "../../lib/ipc";
import { hookTone } from "./rtkView";

const AGENT_NAMES: Record<Agent, string> = { codex: "Codex CLI", claude: "Claude Code" };

type Step =
  | { kind: "planning" }
  | { kind: "ready"; plan: PlanView }
  | { kind: "applying"; plan: PlanView }
  | { kind: "done"; plan: PlanView; report: ApplyReport }
  | { kind: "undoing"; plan: PlanView; report: ApplyReport }
  | { kind: "undone"; plan: PlanView; report: ApplyReport; restore: RestoreReport }
  | { kind: "error"; detail: string; plan?: PlanView; report?: ApplyReport };

export interface ChangeApi {
  plan: (agent: Agent, action: HookAction, account?: string | null) => Promise<PlanView>;
  apply: (id: number) => Promise<ApplyReport>;
  cancel: (id: number) => Promise<void>;
  restore: (backupId: string) => Promise<RestoreReport>;
}

const DEFAULT_API: ChangeApi = { plan: rtkIpc.plan, apply: rtkIpc.apply, cancel: rtkIpc.cancel, restore: backupIpc.restore };

interface ChangeDialogProps {
  agent: Agent;
  action: HookAction;
  /** Saved account whose folders RTK changes; null for the default folders. */
  account?: string | null;
  /** `changed` is true when anything was written, so the caller checks again. */
  onClose: (changed: boolean) => void;
  api?: ChangeApi;
}

/**
 * Preview → authorize → apply → verify, for one RTK change. Nothing is
 * written until the person presses the authorize button on the exact plan
 * shown, and the result comes from RTK's own check, not from the exit code.
 */
export function ChangeDialog({ agent, action, account = null, onClose, api = DEFAULT_API }: ChangeDialogProps) {
  const { t } = useI18n();
  const dialogBox = useRef<HTMLDivElement>(null);
  const [step, setStep] = useState<Step>({ kind: "planning" });
  const primary = useRef<HTMLButtonElement>(null);
  const changed = step.kind === "done" || step.kind === "undoing" || step.kind === "undone" || (step.kind === "error" && !!step.report);
  const busy = step.kind === "planning" || step.kind === "applying" || step.kind === "undoing";

  useEffect(() => {
    let live = true;
    api.plan(agent, action, account).then(
      (plan) => live && setStep({ kind: "ready", plan }),
      (error) => live && setStep({ kind: "error", detail: errorDetail(error) }),
    );
    return () => {
      live = false;
    };
  }, [agent, action, account, api]);

  useEffect(() => {
    primary.current?.focus();
  }, [step.kind]);

  const close = () => {
    if (busy) return;
    if (step.kind === "ready") void api.cancel(step.plan.id).catch(() => {});
    onClose(changed);
  };

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") close();
      else if (event.key === "Tab" && dialogBox.current) trapTab(event, dialogBox.current);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  const apply = (plan: PlanView) => {
    setStep({ kind: "applying", plan });
    api.apply(plan.id).then(
      (report) => setStep({ kind: "done", plan, report }),
      (error) => setStep({ kind: "error", detail: errorDetail(error), plan }),
    );
  };

  const undo = (plan: PlanView, report: ApplyReport) => {
    setStep({ kind: "undoing", plan, report });
    api.restore(report.backup_id).then(
      (restore) => setStep({ kind: "undone", plan, report, restore }),
      (error) => setStep({ kind: "error", detail: errorDetail(error), plan, report }),
    );
  };

  const title = t(action === "enable" ? "change.enableTitle" : "change.disableTitle", { agent: AGENT_NAMES[agent] });
  const plan = "plan" in step ? step.plan : undefined;
  const report = "report" in step ? step.report : undefined;

  return (
    <div className="fixed inset-0 z-50 grid place-items-center bg-black/40 p-6" onMouseDown={(e) => e.target === e.currentTarget && close()}>
      <div ref={dialogBox}
        role="dialog"
        aria-modal="true"
        aria-labelledby="change-title"
        className="flex max-h-full w-full max-w-[680px] flex-col overflow-hidden rounded-xl border border-line bg-surface shadow-2xl"
      >
        <header className="flex items-center justify-between gap-3 border-b border-line px-5 py-3.5">
          <h2 id="change-title" className="text-[15px] font-semibold text-ink">
            {title}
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

        <div className="min-h-0 flex-1 space-y-4 overflow-y-auto px-5 py-4 text-[13px]">
          {step.kind === "planning" ? <p className="text-ink-muted">{t("change.loading")}</p> : null}

          {plan && !report ? (
            <>
              <section>
                <h3 className="mb-1.5 text-[12px] font-medium text-ink-muted">{t("term.command")}</h3>
                <pre className="selectable rounded-md border border-line bg-canvas p-2.5 font-mono text-[12px] whitespace-pre-wrap [overflow-wrap:anywhere] text-ink">
                  {plan.command.join(" ")}
                </pre>
              </section>
              <section>
                <h3 className="mb-1.5 text-[12px] font-medium text-ink-muted">{t("change.preview")}</h3>
                <pre className="selectable max-h-48 overflow-auto rounded-md border border-line bg-canvas p-2.5 font-mono text-[12px] whitespace-pre-wrap [overflow-wrap:anywhere] text-ink-muted">
                  {plan.preview.trim()}
                </pre>
              </section>
              <section>
                <h3 className="mb-1.5 text-[12px] font-medium text-ink-muted">{t("change.files")}</h3>
                <ul className="divide-y divide-line rounded-md border border-line">
                  {plan.files.map((file) => (
                    <li key={file.path} className="flex items-center justify-between gap-3 px-2.5 py-1.5">
                      <span className="selectable flex min-w-0 items-center gap-2 font-mono text-[12px] text-ink">
                        <FileText aria-hidden className="size-3.5 shrink-0 text-ink-faint" strokeWidth={1.75} />
                        <span className="truncate" title={file.path}>
                          {file.path}
                        </span>
                      </span>
                      <span className="shrink-0 text-[11px] text-ink-faint">
                        {file.existed ? t("change.bytes", { size: file.size }) : t("change.newFile")}
                      </span>
                    </li>
                  ))}
                </ul>
              </section>
              {agent === "codex" && action === "enable" ? <p className="leading-relaxed text-ink-muted">{t("rtk.codexTrust")}</p> : null}
            </>
          ) : null}

          {report ? (
            <>
              {step.kind === "undone" ? null : (
                <div
                  role="status"
                  className={`flex items-start gap-2 rounded-md border px-3 py-2.5 ${
                    report.confirmed ? "border-ok/40 bg-ok/10" : "border-warn/40 bg-warn/10"
                  }`}
                >
                  <ShieldCheck aria-hidden className="mt-0.5 size-4 shrink-0 text-ink-muted" strokeWidth={1.75} />
                  <div className="space-y-1">
                    <p className="text-ink">{t(report.confirmed ? "change.confirmed" : "change.notConfirmed")}</p>
                    <StatusLabel tone={hookTone(report.after.state).tone}>
                      {AGENT_NAMES[agent]}: {t(hookTone(report.after.state).label)}
                    </StatusLabel>
                  </div>
                </div>
              )}
              {report.confirmed && step.kind !== "undone" ? (
                <p className="text-ink-muted">{t("change.restartAgent", { agent: AGENT_NAMES[agent] })}</p>
              ) : null}
              {agent === "codex" && action === "enable" && report.confirmed && step.kind !== "undone" ? (
                <p className="leading-relaxed text-ink-muted">{t("rtk.codexTrust")}</p>
              ) : null}
              <details>
                <summary className="cursor-default text-[12px] font-medium text-ink-muted">{t("change.output")}</summary>
                <pre className="selectable mt-1.5 max-h-48 overflow-auto rounded-md border border-line bg-canvas p-2.5 font-mono text-[12px] whitespace-pre-wrap [overflow-wrap:anywhere] text-ink-muted">
                  {report.output.trim() || "—"}
                </pre>
              </details>
              <p className="selectable font-mono text-[11px] text-ink-faint">{t("change.backupId", { id: report.backup_id })}</p>
              {step.kind === "undone" ? (
                <p role="status" className="text-ink">
                  {t("change.undone", { count: step.restore.restored.length, removed: step.restore.removed.length })}
                </p>
              ) : null}
            </>
          ) : null}

          {step.kind === "error" ? (
            <p role="alert" className="rounded-md border border-bad/40 bg-bad/10 px-3 py-2.5 text-ink">
              {t("change.failed", { detail: step.detail })}
            </p>
          ) : null}
        </div>

        <footer className="flex items-center justify-end gap-2 border-t border-line px-5 py-3">
          {step.kind === "ready" || step.kind === "applying" ? (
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
                onClick={() => step.kind === "ready" && apply(step.plan)}
                disabled={busy}
                className="h-8 rounded-md bg-accent px-3 text-[12px] font-semibold text-on-accent hover:opacity-90 disabled:opacity-60"
              >
                {step.kind === "applying" ? t("change.applying") : t("change.authorize")}
              </button>
            </>
          ) : (
            <>
              {(step.kind === "done" || step.kind === "undoing") && plan && report ? (
                <button
                  type="button"
                  onClick={() => step.kind === "done" && undo(plan, report)}
                  disabled={busy}
                  className="inline-flex h-8 items-center gap-1.5 rounded-md border border-line px-3 text-[12px] font-medium text-ink hover:border-line-strong disabled:opacity-50"
                >
                  <Undo2 aria-hidden className="size-3.5" strokeWidth={1.75} />
                  {step.kind === "undoing" ? t("change.undoing") : t("change.undo")}
                </button>
              ) : null}
              <button
                ref={primary}
                type="button"
                onClick={close}
                disabled={busy}
                className="h-8 rounded-md border border-line px-3 text-[12px] font-medium text-ink hover:border-line-strong disabled:opacity-50"
              >
                {t("change.close")}
              </button>
            </>
          )}
        </footer>
      </div>
    </div>
  );
}
