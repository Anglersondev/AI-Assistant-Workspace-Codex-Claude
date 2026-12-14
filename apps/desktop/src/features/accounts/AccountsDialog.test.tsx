// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { useEffect } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { I18nProvider } from "../../i18n";
import type { Account, AccountDraft, AccountsView, AgentAuth, TerminalEvent } from "../../lib/ipc";
import type { LiveSession } from "../terminal/sessions";
import { AccountsDialog, type AccountsApi } from "./AccountsDialog";

vi.mock("../terminal/XtermView", () => ({
  XtermView: ({ session, onExit }: { session: LiveSession<unknown>; onExit: (code: number | null) => void }) => {
    useEffect(() => session.subscribe((event) => event.kind === "exit" && onExit(event.code)), [session, onExit]);
    return <div data-testid="terminal" />;
  },
}));

afterEach(cleanup);

const work: Account = { id: "a1", name: "Empresa B", color: "purple", claude_dir: "/Users/ana/.claude-empresa-b", codex_dir: null };

function fakeApi(overrides: Partial<AccountsApi> = {}) {
  const saved: AccountDraft[] = [];
  const logins: [string | null, string, string, string][] = [];
  let signedIn = false;
  const view: AccountsView = {
    accounts: [work],
    colors: ["blue", "purple", "pink", "red", "orange", "yellow", "green", "graphite"],
    default_claude: "/Users/ana/.claude",
    default_codex: "/Users/ana/.codex",
    overriding_env: [],
  };
  const auth = (account: string | null): AgentAuth[] => [
    { agent: "codex", auth: { state: "signed_in", method: "ChatGPT", detail: "" } },
    { agent: "claude", auth: { state: account === "a1" && signedIn ? "signed_in" : "signed_out", method: null, detail: "" } },
  ];
  const api: AccountsApi = {
    view: async () => view,
    suggest: async (name) => ({ claude_dir: `/Users/ana/.claude-${name.toLowerCase().replace(/\W+/g, "-")}`, codex_dir: `/Users/ana/.codex-${name.toLowerCase().replace(/\W+/g, "-")}` }),
    save: async (draft) => {
      saved.push(draft);
      return { ...work, ...draft, id: "a2" } as Account;
    },
    remove: async () => {},
    auth: async (account) => auth(account),
    login: async (account, agent, action, method, onEvent: (event: TerminalEvent) => void) => {
      logins.push([account, agent, action, method]);
      setTimeout(() => {
        signedIn = true;
        onEvent({ kind: "exit", code: 0 });
      }, 0);
      return { id: 3, program: "claude", args: ["auth", "login"], cwd: "/Users/ana" };
    },
    stop: async () => {},
    ...overrides,
  };
  return { api, saved, logins, view };
}

async function open(api: AccountsApi) {
  await act(async () => {
    render(
      <I18nProvider language="en">
        <AccountsDialog api={api} onClose={() => {}} />
      </I18nProvider>,
    );
  });
}

describe("AccountsDialog", () => {
  it("lists the default sign-in and each account with its own state", async () => {
    const { api } = fakeApi();
    await open(api);
    expect(screen.getByText("Default")).toBeTruthy();
    expect(screen.getByText("Empresa B")).toBeTruthy();
    expect(screen.getByText("/Users/ana/.claude-empresa-b")).toBeTruthy();
    // The account has no Codex folder: it uses the default sign-in.
    expect(screen.getByText("Uses the default sign-in")).toBeTruthy();
    expect(screen.getAllByText("Signed out").length).toBeGreaterThan(0);
  });

  it("suggests folders from the name and saves the draft", async () => {
    const { api, saved } = fakeApi();
    await open(api);
    fireEvent.click(screen.getByText("New account"));
    fireEvent.change(screen.getByPlaceholderText("Company A"), { target: { value: "Hotel SPA" } });
    // No folder is used until the person ticks it.
    fireEvent.click(screen.getByLabelText("Own folder for Claude Code"));
    await act(async () => {
      await new Promise((r) => setTimeout(r, 250));
    });
    expect((screen.getByLabelText("Folder for Claude Code") as HTMLInputElement).value).toBe("");
    await act(async () => {
      fireEvent.click(screen.getByText("Save"));
    });
    expect(saved[0]?.name).toBe("Hotel SPA");
    expect(saved[0]?.claude_dir).toBe("");
  });

  it("fills the suggested folders while the person has not edited them", async () => {
    const { api, saved } = fakeApi();
    await open(api);
    fireEvent.click(screen.getByText("New account"));
    fireEvent.change(screen.getByPlaceholderText("Company A"), { target: { value: "Hotel SPA" } });
    await act(async () => {
      await new Promise((r) => setTimeout(r, 250));
    });
    await act(async () => {
      fireEvent.click(screen.getByText("Save"));
    });
    expect(saved[0]).toMatchObject({ claude_dir: "/Users/ana/.claude-hotel-spa", codex_dir: "/Users/ana/.codex-hotel-spa" });
  });

  it("shows the backend's refusal in words", async () => {
    const { api } = fakeApi({ save: async () => Promise.reject({ code: "account.folder_in_use", detail: "x" }) });
    await open(api);
    fireEvent.click(screen.getByText("New account"));
    await act(async () => {
      fireEvent.click(screen.getByText("Save"));
    });
    expect(screen.getByRole("alert").textContent).toBe("Another account already uses this folder.");
  });

  it("runs the official sign-in in the account's folder and reads the state again", async () => {
    const { api, logins } = fakeApi();
    await open(api);
    const signIn = screen.getAllByRole("button", { name: "Sign in" });
    // Rows: default Claude, default Codex is signed in (Sign out), account Claude.
    await act(async () => {
      fireEvent.click(signIn.at(-1) as HTMLElement);
    });
    expect(screen.getByText(/CLAUDE_CONFIG_DIR=\/Users\/ana\/\.claude-empresa-b claude auth login/)).toBeTruthy();
    expect(logins).toHaveLength(0);
    await act(async () => {
      fireEvent.click(screen.getByText("Run"));
    });
    await act(async () => {
      await new Promise((r) => setTimeout(r, 10));
    });
    expect(logins).toEqual([["a1", "claude", "login", "default"]]);
    expect(screen.getByRole("status").textContent).toContain("Signed in");
  });

  it("offers the CLI's own sign-in methods and says what Console does not keep apart", async () => {
    const { api, logins } = fakeApi();
    await open(api);
    await act(async () => {
      fireEvent.click(screen.getAllByRole("button", { name: "Sign in" }).at(-1) as HTMLElement);
    });
    const methods = screen.getByRole("radiogroup", { name: "Sign-in method" });
    expect(Array.from(methods.querySelectorAll("[role=radio]"), (b) => b.textContent)).toEqual(["Claude account (subscription)", "Anthropic Console (API)", "Company SSO"]);
    await act(async () => {
      fireEvent.click(screen.getByRole("radio", { name: "Anthropic Console (API)" }));
    });
    expect(screen.getByText(/claude auth login --console/)).toBeTruthy();
    expect(screen.getByText(/not kept apart per account/)).toBeTruthy();
    await act(async () => {
      fireEvent.click(screen.getByText("Run"));
    });
    expect(logins).toEqual([["a1", "claude", "login", "console"]]);
  });

  it("warns when a variable makes every account use one credential", async () => {
    const { api, view } = fakeApi();
    view.overriding_env = ["ANTHROPIC_API_KEY"];
    await open(api);
    expect(screen.getByRole("alert").textContent).toContain("ANTHROPIC_API_KEY");
  });
});
