import { AlertTriangle, CheckCircle2, Info, X, XCircle } from "lucide-react";
import { useEffect, useId, useRef, type ButtonHTMLAttributes, type ReactNode } from "react";

type Variant = "primary" | "secondary" | "ghost" | "danger";

const VARIANTS: Record<Variant, string> = {
  primary: "bg-accent font-semibold text-on-accent hover:opacity-90 disabled:opacity-60",
  secondary: "border border-line font-medium text-ink hover:border-line-strong disabled:opacity-50",
  ghost: "font-medium text-ink-muted hover:bg-canvas hover:text-ink disabled:opacity-50",
  danger: "border border-bad/40 font-medium text-bad hover:bg-bad/10 disabled:opacity-50",
};

export function Button({ variant = "secondary", className = "", ...rest }: ButtonHTMLAttributes<HTMLButtonElement> & { variant?: Variant }) {
  return (
    <button
      type="button"
      className={`inline-flex h-8 shrink-0 items-center justify-center gap-1.5 rounded-md px-3 text-[12px] transition-colors ${VARIANTS[variant]} ${className}`}
      {...rest}
    />
  );
}

/** A small square button with only an icon; `label` is read by screen readers and shown on hover. */
export function IconButton({ label, className = "", children, ...rest }: ButtonHTMLAttributes<HTMLButtonElement> & { label: string }) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      className={`inline-flex size-7 shrink-0 items-center justify-center rounded-md text-ink-faint hover:bg-canvas hover:text-ink disabled:opacity-40 ${className}`}
      {...rest}
    >
      {children}
    </button>
  );
}

export const inputClass = "h-8 w-full rounded-md border border-line bg-canvas px-2.5 text-[12px] text-ink placeholder:text-ink-faint focus:border-accent focus:outline-none";
export const textareaClass = "w-full rounded-md border border-line bg-canvas px-2.5 py-2 text-[12px] leading-relaxed text-ink placeholder:text-ink-faint focus:border-accent focus:outline-none";

export function LabeledField({ label, hint, children }: { label: string; hint?: ReactNode; children: ReactNode }) {
  return (
    <label className="block min-w-0">
      <span className="mb-1 block text-[11px] font-medium text-ink-muted">{label}</span>
      {children}
      {hint ? <span className="mt-1 block text-[11px] leading-snug text-ink-faint">{hint}</span> : null}
    </label>
  );
}

type Tone = "info" | "ok" | "warn" | "bad";
const TONES: Record<Tone, { icon: typeof Info; className: string }> = {
  info: { icon: Info, className: "border-line bg-canvas text-ink-muted" },
  ok: { icon: CheckCircle2, className: "border-ok/30 bg-ok/5 text-ink" },
  warn: { icon: AlertTriangle, className: "border-warn/30 bg-warn/5 text-ink" },
  bad: { icon: XCircle, className: "border-bad/30 bg-bad/5 text-ink" },
};
const ICON_TONE: Record<Tone, string> = { info: "text-ink-faint", ok: "text-ok", warn: "text-warn", bad: "text-bad" };

export function Notice({ tone = "info", children, action }: { tone?: Tone; children: ReactNode; action?: ReactNode }) {
  const { icon: Icon, className } = TONES[tone];
  return (
    <div role={tone === "bad" ? "alert" : "status"} className={`flex items-start gap-2.5 rounded-lg border px-3 py-2.5 text-[12px] leading-relaxed ${className}`}>
      <Icon aria-hidden className={`mt-0.5 size-3.5 shrink-0 ${ICON_TONE[tone]}`} strokeWidth={2} />
      <div className="selectable min-w-0 flex-1 break-words">{children}</div>
      {action}
    </div>
  );
}

const FOCUSABLE = 'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), summary, [tabindex]:not([tabindex="-1"])';

/** Keeps Tab and Shift+Tab inside a modal panel, as a system sheet does. */
export function trapTab(event: KeyboardEvent, panel: HTMLElement) {
  const items = [...panel.querySelectorAll<HTMLElement>(FOCUSABLE)].filter((el) => !el.closest("[inert]"));
  if (items.length === 0) {
    event.preventDefault();
    panel.focus();
    return;
  }
  const first = items[0]!;
  const last = items[items.length - 1]!;
  const active = document.activeElement;
  if (event.shiftKey && (active === first || !panel.contains(active))) {
    event.preventDefault();
    last.focus();
  } else if (!event.shiftKey && (active === last || !panel.contains(active))) {
    event.preventDefault();
    first.focus();
  }
}

/**
 * A modal panel. Escape and the close button call `onClose` unless `busy`;
 * focus moves into the panel when it opens and returns when it closes.
 */
