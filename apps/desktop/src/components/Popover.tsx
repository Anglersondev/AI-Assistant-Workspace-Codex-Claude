import { useEffect, useRef, useState, type ReactNode } from "react";

/**
 * A button that opens a small panel below it. Escape or a click outside
 * closes it. `align` keeps the panel inside the window at either edge.
 */
export function Popover({
  label,
  icon,
  children,
  align = "right",
  width = 300,
}: {
  label: string;
  icon: ReactNode;
  children: ReactNode;
  align?: "left" | "right";
  width?: number;
}) {
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) return;
    const onKey = (event: KeyboardEvent) => event.key === "Escape" && setOpen(false);
    const onDown = (event: MouseEvent) => {
      if (box.current && !box.current.contains(event.target as Node)) setOpen(false);
    };
    window.addEventListener("keydown", onKey);
    window.addEventListener("mousedown", onDown);
    return () => {
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("mousedown", onDown);
    };
  }, [open]);

  return (
    <div ref={box} className="relative">
      <button
        type="button"
        aria-label={label}
        title={label}
        aria-expanded={open}
        onClick={() => setOpen(!open)}
        className={`grid size-7 place-items-center rounded-md ${open ? "bg-surface-raised text-ink shadow-[0_0_0_1px_var(--line)]" : "text-ink-muted hover:text-ink"}`}
      >
        {icon}
      </button>
      {open ? (
        <div
          role="dialog"
          aria-label={label}
          style={{ width }}
          className={`absolute ${align === "right" ? "right-0" : "left-0"} z-40 mt-1.5 max-h-[80vh] space-y-3.5 overflow-y-auto rounded-xl border border-line bg-surface p-4 shadow-xl`}
        >
          {children}
        </div>
      ) : null}
    </div>
  );
}

/** A labelled group inside a popover or form. */
export function Row({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="space-y-1.5">
      <div className="text-[12px] font-medium text-ink-muted">{label}</div>
      {children}
    </div>
  );
}

/** One choice out of a few, as a segmented control. */
export function Choice<T extends string>({ value, options, onChange, label }: { value: T; options: [T, string][]; onChange: (v: T) => void; label: string }) {
  return (
    <div role="radiogroup" aria-label={label} className="flex gap-1 rounded-md border border-line bg-canvas p-0.5">
      {options.map(([option, text]) => (
        <button
          key={option}
          type="button"
          role="radio"
          aria-checked={value === option}
          onClick={() => onChange(option)}
          className={`flex-1 whitespace-nowrap rounded px-2 py-1 text-[12px] ${value === option ? "bg-surface-raised text-ink shadow-[0_0_0_1px_var(--line)]" : "text-ink-muted hover:text-ink"}`}
        >
          {text}
        </button>
      ))}
    </div>
  );
}

/** A switch with its label, for on/off preferences. */
export function Toggle({ checked, onChange, label, hint }: { checked: boolean; onChange: (value: boolean) => void; label: string; hint?: string }) {
  return (
    <label className="flex items-center justify-between gap-3 text-[12px] text-ink">
      <span>
        {label}
        {hint ? <span className="ml-1.5 font-mono text-[10px] text-ink-faint">{hint}</span> : null}
      </span>
      <button
        type="button"
        role="switch"
        aria-checked={checked}
        aria-label={label}
        onClick={() => onChange(!checked)}
        className={`relative h-[18px] w-[30px] shrink-0 rounded-full transition-colors ${checked ? "bg-accent" : "bg-line-strong"}`}
      >
        <span className={`absolute top-[2px] size-[14px] rounded-full bg-white shadow transition-[left] ${checked ? "left-[14px]" : "left-[2px]"}`} />
      </button>
    </label>
  );
}
