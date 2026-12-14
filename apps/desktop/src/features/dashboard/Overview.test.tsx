// @vitest-environment jsdom
import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, beforeAll, describe, expect, it } from "vitest";
import { I18nProvider, loadDictionary } from "../../i18n";
import type { AgentAuth, Probe } from "../../lib/ipc";
import { OutsideAppError } from "../../lib/ipc";
import { Overview } from "./Overview";

afterEach(cleanup);
beforeAll(async () => {
  await loadDictionary("pt-BR");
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

  it("never claims TokenEconomizer is installed here; it points to the Integrations page", async () => {
    await renderWith(async () => []);
    expect(screen.getByText(/ficam na tela Integrações/)).toBeTruthy();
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