export function Dialog({
  title,
  onClose,
  busy = false,
  width = "max-w-[640px]",
  children,
  footer,
}: {
  title: string;
  onClose: () => void;
  busy?: boolean;
  width?: string;
  children: ReactNode;
  footer?: ReactNode;
}) {
  const id = useId();
  const panel = useRef<HTMLDivElement>(null);
  const closeRef = useRef(onClose);
  closeRef.current = onClose;
  const busyRef = useRef(busy);
  busyRef.current = busy;

  useEffect(() => {
    const previous = document.activeElement as HTMLElement | null;
    const first = panel.current?.querySelector<HTMLElement>("input, select, textarea, button:not([data-close])");
    (first ?? panel.current)?.focus();
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !busyRef.current) {
        event.stopPropagation();
        closeRef.current();
      } else if (event.key === "Tab" && panel.current) {
        trapTab(event, panel.current);
      }
    };
    window.addEventListener("keydown", onKey, true);
    return () => {
      window.removeEventListener("keydown", onKey, true);
      previous?.focus?.();
    };
  }, []);

  return (
    <div className="fixed inset-0 z-50 grid place-items-center bg-black/40 p-6" onMouseDown={(e) => e.target === e.currentTarget && !busy && onClose()}>
      <div
        ref={panel}
        role="dialog"
        aria-modal="true"
        aria-labelledby={id}
        tabIndex={-1}
        className={`flex max-h-[86vh] w-full ${width} flex-col rounded-xl border border-line bg-surface shadow-2xl focus:outline-none`}
      >
        <div className="flex h-12 shrink-0 items-center justify-between border-b border-line pl-5 pr-3">
          <h2 id={id} className="truncate text-[14px] font-semibold text-ink">
            {title}
          </h2>
          <IconButton label="×" data-close onClick={onClose} disabled={busy}>
            <X aria-hidden className="size-4" />
          </IconButton>
        </div>
        <div className="min-h-0 flex-1 overflow-y-auto px-5 py-4">{children}</div>
        {footer ? <div className="flex shrink-0 items-center justify-end gap-2 border-t border-line px-5 py-3">{footer}</div> : null}
      </div>
    </div>
  );
}

/** Tabs drawn as a segmented control; one panel is shown at a time. */
export function Tabs<T extends string>({ value, options, onChange, label }: { value: T; options: [T, string][]; onChange: (v: T) => void; label: string }) {
  return (
    <div role="tablist" aria-label={label} className="inline-flex rounded-lg border border-line bg-canvas p-0.5">
      {options.map(([id, text]) => (
        <button
          key={id}
          type="button"
          role="tab"
          aria-selected={value === id}
          onClick={() => onChange(id)}
          className={`h-7 rounded-md px-3 text-[12px] font-medium transition-colors ${value === id ? "bg-surface text-ink shadow-sm" : "text-ink-muted hover:text-ink"}`}
        >
          {text}
        </button>
      ))}
    </div>
  );
}

/** Monospaced block for patches and file text, with added and removed lines coloured. */
export function CodeBlock({ text, diff = false, className = "" }: { text: string; diff?: boolean; className?: string }) {
  if (!diff) {
    return <pre className={`selectable overflow-auto rounded-lg border border-line bg-canvas p-3 font-mono text-[11.5px] leading-relaxed text-ink-muted ${className}`}>{text}</pre>;
  }
  return (
    <pre className={`selectable overflow-auto rounded-lg border border-line bg-canvas p-3 font-mono text-[11.5px] leading-relaxed ${className}`}>
      {text.split("\n").map((line, index) => {
        const tone =
          line.startsWith("+") && !line.startsWith("+++")
            ? "text-ok"
            : line.startsWith("-") && !line.startsWith("---")
              ? "text-bad"
              : line.startsWith("@@")
                ? "text-accent"
                : "text-ink-muted";
        return (
          <span key={index} className={`block ${tone}`}>
            {line || " "}
          </span>
        );
      })}
    </pre>
  );
}

export function Empty({ icon, title, body, action }: { icon?: ReactNode; title: string; body?: ReactNode; action?: ReactNode }) {
  return (
    <div className="flex flex-col items-center justify-center gap-2 px-6 py-12 text-center">
      {icon ? <div className="text-ink-faint">{icon}</div> : null}
      <div className="text-[13px] font-medium text-ink">{title}</div>
      {body ? <p className="max-w-[48ch] text-[12px] leading-relaxed text-ink-muted">{body}</p> : null}
      {action ? <div className="mt-2">{action}</div> : null}
    </div>
  );
}

export function Badge({ tone = "neutral", children }: { tone?: "neutral" | "ok" | "warn" | "bad" | "accent"; children: ReactNode }) {
  const tones = {
    neutral: "border-line text-ink-muted",
    ok: "border-ok/30 text-ok",
    warn: "border-warn/30 text-warn",
    bad: "border-bad/30 text-bad",
    accent: "border-accent/30 text-accent",
  } as const;
  return <span className={`inline-flex h-5 shrink-0 items-center rounded-full border px-2 text-[10.5px] font-medium ${tones[tone]}`}>{children}</span>;
}
