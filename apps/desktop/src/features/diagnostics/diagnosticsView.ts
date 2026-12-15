import type { Tone } from "../../components/StatusDot";
import type { MessageKey } from "../../i18n";
import type { DoctorCheck, UpdateView } from "../../lib/diagnosticsIpc";

/** Codex writes ok, warning and fail; anything else is shown as neutral. */
export function checkTone(status: string): Tone {
  switch (status) {
    case "ok":
      return "ok";
    case "warning":
      return "warn";
    case "fail":
      return "bad";
    default:
      return "idle";
  }
}

export function overallKey(status: string): MessageKey {
  switch (status) {
    case "ok":
      return "diag.overall.ok";
    case "warning":
      return "diag.overall.warning";
    case "fail":
      return "diag.overall.fail";
    default:
      return "diag.overall.other";
  }
}

/** Problems first (in the backend's order); passing checks folded away. */
export function splitChecks(checks: DoctorCheck[]): { problems: DoctorCheck[]; passed: DoctorCheck[] } {
  return {
    problems: checks.filter((c) => c.status !== "ok"),
    passed: checks.filter((c) => c.status === "ok"),
  };
}

/** What an update row says once it was checked. */
export function updateState(view: UpdateView): { key: MessageKey; tone: Tone } {
  if (view.no_release) return { key: "diag.noRelease", tone: "idle" };
  if (!view.installed) return { key: "diag.notInstalled", tone: "idle" };
  if (view.update_available) return { key: "diag.updateAvailable", tone: "warn" };
  return { key: "diag.upToDate", tone: "ok" };
}

/** A file name for the report: aiw-diagnostics-2026-12-14.md */
export function reportFileName(now: Date = new Date()): string {
  const pad = (n: number) => String(n).padStart(2, "0");
  return `aiw-diagnostics-${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}.md`;
}
