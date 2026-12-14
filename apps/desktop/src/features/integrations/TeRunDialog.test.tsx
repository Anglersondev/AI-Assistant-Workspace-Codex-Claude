// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { I18nProvider } from "../../i18n";
import type { TeOutcome, TePlanRequest, TerminalEvent } from "../../lib/ipc";
import { TeRunDialog, teOutcomeMessage, type TeRunApi } from "./TeRunDialog";

// xterm.js needs a real canvas; exits are followed outside the view anyway.
vi.mock("../terminal/XtermView", () => ({ XtermView: () => <div data-testid="terminal" /> }));

afterEach(cleanup);

const STEPS = [
  "git clone https://github.com/microsoft/TokenEconomizer.git /data/integrations/TokenEconomizer",
  "claude plugin marketplace add /data/integrations/TokenEconomizer",
  "claude plugin install tokeneconomizer@tokeneconomizer",
];
const INSTALL: TePlanRequest = { action: "install", agent: "claude", account: "b", project: null };

/** Each step exits with the code given for it. */
function fakeApi(exits: (number | null)[], outcome: TeOutcome, plan: TeRunApi["plan"] = async () => ({ id: 4, steps: STEPS })) {
  const started: number[] = [];
  const finished: [number, { step: number; code: number | null } | null][] = [];
  const discarded: number[] = [];
  const api: TeRunApi = {
    plan,
    start: async (_id, index, onEvent: (event: TerminalEvent) => void) => {
      started.push(index);
      setTimeout(() => onEvent({ kind: "exit", code: exits[index] ?? 0 }), 0);
      return { id: 100 + index, program: "x", args: [], cwd: "/" };
    },
    finish: async (id, failed) => {
      finished.push([id, failed]);
      return outcome;
    },
    discard: async (id) => {
      discarded.push(id);
    },
    stop: async () => {},
  };
  return { api, started, finished, discarded };
}

async function open(api: TeRunApi, request: TePlanRequest = INSTALL, onClose = vi.fn()) {
  await act(async () => {
    render(
      <I18nProvider language="en">
        <TeRunDialog request={request} accountName="Empresa B" onClose={onClose} api={api} />
      </I18nProvider>,
    );
  });
  return onClose;
}

const settle = () =>
  act(async () => {
    await new Promise((r) => setTimeout(r, 20));
  });

describe("TeRunDialog", () => {
  it("shows the official steps and the account, and runs nothing before Run", async () => {
    const { api, started } = fakeApi([0, 0, 0], { kind: "removed" });
    await open(api);
    expect(screen.getByText("Install TokenEconomizer in Claude Code")).toBeTruthy();
    expect(screen.getByText(/Account: Empresa B/)).toBeTruthy();
    for (const step of STEPS) expect(screen.getByText(step)).toBeTruthy();
    expect(started).toEqual([]);
  });

  it("runs the steps in order and shows what the plugin list says afterwards", async () => {
    const { api, started, finished } = fakeApi([0, 0, 0], { kind: "installed", version: "0.1.0", enabled: true });
    const onClose = await open(api);
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Run steps" }));
    });
    await settle();
    expect(started).toEqual([0, 1, 2]);
    expect(finished).toEqual([[4, null]]);
    const status = screen.getByRole("status").textContent ?? "";
    expect(status).toContain("Installed: Claude Code lists TokenEconomizer 0.1.0, turned on.");
    expect(status).toContain("/tokeneconomizer:status");
    expect(screen.getAllByText("Done")).toHaveLength(3);
    fireEvent.click(screen.getAllByRole("button", { name: "Close" }).at(-1) as HTMLElement);
    expect(onClose).toHaveBeenCalledWith(true);
  });

  it("stops at the step that fails and never runs the rest", async () => {
    const { api, started, finished } = fakeApi([0, 1, 0], { kind: "failed", step: 1, code: 1 });
    await open(api);
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Run steps" }));
    });
    await settle();
    expect(started).toEqual([0, 1]);
    expect(finished).toEqual([[4, { step: 1, code: 1 }]]);
    expect(screen.getByText("Failed (1)")).toBeTruthy();
    expect(screen.getByText("Not run")).toBeTruthy();
    expect(screen.getByRole("status").textContent).toContain("Step 2 failed (code 1)");
  });

  it("explains a refused plan in the person's language", async () => {
    const { api } = fakeApi([], { kind: "removed" }, async () => {
      throw { code: "te.no_python", detail: "Python 3.10 or newer was not found" };
    });
    await open(api);
    expect(screen.getByRole("alert").textContent).toBe("Python 3.10 or newer was not found. The plugin needs it.");
    expect(screen.queryByRole("button", { name: "Run steps" })).toBeNull();
  });

  it("drops the plan when closed without running", async () => {
    const { api, discarded } = fakeApi([0], { kind: "removed" });
    const onClose = await open(api);
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    expect(discarded).toEqual([4]);
    expect(onClose).toHaveBeenCalledWith(false);
  });

  it("calls nothing a success unless the state read again says so", () => {
    expect(teOutcomeMessage({ kind: "not_installed_yet" }, "codex").good).toBe(false);
    expect(teOutcomeMessage({ kind: "still_installed" }, "codex").good).toBe(false);
    expect(teOutcomeMessage({ kind: "not_confirmed" }, "claude").good).toBe(false);
    expect(teOutcomeMessage({ kind: "failed", step: 0, code: null }, "claude").good).toBe(false);
    expect(teOutcomeMessage({ kind: "removed" }, "codex").good).toBe(true);
    expect(teOutcomeMessage({ kind: "updated", from: "7993da5aaaa", to: "8a01b2cbbbb" }, "codex").values).toEqual({ from: "7993da5", to: "8a01b2c" });
  });
});
