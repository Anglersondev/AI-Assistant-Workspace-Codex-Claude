// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { I18nProvider, loadDictionary } from "../../i18n";
import type { Account, TeMechanisms, TeProjectView, TeView } from "../../lib/ipc";
import type { TeRunApi } from "./TeRunDialog";
import { type TeApi, TokenEconomizerPanel } from "./TokenEconomizerPanel";

vi.mock("../terminal/XtermView", () => ({ XtermView: () => <div data-testid="terminal" /> }));

afterEach(cleanup);
beforeAll(async () => {
  await loadDictionary("pt-BR");
});

const PROFILES: TeView["profiles"] = [
  { profile: "economy", values: { microskills: "envfacts", toolprune: "propose", loopguard: "off" }, calls_model: [] },
  { profile: "balanced", values: { microskills: "envfacts", toolprune: "auto", loopguard: "nudge" }, calls_model: ["loopguard"] },
  { profile: "full", values: { microskills: "envfacts+distiller", toolprune: "auto", loopguard: "nudge" }, calls_model: ["microskills", "loopguard"] },
];
const VALUES: TeView["values"] = [
  ["microskills", [["off", false], ["envfacts", false], ["distiller", true], ["envfacts+distiller", true]]],
  ["toolprune", [["auto", false], ["propose", false], ["off", false]]],
  ["loopguard", [["nudge", true], ["off", false]]],
];

/** Shaped like the app's answer with the plugin installed in Claude Code only. */
const VIEW: TeView = {
  python: { path: "/usr/bin/python3", version: "3.13.18", ok: true },
  git: true,
  clone_dir: "/data/integrations/TokenEconomizer",
  clone: { state: "official", commit: "7993da5c0ffee" },
  agents: [
    {
      agent: "claude",
      version: "2.1.346",
      plugin: { state: "installed", enabled: true, version: "0.1.0", from_app_clone: true, source: "/data/integrations/TokenEconomizer/plugin" },
      tested: { low: "2.1.300", high: "2.1.329" },
      within_tested: false,
    },
    { agent: "codex", version: "0.177.4", plugin: { state: "not_installed" }, tested: { low: "0.153.1", high: "0.171.0" }, within_tested: false },
  ],
  doctor: [
    ["python", "3.13.18 ok"],
    ["claude", "catalog not probed"],
  ],
  profiles: PROFILES,
  values: VALUES,
};

const PROJECT: TeProjectView = {
  status: {
    repo: "proj",
    repo_root: "/work/proj",
    microskills: "off",
    facts_injected: 0,
    sessions_folded: 3,
    toolprune: "propose",
    proposal: ["NotebookEdit", "WebSearch"],
    applied: [],
    loopguard: "nudge",
    ledger: {
      sessions: 3,
      imported_sessions: 0,
      priced_sessions: 3,
      fallback_sessions: 0,
      effective_tokens: 182_400,
      overhead_tokens: 1_200,
      overhead_frac: 0.0065,
      requests: 40,
      nudges: 1,
      aborts: 0,
      turns: 12,
    },
    warnings: [],
  },
  status_error: null,
  mechanisms: { microskills: "off", toolprune: "propose", loopguard: "nudge" },
  profile: null,
  microskills: "no facts yet",
};

const ACCOUNTS: Account[] = [{ id: "b", name: "Empresa B", color: "purple", claude_dir: "/Users/ana/.claude-b", codex_dir: "/Users/ana/.codex-b" }];

function fakeApi(view: TeView = VIEW, project: TeProjectView = PROJECT) {
  const calls = { view: [] as (string | null)[], project: [] as [string, string, string | null][], set: [] as [string, [string, string][], boolean][], plans: [] as unknown[] };
  const run: TeRunApi = {
    plan: async (request) => {
      calls.plans.push(request);
      return { id: 1, steps: ["te --host claude --cwd /work/proj toolprune apply"] };
    },
    start: async () => ({ id: 1, program: "te", args: [], cwd: "/" }),
    finish: async () => ({ kind: "not_confirmed" }),
    discard: async () => {},
    stop: async () => {},
  };
  const api: TeApi = {
    view: async (account) => {
      calls.view.push(account);
      return view;
    },
    project: async (folder, agent, account) => {
      calls.project.push([folder, agent, account]);
      return project;
    },
    setConfig: async (folder, values, global) => {
      calls.set.push([folder, values, global]);
      return Object.fromEntries(values) as unknown as TeMechanisms;
    },
    checkUpdate: async () => ({ current: "7993da5c0ffee", latest: "8a01b2c0ffee" }),
    pickFolder: async () => "/work/proj",
    run,
  };
  return { api, calls };
}

