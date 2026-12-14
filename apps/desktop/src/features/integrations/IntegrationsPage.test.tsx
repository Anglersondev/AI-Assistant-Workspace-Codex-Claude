// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { I18nProvider } from "../../i18n";
import type { RtkStatus, SetupView, UpdateCheck } from "../../lib/ipc";
import { IntegrationsPage } from "./IntegrationsPage";
import type { TeApi } from "./TokenEconomizerPanel";

/** TokenEconomizer's panel has its own tests; here it never answers. */
const QUIET_TE: TeApi = {
  view: () => new Promise(() => {}),
  project: () => new Promise(() => {}),
  setConfig: () => new Promise(() => {}),
  checkUpdate: () => new Promise(() => {}),
  pickFolder: async () => null,
};

afterEach(cleanup);

const installed: RtkStatus = {
  probe: { tool: "rtk", path: "/opt/homebrew/bin/rtk", state: "found", version: "rtk 1.3.0", checked_at: 1 },
  identity: { state: "confirmed" },
  savings: {
    summary: { total_commands: 2, total_input: 64, total_output: 11, total_saved: 53, avg_savings_pct: 82.8125, total_time_ms: 6 },
    daily: [],
  },
  hooks: [
    { agent: "claude", state: "active", lines: [{ level: "ok", text: "Hook: rtk hook claude (native binary command)" }], error: null },
    { agent: "codex", state: "inactive", lines: [{ level: "missing", text: "Global hook: not found" }], error: null },
  ],
};

function setupOf(status: RtkStatus, extra: Partial<SetupView> = {}): SetupView {
  return {
    status,
    installed: null,
    install: [],
    update: null,
    uninstall: null,
    script_command: "curl -fsSL https://raw.githubusercontent.com/rtk-ai/rtk/refs/heads/master/install.sh | sh",
    releases_url: "https://github.com/rtk-ai/rtk/releases",
    ...extra,
  };
}

const brewInstalled = (status: RtkStatus) =>
  setupOf(status, {
    installed: { path: "/opt/homebrew/bin/rtk", method: { kind: "homebrew", formula: "rtk" } },
    update: "brew upgrade rtk",
    uninstall: "brew uninstall rtk",
  });

async function show(status: RtkStatus | SetupView, checkUpdate?: () => Promise<UpdateCheck>) {
  const view = "status" in status ? status : setupOf(status);
  await act(async () => {
    render(
      <I18nProvider language="en">
        <IntegrationsPage load={async () => view} checkUpdate={checkUpdate} teApi={QUIET_TE} />
      </I18nProvider>,
    );
  });
}

describe("IntegrationsPage", () => {
  it("shows each agent's hook as RTK's own check reported it, with the matching action", async () => {
    await show(installed);
    expect(screen.getByText("rtk 1.3.0")).toBeTruthy();
    expect(screen.getByText("Active")).toBeTruthy();
    expect(screen.getByText("Off")).toBeTruthy();
    expect(screen.getByText("Disable")).toBeTruthy();
    expect(screen.getByText("Enable")).toBeTruthy();
    expect(screen.getByText("53")).toBeTruthy();
    expect(screen.getByText("82.8%")).toBeTruthy();
  });

  it("offers nothing to run when the program called rtk is not RTK", async () => {
    await show({ ...installed, identity: { state: "not_rtk", detail: "error: unrecognized subcommand 'gain'" }, hooks: [], savings: null });
    expect(screen.getByRole("alert").textContent).toContain("not RTK (Token Killer)");
    expect(screen.queryByText("Enable")).toBeNull();
    expect(screen.queryByText("Disable")).toBeNull();
  });

  it("offers the package managers found, and the install script only to copy", async () => {
    const missing: RtkStatus = { probe: { tool: "rtk", path: null, state: "missing", checked_at: 1 }, identity: null, savings: null, hooks: [] };
    await show(
      setupOf(missing, {
        install: [
          { manager: "homebrew", command: "brew install rtk" },
          { manager: "cargo", command: "cargo install --git https://github.com/rtk-ai/rtk --branch master rtk" },
        ],
      }),
    );
    expect(screen.getByText("brew install rtk")).toBeTruthy();
    expect(screen.getByText("cargo install --git https://github.com/rtk-ai/rtk --branch master rtk")).toBeTruthy();
    expect(screen.queryByText("winget install rtk-ai.rtk")).toBeNull();
    expect(screen.getAllByRole("button", { name: "Install" })).toHaveLength(2);
    expect(screen.getByText(/install\.sh \| sh/)).toBeTruthy();
  });

  it("shows how RTK was installed and keeps Remove off while a hook is on", async () => {
    await show(brewInstalled(installed));
    expect(screen.getByText("Homebrew (rtk)")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Update" })).toBeTruthy();
    expect((screen.getByRole("button", { name: "Remove RTK" }) as HTMLButtonElement).disabled).toBe(true);
    expect(screen.getByText(/Turn RTK off for Claude Code and Codex/)).toBeTruthy();
  });

  it("allows removal once every hook is off", async () => {
    const off = { ...installed, hooks: installed.hooks.map((h) => ({ ...h, state: "inactive" as const })) };
    await show(brewInstalled(off));
    expect((screen.getByRole("button", { name: "Remove RTK" }) as HTMLButtonElement).disabled).toBe(false);
  });

  it("checks for updates only when asked and shows both versions", async () => {
    let asked = 0;
    const check = async (): Promise<UpdateCheck> => {
      asked += 1;
      return { installed: { major: 1, minor: 2, patch: 1 }, latest: { major: 1, minor: 3, patch: 0 }, update_available: true };
    };
    await show(brewInstalled(installed), check);
    expect(asked).toBe(0);
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Check for updates" }));
    });
    expect(asked).toBe(1);
    expect(screen.getByText("Update available: 1.2.1 → 1.3.0")).toBeTruthy();
  });

  it("explains manual updates for the install script", async () => {
    await show(setupOf(installed, { installed: { path: "/Users/ana/.local/bin/rtk", method: { kind: "script" } } }));
    expect(screen.getByText("Install script")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Update" })).toBeNull();
    expect(screen.getByText("To remove it, delete /Users/ana/.local/bin/rtk.")).toBeTruthy();
  });

  it("shows and changes RTK's hooks per account", async () => {
    const asked: string[] = [];
    const ofAccount: RtkStatus = {
      ...installed,
      hooks: [
        { agent: "claude", state: "inactive", lines: [], error: null },
        { agent: "codex", state: "inactive", lines: [], error: null },
      ],
    };
    await act(async () => {
      render(
        <I18nProvider language="en">
          <IntegrationsPage
            load={async () => setupOf(installed)}
            teApi={QUIET_TE}
            loadAccounts={async () => ({
              accounts: [{ id: "a1", name: "Empresa B", color: "purple", claude_dir: "/Users/ana/.claude-b", codex_dir: "/Users/ana/.codex-b" }],
              colors: ["purple"],
              default_claude: "/Users/ana/.claude",
              default_codex: "/Users/ana/.codex",
              overriding_env: [],
            })}
            accountStatus={async (id) => {
              asked.push(id);
              return ofAccount;
            }}
          />
        </I18nProvider>,
      );
    });
    // The default folders first: Claude's hook is on there.
    expect(screen.getByText("Active")).toBeTruthy();
    await act(async () => {
      fireEvent.change(screen.getByLabelText("Account"), { target: { value: "a1" } });
    });
    expect(asked).toEqual(["a1"]);
    expect(screen.queryByText("Active")).toBeNull();
    expect(screen.getAllByText("Enable")).toHaveLength(2);
  });
});
