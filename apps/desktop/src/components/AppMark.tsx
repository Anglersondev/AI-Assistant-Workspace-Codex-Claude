/** The app's mark: a prompt in a rounded square, drawn in the accent color. */
export function AppMark({ className = "" }: { className?: string }) {
  return (
    <svg aria-hidden viewBox="0 0 32 32" className={className}>
      <rect width="32" height="32" rx="8" className="fill-surface-raised stroke-line" strokeWidth="1" />
      <path d="M9.5 11.5 14 16l-4.5 4.5" fill="none" className="stroke-accent" strokeWidth="2.25" strokeLinecap="round" strokeLinejoin="round" />
      <rect x="16" y="19.25" width="7" height="2.25" rx="1.1" className="fill-accent" />
    </svg>
  );
}
