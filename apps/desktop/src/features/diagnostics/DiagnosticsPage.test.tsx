// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import { I18nProvider, loadDictionary } from "../../i18n";
import { diagnosticsIpc, type CodexDoctor } from "../../lib/diagnosticsIpc";
import { clearErrors, recordError } from "../../lib/errorLog";
import { accountsIpc, ipc, type Probe } from "../../lib/ipc";
import { checkTone, reportFileName, splitChecks, updateState } from "./diagnosticsView";
import { DiagnosticsPage } from "./DiagnosticsPage";

beforeAll(async () => {
  await loadDictionary("pt-BR");
});

const PROBES: Probe[] = [
  { tool: "codex", path: "/usr/local/bin/codex", state: "found", version: "codex-cli 0.177.4", checked_at: 1_797_300_000 },
  { tool: "rtk", path: null, state: "missing", checked_at: 1_797_300_000 },
];

const CODEX: CodexDoctor = {
  overall: "fail",
  version: "0.177.4",
  checks: [
    { id: "auth.credentials", category: "auth", status: "fail", summary: "no Codex credentials were found", remediation: "Run codex login", details: [{ name: "auth file", value: "~/.codex/auth.json" }] },
    { id: "updates.status", category: "updates", status: "warning", summary: "update configuration is locally consistent", remediation: null, details: [] },
    { id: "config.load", category: "config", status: "ok", summary: "config loaded", remediation: null, details: [] },
    { id: "system.disk", category: "disk", status: "ok", summary: "sufficient free disk space", remediation: null, details: [] },
  ],
};

beforeEach(() => {
  vi.spyOn(ipc, "probeTools").mockResolvedValue(PROBES);
  vi.spyOn(diagnosticsIpc, "system").mockResolvedValue({ os: "macos", arch: "aarch64", os_version: "macOS 27.0 (27A100)", data_dir: "/Users/ana/Library/Application Support/AI Assistant Workspace" });
  vi.spyOn(accountsIpc, "view").mockResolvedValue({ accounts: [], colors: [], default_claude: null, default_codex: null, overriding_env: [] });
});

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  clearErrors();
});

const show = async () => {
  await act(async () => {
    render(
      <I18nProvider language="pt-BR">
        <DiagnosticsPage version="1.0.0" />
      </I18nProvider>,
    );
  });
};

describe("diagnostics view helpers", () => {
  it("maps statuses, splits checks and names the report file", () => {
    expect(checkTone("fail")).toBe("bad");
    expect(checkTone("skipped")).toBe("idle");
    const { problems, passed } = splitChecks(CODEX.checks);
    expect(problems.map((c) => c.id)).toEqual(["auth.credentials", "updates.status"]);
    expect(passed).toHaveLength(2);
    expect(updateState({ installed: null, latest: null, update_available: false, no_release: true }).key).toBe("diag.noRelease");
    expect(updateState({ installed: { major: 1, minor: 0, patch: 0 }, latest: { major: 1, minor: 1, patch: 0 }, update_available: true, no_release: false }).key).toBe("diag.updateAvailable");
    expect(reportFileName(new Date(2026, 11, 4))).toBe("aiw-diagnostics-2026-12-04.md");
  });
});

describe("DiagnosticsPage", () => {
  it("shows the system and the tools as the backend read them", async () => {
    await show();
    expect(screen.getByText("macOS 27.0 (27A100)")).toBeTruthy();
    expect(screen.getByText("codex-cli 0.177.4")).toBeTruthy();
    expect(screen.getByText("/usr/local/bin/codex")).toBeTruthy();
    expect(screen.getByText("Não encontrado")).toBeTruthy();
  });

  it("lists Codex problems first with how to fix them and folds the passing checks", async () => {
    const run = vi.spyOn(diagnosticsIpc, "codexDoctor").mockResolvedValue(CODEX);
    await show();
    await act(async () => {
      fireEvent.click(screen.getAllByRole("button", { name: "Executar" })[0]!);
    });
    expect(run).toHaveBeenCalledWith(null);
    expect(screen.getByText("Algumas verificações falharam")).toBeTruthy();
    expect(screen.getByText("no Codex credentials were found")).toBeTruthy();
    expect(screen.getByText("Run codex login")).toBeTruthy();
    expect(screen.getByText("2 verificações passaram")).toBeTruthy();
  });

  it("checks the three projects for updates and offers the agent's own update command", async () => {
    vi.spyOn(diagnosticsIpc, "checkUpdate").mockImplementation(async (target) =>
      target === "codex"
        ? { installed: { major: 0, minor: 176, patch: 0 }, latest: { major: 0, minor: 177, patch: 4 }, update_available: true, no_release: false }
        : target === "claude"
          ? { installed: { major: 2, minor: 1, patch: 347 }, latest: { major: 2, minor: 1, patch: 347 }, update_available: false, no_release: false }
          : { installed: { major: 1, minor: 0, patch: 0 }, latest: null, update_available: false, no_release: true },
    );
    await show();
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Procurar atualizações" }));
    });
    expect(screen.getByText("Atualização disponível")).toBeTruthy();
    expect(screen.getByText("Em dia")).toBeTruthy();
    expect(screen.getByText("Nenhuma versão publicada ainda")).toBeTruthy();
    expect(screen.getByText("Instalada: 0.176.0 · Mais recente: 0.177.4")).toBeTruthy();
    // Codex and Claude Code can be updated; the app itself only links to its releases.
    const updates = screen.getAllByRole("button", { name: "Atualizar" });
    expect(updates).toHaveLength(2);
    await act(async () => {
      fireEvent.click(updates[0]!);
    });
    expect(screen.getByRole("dialog", { name: "Atualizar o Codex CLI" })).toBeTruthy();
    expect(screen.getByText("codex update")).toBeTruthy();
  });

  it("shows the errors of this session and builds the report with them", async () => {
    recordError("project_open", { code: "project.missing", detail: "/x" });
    const report = vi.spyOn(diagnosticsIpc, "report").mockResolvedValue("# AI Assistant Workspace diagnostics\n");
    await show();
    expect(screen.getByText("project.missing")).toBeTruthy();
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Gerar relatório…" }));
    });
    await waitFor(() => expect(screen.getByText(/# AI Assistant Workspace diagnostics/)).toBeTruthy());
    const [input, generatedAt] = report.mock.calls[0]!;
    expect(input.app_version).toBe("1.0.0");
    expect(input.language).toBe("pt-BR");
    expect(input.codex).toBeNull();
    expect(input.errors.map((e) => e.code)).toEqual(["project.missing"]);
    expect(generatedAt).toMatch(/^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d[+-]\d\d:\d\d$/);

    const writeText = vi.fn(async () => {});
    Object.defineProperty(navigator, "clipboard", { value: { writeText }, configurable: true });
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Copiar" }));
    });
    expect(writeText).toHaveBeenCalledWith("# AI Assistant Workspace diagnostics\n");
    expect(screen.getByText("Copiado.")).toBeTruthy();
  });
});
