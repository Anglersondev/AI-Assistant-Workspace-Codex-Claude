import { RefreshCw, Wand2 } from "lucide-react";
import { lazy, Suspense, useCallback, useEffect, useState } from "react";
import { Panel, SectionTitle } from "../../components/Panel";
import { Badge, Button, Notice } from "../../components/ui";
import { useI18n } from "../../i18n";
import { AGENT_NAMES } from "../../lib/agents";
import { describeError } from "../../lib/errors";
import { estimateTokens, formatBytes, formatNumber } from "../../lib/format";
import { projectsIpc, type Audit, type ListedProject, type ProjectLanguage } from "../../lib/workspaceIpc";
import { findingView, sortFindings } from "./projectView";

const OrganizeDialog = lazy(() => import("./OrganizeDialog").then((m) => ({ default: m.OrganizeDialog })));

/** Codex stops reading project instructions after this many bytes (`project_doc_max_bytes`). */
const CODEX_LIMIT = 32768;

function Meter({ label, bytes, limit, language, note }: { label: string; bytes: number; limit?: number; language: string; note: string }) {
  const ratio = limit ? Math.min(1, bytes / limit) : 0;
  const tone = limit && bytes > limit ? "bg-bad" : limit && bytes > limit * 0.9 ? "bg-warn" : "bg-accent";
  return (
    <div>
      <div className="flex items-baseline justify-between gap-3">
        <span className="text-[12.5px] font-medium text-ink">{label}</span>
        <span className="font-mono text-[12px] text-ink-muted">
          {formatBytes(bytes, language)}
          {limit ? ` / ${formatBytes(limit, language)}` : ""}
        </span>
      </div>
      {limit ? (
        <div className="mt-1.5 h-1.5 overflow-hidden rounded-full bg-canvas" role="meter" aria-valuemin={0} aria-valuemax={limit} aria-valuenow={bytes} aria-label={label}>
          <div className={`h-full rounded-full ${tone}`} style={{ width: `${Math.max(ratio * 100, bytes ? 2 : 0)}%` }} />
        </div>
      ) : null}
      <p className="mt-1 text-[11.5px] text-ink-faint">{note}</p>
    </div>
  );
}

/**
 * What each agent loads from the project at the start of every session,
 * and what could be lighter or is broken. Sizes are measured; token counts
 * are estimates.
 */
export function ContextTab({ project, language, onChanged }: { project: ListedProject; language: ProjectLanguage; onChanged: () => void }) {
  const { t, language: ui } = useI18n();
  const [audit, setAudit] = useState<Audit | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [organize, setOrganize] = useState(false);

  const load = useCallback(() => {
    setError(null);
    projectsIpc.audit(project.path, language).then(setAudit, (reason) => setError(describeError(t, reason)));
  }, [project.path, language, t]);
  useEffect(load, [load]);

  if (error) return <Notice tone="bad">{error}</Notice>;
  if (!audit) return null;

  const findings = sortFindings(audit.findings.map((f) => ({ ...findingView(f, ui), raw: f })));
  const tokens = (bytes: number) => t("ctx.tokens", { tokens: formatNumber(estimateTokens(bytes), ui) });

  return (
    <div className="grid gap-5">
      <Panel className="p-5">
        <SectionTitle
          aside={
            <Button variant="ghost" onClick={load} className="h-7 px-2">
              <RefreshCw aria-hidden className="size-3.5" />
              {t("overview.refresh")}
            </Button>
          }
        >
          {t("ctx.loaded")}
        </SectionTitle>
        <div className="grid grid-cols-2 gap-6 max-[900px]:grid-cols-1">
          <Meter label={AGENT_NAMES.codex} bytes={audit.codex_bytes} limit={CODEX_LIMIT} language={ui} note={tokens(audit.codex_bytes)} />
          <Meter label={AGENT_NAMES.claude} bytes={audit.claude_bytes} language={ui} note={tokens(audit.claude_bytes)} />
        </div>
        <p className="mt-3 text-[11.5px] leading-relaxed text-ink-faint">{t("ctx.estimateNote")}</p>
      </Panel>

      <Panel className="p-5">
        <SectionTitle>{t("ctx.findings")}</SectionTitle>
        {findings.length === 0 ? (
          <Notice tone="ok">{t("ctx.allGood")}</Notice>
        ) : (
          <ul className="grid gap-2">
            {findings.map((f, index) => (
              <li key={`${f.raw.id}:${f.raw.path ?? ""}:${index}`}>
                <Notice
                  tone={f.tone}
                  action={
                    f.raw.id === "v1_structure" || f.raw.id === "no_instructions" || f.raw.id === "claude_misses_agents" ? (
                      <Button className="h-7 px-2" onClick={() => setOrganize(true)}>
                        <Wand2 aria-hidden className="size-3.5" />
                        {t("org.open")}
                      </Button>
                    ) : undefined
                  }
                >
                  {t(f.key, f.values)}
                </Notice>
              </li>
            ))}
          </ul>
        )}
      </Panel>

      <Panel className="p-5">
        <SectionTitle>{t("ctx.files")}</SectionTitle>
        {audit.files.length === 0 ? (
          <p className="text-[12px] text-ink-faint">{t("ctx.noFiles")}</p>
        ) : (
          <table className="w-full text-left text-[12px]">
            <thead className="text-[11px] text-ink-faint">
              <tr>
                <th className="pb-1.5 font-medium">{t("ctx.file")}</th>
                <th className="pb-1.5 text-right font-medium">{t("ctx.lines")}</th>
                <th className="pb-1.5 text-right font-medium">{t("ctx.size")}</th>
                <th className="pb-1.5 pl-4 font-medium">{t("ctx.loadedBy")}</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-line">
              {audit.files.map((file) => (
                <tr key={file.path}>
                  <td className="selectable max-w-[320px] truncate py-1.5 font-mono text-ink">{file.path}</td>
                  <td className="py-1.5 text-right font-mono text-ink-muted">{formatNumber(file.lines, ui)}</td>
                  <td className="py-1.5 text-right font-mono text-ink-muted">{formatBytes(file.bytes, ui)}</td>
                  <td className="py-1.5 pl-4">
                    <div className="flex gap-1">
                      {file.loaded_by.length === 0 ? <span className="text-ink-faint">{t("ctx.onDemand")}</span> : null}
                      {file.loaded_by.map((agent) => (
                        <Badge key={agent} tone="accent">
                          {agent === "codex" ? "Codex" : "Claude"}
                        </Badge>
                      ))}
                    </div>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
        <p className="mt-3 text-[11.5px] leading-relaxed text-ink-faint">
          {t("ctx.progressLine", { path: audit.progress_file, count: audit.checkpoints })} {t("ctx.skillsLine", { count: audit.skills.length })}
        </p>
      </Panel>

      <Suspense fallback={null}>
        {organize ? (
          <OrganizeDialog
            path={project.path}
            language={audit.language}
            onClose={(done) => {
              setOrganize(false);
              if (done) onChanged();
            }}
          />
        ) : null}
      </Suspense>
    </div>
  );
}
