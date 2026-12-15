import { Copy, SquareArrowOutUpRight } from "lucide-react";
import { useState } from "react";
import type { PageId } from "../../app/navigation";
import { Panel } from "../../components/Panel";
import { Button, Notice } from "../../components/ui";
import { useI18n, type MessageKey } from "../../i18n";
import { ipc, type AppLink } from "../../lib/ipc";

import { AGENT_INSTALL } from "../../lib/agentInstall";

const GUIDES = [
  { name: "Codex CLI", detail: "guide.codex", link: "codex_install", page: "diagnostics", commands: [["diag.macLinux", AGENT_INSTALL.codex.unix], ["diag.windowsPowerShell", AGENT_INSTALL.codex.windows], ["diag.updateCommand", "codex update"]] },
  { name: "Claude Code", detail: "guide.claude", link: "claude_install", page: "diagnostics", commands: [["diag.macLinux", AGENT_INSTALL.claude.unix], ["diag.windowsPowerShell", AGENT_INSTALL.claude.windows], ["diag.updateCommand", "claude update"]] },
  { name: "RTK", detail: "guide.rtk", link: "rtk_install", page: "integrations", commands: [["diag.macLinux", "brew install rtk"], ["diag.windowsPowerShell", "winget install rtk-ai.rtk"], ["setup.scriptLabel", "curl -fsSL https://raw.githubusercontent.com/rtk-ai/rtk/refs/heads/master/install.sh | sh"]] },
  { name: "Microsoft TokenEconomizer", detail: "guide.te", link: "te_install", page: "integrations", commands: [["diag.macLinux", "python3 --version"], ["diag.windowsPowerShell", "py -3 --version"], ["diag.tools", "git --version"]] },
] as const satisfies readonly { name: string; detail: MessageKey; link: AppLink; page: "diagnostics" | "integrations"; commands: readonly (readonly [MessageKey, string])[] }[];

export function InstructionsPage({ onNavigate }: { onNavigate: (page: PageId) => void }) {
  const { t } = useI18n();
  return (
    <div className="mx-auto max-w-[1120px] space-y-6">
      <header>
        <h1 className="text-[22px] font-semibold tracking-tight text-ink">{t("nav.instructions")}</h1>
        <p className="mt-1 text-ink-muted">{t("guide.intro")}</p>
      </header>
      <div className="grid items-start gap-4 lg:grid-cols-2">
        {GUIDES.map((guide) => <GuideCard key={guide.name} guide={guide} onNavigate={onNavigate} />)}
      </div>
    </div>
  );
}

function GuideCard({ guide, onNavigate }: { guide: (typeof GUIDES)[number]; onNavigate: (page: PageId) => void }) {
  const { t } = useI18n();
  const [copied, setCopied] = useState<string | null>(null);
  const [error, setError] = useState<MessageKey | null>(null);

  async function copy(command: string) {
    setError(null);
    setCopied(null);
    try {
      await navigator.clipboard.writeText(command);
      setCopied(command);
    } catch {
      setError("guide.copyFailed");
    }
  }

  function openGuide() {
    setError(null);
    void ipc.openLink(guide.link).catch(() => setError("about.openFailed"));
  }

  return (
    <Panel className="space-y-4 p-5">
      <h2 className="text-[15px] font-semibold text-ink">{guide.name}</h2>
      <p className="text-[13px] leading-relaxed text-ink-muted">{t(guide.detail)}</p>
      <ul className="space-y-2">
        {guide.commands.map(([label, command]) => (
          <li key={command} className="flex items-center justify-between gap-2 rounded-md border border-line bg-canvas px-3 py-2">
            <div className="min-w-0">
              <div className="mb-1 text-[11px] text-ink-faint">{t(label)}</div>
              <code className="selectable font-mono text-[12px] [overflow-wrap:anywhere]">{command}</code>
            </div>
            <Button onClick={() => void copy(command)} aria-label={t("diag.copyCommand") + ": " + command}>
              <Copy aria-hidden className="size-3.5" />
              {t(copied === command ? "diag.copied" : "diag.copyCommand")}
            </Button>
          </li>
        ))}
      </ul>
      <span className="sr-only" role="status">{copied ? t("diag.commandCopied") : ""}</span>
      {error ? <Notice tone="bad">{t(error)}</Notice> : null}
      <div className="flex flex-wrap gap-2">
        <Button variant="primary" onClick={() => onNavigate(guide.page)}>{t(guide.page === "integrations" ? "nav.integrations" : "nav.diagnostics")}</Button>
        <Button onClick={openGuide}>{t("diag.officialGuide")}<SquareArrowOutUpRight aria-hidden className="size-3" /></Button>
      </div>
    </Panel>
  );
}
