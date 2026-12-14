import type { Tone } from "../../components/StatusDot";
import type { MessageKey } from "../../i18n";
import type { HookState, RtkStatus } from "../../lib/ipc";

export function hookTone(state: HookState): { tone: Tone; label: MessageKey } {
  switch (state) {
    case "active":
      return { tone: "ok", label: "hook.active" };
    case "partial":
      return { tone: "warn", label: "hook.partial" };
    case "inactive":
      return { tone: "idle", label: "hook.inactive" };
    case "unknown":
      return { tone: "warn", label: "hook.unknown" };
  }
}

/** The installation line of the RTK card. */
export function rtkHeadline(status: RtkStatus | null, loading: boolean): { tone: Tone; label: MessageKey } {
  if (!status) return loading ? { tone: "busy", label: "status.checking" } : { tone: "idle", label: "status.notChecked" };
  if (status.probe.state === "missing") return { tone: "idle", label: "status.missing" };
  if (status.probe.state === "unreadable") return { tone: "warn", label: "status.unreadable" };
  if (status.identity?.state === "not_rtk") return { tone: "bad", label: "rtk.notRtkShort" };
  return { tone: "ok", label: "status.found" };
}

/** Which button an agent row offers. Partial setups can be finished or removed. */
export function actionsFor(state: HookState): ("enable" | "disable")[] {
  switch (state) {
    case "active":
      return ["disable"];
    case "partial":
      return ["enable", "disable"];
    case "inactive":
      return ["enable"];
    case "unknown":
      return [];
  }
}

export function formatCount(value: number, language: string): string {
  return new Intl.NumberFormat(language, { notation: value >= 10_000 ? "compact" : "standard", maximumFractionDigits: 1 }).format(value);
}

export function formatPercent(value: number, language: string): string {
  return new Intl.NumberFormat(language, { maximumFractionDigits: 1 }).format(value);
}