async function show(api: TeApi, language: "en" | "pt-BR" = "en") {
  await act(async () => {
    render(
      <I18nProvider language={language}>
        <TokenEconomizerPanel accounts={ACCOUNTS} onManageAccounts={() => {}} api={api} />
      </I18nProvider>,
    );
  });
}

describe("TokenEconomizerPanel", () => {
  it("shows each agent's plugin as its own list reported it, with the matching actions", async () => {
    const { api } = fakeApi();
    await show(api);
    expect(screen.getByText("Installed in 1 of 2")).toBeTruthy();
    expect(screen.getByText(/official repository · 7993da5/)).toBeTruthy();
    expect(screen.getByText(/Installed, on/)).toBeTruthy();
    // Codex has no plugin: only Install. Claude has it from the app's copy.
    for (const name of ["Install", "Update", "Record catalog", "Remove"]) expect(screen.getByRole("button", { name })).toBeTruthy();
    // Versions outside the README's table are flagged, not blocked.
    expect(screen.getByText(/tested with versions 2.1.300 to 2.1.329/)).toBeTruthy();
    expect(screen.getByText(/tool catalog is not recorded yet/)).toBeTruthy();
  });

  it("reads the chosen account's folders", async () => {
    const { api, calls } = fakeApi();
    await show(api);
    await act(async () => {
      fireEvent.change(screen.getByLabelText("Account"), { target: { value: "b" } });
    });
    expect(calls.view).toEqual([null, "b"]);
  });

  it("installs nothing from a folder that is not the official repository", async () => {
    const other: TeView = {
      ...VIEW,
      clone: { state: "other", detail: "remote is https://example.com/fork.git" },
      agents: VIEW.agents.slice(1),
      doctor: null,
    };
    const { api } = fakeApi(other);
    await show(api);
    expect(screen.getByRole("alert").textContent).toContain("is not a clone of github.com/microsoft/TokenEconomizer");
    expect(screen.queryByRole("button", { name: "Install" })).toBeNull();
    expect(screen.queryByText(/Project/)).toBeNull();
  });

  it("shows a project's ledger as cost in tokens, never as money saved", async () => {
    const { api, calls } = fakeApi();
    await show(api);
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Choose folder…" }));
    });
    expect(calls.project).toEqual([["/work/proj", "claude", null]]);
    expect(screen.getByText("182.4K")).toBeTruthy();
    expect(screen.getByText(/It does not measure savings/)).toBeTruthy();
    expect(document.body.textContent).not.toMatch(/[$€£]|R\$/);
  });

  it("applies a cost profile and shows the values te config show read back", async () => {
    const { api, calls } = fakeApi();
    await show(api, "pt-BR");
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Escolher pasta…" }));
    });
    // The project's values match no profile.
    expect(screen.getByRole("radio", { name: /Personalizado/ }).getAttribute("aria-checked")).toBe("true");
    fireEvent.click(screen.getByRole("radio", { name: /Econômica/ }));
    expect(screen.getByRole("radio", { name: /Econômica/ }).getAttribute("aria-checked")).toBe("true");
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Aplicar" }));
    });
    expect(calls.set).toEqual([
      [
        "/work/proj",
        [
          ["microskills", "envfacts"],
          ["toolprune", "propose"],
          ["loopguard", "off"],
        ],
        false,
      ],
    ]);
    expect(screen.getByText(/Confirmado pelo te config show: microskills=envfacts · toolprune=propose · loopguard=off/)).toBeTruthy();
  });

  it("says which values call a model", async () => {
    const { api } = fakeApi();
    await show(api);
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Choose folder…" }));
    });
    const loop = screen.getByLabelText("Loop guard") as HTMLSelectElement;
    expect(within(loop).getByRole("option", { name: "nudge · calls a model" })).toBeTruthy();
    expect(screen.getByText(/spend tokens from the signed-in account/)).toBeTruthy();
  });

  it("offers the waiting pruning proposal through the official command", async () => {
    const { api, calls } = fakeApi();
    await show(api);
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Choose folder…" }));
    });
    expect(screen.queryByRole("button", { name: "Give tools back" })).toBeNull();
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Apply proposal" }));
    });
    expect(calls.plans).toEqual([{ action: "apply_proposal", agent: "claude", account: null, project: "/work/proj" }]);
    expect(screen.getByText("te --host claude --cwd /work/proj toolprune apply")).toBeTruthy();
  });

  it("compares the copy with the official repository only when asked", async () => {
    const { api } = fakeApi();
    const check = vi.spyOn(api, "checkUpdate");
    await show(api);
    expect(check).not.toHaveBeenCalled();
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Check for updates" }));
    });
    expect(screen.getByText("New version in the official repository: 7993da5 → 8a01b2c.")).toBeTruthy();
  });
});
