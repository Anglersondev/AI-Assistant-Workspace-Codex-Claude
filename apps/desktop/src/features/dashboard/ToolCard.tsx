import type { ReactNode } from "react";
import { Field, Panel } from "../../components/Panel";
import { StatusLabel, type Tone } from "../../components/StatusDot";
import { useI18n, type MessageKey } from "../../i18n";
import type { Probe } from "../../lib/ipc";

interface ToolCardProps {
  name: string;
  probe: Probe | undefined;
  loading: boolean;
  /** Rows from other checks, such as sign-in. */
  rows?: { label: MessageKey; value: ReactNode }[];
  /** Checks that later phases add (hooks, plugin). Shown as pending. */
  pending?: MessageKey[];
  note?: ReactNode;
}

export function probeTone(probe: Probe | undefined, loading: boolean): { tone: Tone; label: MessageKey } {
  if (loading && !probe) return { tone: "busy", label: "status.checking" };
  if (!probe) return { tone: "idle", label: "status.notChecked" };
  switch (probe.state) {
    case "found":
      return { tone: "ok", label: "status.found" };
    case "missing":
      return { tone: "idle", label: "status.missing" };
    case "unreadable":
      return { tone: "warn", label: "status.unreadable" };
  }
}

export function ToolCard({ name, probe, loading, rows = [], pending = [], note }: ToolCardProps) {
  const { t } = useI18n();
  const { tone, label } = probeTone(probe, loading);
  return (
    <Panel className="flex flex-col p-4">
      <div className="mb-3 flex items-center justify-between gap-2">
        <h3 className="text-[14px] font-semibold text-ink">{name}</h3>
        <StatusLabel tone={tone}>{t(label)}</StatusLabel>
      </div>
      <dl className="text-[12px]">
        <Field label={t("card.version")}>
          {probe?.state === "found" ? probe.version : probe?.state === "unreadable" ? probe.detail : "—"}
        </Field>
        <Field label={t("card.path")}>{probe?.path ?? "—"}</Field>
        {rows.map(({ label, value }) => (
          <Field key={label} label={t(label)}>
            {value}
          </Field>
        ))}
        {pending.map((key) => (
          <Field key={key} label={t(key)}>
            <span className="font-sans text-ink-faint">{t("card.pending")}</span>
          </Field>
        ))}
      </dl>
      {note ? <p className="mt-3 border-t border-line pt-3 text-[12px] leading-relaxed text-ink-faint">{note}</p> : null}
    </Panel>
  );
}
