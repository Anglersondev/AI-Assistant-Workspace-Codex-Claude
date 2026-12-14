export type Tone = "ok" | "warn" | "bad" | "idle" | "busy";

const TONE_CLASS: Record<Tone, string> = {
  ok: "bg-ok",
  warn: "bg-warn",
  bad: "bg-bad",
  idle: "bg-idle",
  busy: "bg-accent animate-pulse",
};

/** A small coloured dot. Always paired with a text label for accessibility. */
export function StatusDot({ tone }: { tone: Tone }) {
  return <span aria-hidden className={`inline-block size-2 shrink-0 rounded-full ${TONE_CLASS[tone]}`} />;
}

export function StatusLabel({ tone, children }: { tone: Tone; children: React.ReactNode }) {
  return (
    <span className="inline-flex items-center gap-1.5 text-[12px] font-medium text-ink-muted">
      <StatusDot tone={tone} />
      {children}
    </span>
  );
}
