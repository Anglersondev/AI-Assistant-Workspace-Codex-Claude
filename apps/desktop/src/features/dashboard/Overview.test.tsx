// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import { I18nProvider, loadDictionary } from "../../i18n";
import type { AgentAuth, Probe, TeView } from "../../lib/ipc";
import { OutsideAppError, teIpc } from "../../lib/ipc";
import { Overview } from "./Overview";

afterEach(() => { cleanup(); vi.restoreAllMocks(); });
beforeAll(async () => {
  await loadDictionary("pt-BR");
});

const TE: TeView = {
  python: { path: "/usr/bin/python3", version: "3.9.6", ok: false },
  git: true,
  clone_dir: "/app/TokenEconomizer",
  clone: { state: "missing" },
  agents: [
    { agent: "claude", version: "2.1.347", plugin: { state: "installed", enabled: true, version: "0.1.0", from_app_clone: false, source: "/external/TokenEconomizer/plugin" }, tested: null, within_tested: null },
    { agent: "codex", version: "0.177.4", plugin: { state: "unknown", detail: "The plugin list timed out" }, tested: null, within_tested: null },
  ],
  doctor: null,
  profiles: [],
  values: [],
};

beforeEach(() => {
  vi.spyOn(teIpc, "view").mockResolvedValue({ ...TE, agents: [] });
});

const renderWith = async (check: () => Promise<Probe[]>, checkAuth: () => Promise<AgentAuth[]> = async () => []) => {
  await act(async () => {
    render(
      <I18nProvider language="pt-BR">
        <Overview check={check} checkAuth={checkAuth} />
      </I18nProvider>,
    );
  });
};

describe("Overview", () => {
  it("shows the versions the backend reported, and nothing else", async () => {
    await renderWith(async () => [
      { tool: "codex", path: "/usr/local/bin/codex", state: "found", version: "codex-cli 0.177.4", checked_at: 1 },
      { tool: "claude", path: null, state: "missing", checked_at: 1 },
      { tool: "rtk", path: "/opt/rtk", state: "unreadable", detail: "rtk: broken", checked_at: 1 },
    ]);
    expect(screen.getByText("codex-cli 0.177.4")).toBeTruthy();
    expect(screen.getByText("rtk: broken")).toBeTruthy();
    expect(screen.getAllByText("Não encontrado").length).toBeGreaterThan(0);
    expect(screen.getAllByText("Não respondeu").length).toBeGreaterThan(0);
  });

  it("outside the desktop app it says so and shows no values", async () => {
    await renderWith(async () => {
      throw new OutsideAppError();
    });
    expect(screen.getByRole("alert").textContent).toContain("Abra o app desktop");
    expect(screen.queryByText(/codex-cli/)).toBeNull();
    expect(screen.getAllByText("Não verificado").length).toBeGreaterThanOrEqual(4);
  });

  it("offers the Integrations page for managing the reported installation", async () => {
    await renderWith(async () => []);
    expect(screen.getByText(/ficam na tela Integrações/)).toBeTruthy();
  });

  it("detects a manual installation even when the app-managed clone is absent and reports Python separately", async () => {
    vi.mocked(teIpc.view).mockResolvedValue(TE);
    await renderWith(async () => []);
    const card = within(screen.getByRole("heading", { name: "TokenEconomizer" }).closest("section")!);
    expect(teIpc.view).toHaveBeenCalledWith(null);
    expect(card.getByText("0.1.0")).toBeTruthy();
    expect(card.getByText("/external/TokenEconomizer/plugin")).toBeTruthy();
    expect(card.getByText(/3.10/)).toBeTruthy();
    expect(card.getAllByText(/lista de plugins/i).length).toBeGreaterThan(0);
    expect(card.queryByText("Não instalado")).toBeNull();
  });

  it("refreshes the plugin state with the other tool checks", async () => {
    vi.mocked(teIpc.view).mockResolvedValueOnce(TE).mockResolvedValue({ ...TE, python: { path: "/python", version: "3.14.0", ok: true }, agents: TE.agents.map((agent) => ({ ...agent, plugin: { state: "not_installed" } })) });
    await renderWith(async () => []);
    expect(screen.getByText("0.1.0")).toBeTruthy();
    await act(async () => { fireEvent.click(screen.getByRole("button", { name: "Verificar de novo" })); });
    expect(teIpc.view).toHaveBeenCalledTimes(2);
    expect(screen.queryByText("0.1.0")).toBeNull();
    expect(screen.getByText("3.14.0")).toBeTruthy();
  });

  it("reports a backend failure with its detail", async () => {
    await renderWith(async () => {
      throw { code: "io", detail: "permission denied" };
    });
    expect(screen.getByRole("alert").textContent).toContain("permission denied");
  });

  it("shows the sign-in state each CLI reported, with the method it named", async () => {
    await renderWith(
      async () => [
        { tool: "codex", path: "/bin/codex", state: "found", version: "codex-cli 0.177.4", checked_at: 1 },
        { tool: "claude", path: "/bin/claude", state: "found", version: "2.1.346 (Claude Code)", checked_at: 1 },
      ],
      async () => [
        { agent: "codex", auth: { state: "signed_out", method: null, detail: "Not logged in" } },
        { agent: "claude", auth: { state: "signed_in", method: "claude.ai", detail: "" } },
      ],
    );
    expect(screen.getByText("Desconectado")).toBeTruthy();
    expect(screen.getByText("Conectado (claude.ai)")).toBeTruthy();
  });

  it("does not guess a sign-in state when the check fails", async () => {
    await renderWith(
      async () => [],
      async () => {
        throw { code: "io", detail: "boom" };
      },
    );
    expect(screen.queryByText(/Conectado/)).toBeNull();
    expect(screen.queryByText("Desconectado")).toBeNull();
  });
});
