// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { useEffect } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { I18nProvider } from "../../i18n";
import type { SessionInfo, SetupOutcome, TerminalEvent } from "../../lib/ipc";
import type { LiveSession } from "../terminal/sessions";
import { outcomeMessage, SetupDialog, type SetupApi } from "./SetupDialog";

// xterm.js needs a real canvas; this stand-in replays the session like the real view.
vi.mock("../terminal/XtermView", () => ({
  XtermView: ({ session, onExit }: { session: LiveSession<unknown>; onExit: (code: number | null) => void }) => {
    useEffect(() => session.subscribe((event) => event.kind === "exit" && onExit(event.code)), [session, onExit]);
    return <div data-testid="terminal" />;
  },
}));

afterEach(cleanup);

const INFO: SessionInfo = { id: 7, program: "/opt/homebrew/bin/brew", args: ["install", "rtk"], cwd: "/Users/ana" };

function fakeApi(outcome: SetupOutcome, exit: number | null) {
  const finished: [number, number | null][] = [];
  const api: SetupApi = {
    start: async (onEvent: (event: TerminalEvent) => void) => {
      setTimeout(() => {
        onEvent({ kind: "output", data: "==> Pouring rtk\r\n" });
        onEvent({ kind: "exit", code: exit });
      }, 0);
      return INFO;
    },
    finish: async (id, code) => {
      finished.push([id, code]);
      return outcome;
    },
    stop: async () => {},
  };
  return { api, finished };
}

async function open(api: SetupApi, onClose = vi.fn()) {
  await act(async () => {
    render(
      <I18nProvider language="en">
        <SetupDialog action="install" manager="homebrew" command="brew install rtk" onClose={onClose} api={api} />
      </I18nProvider>,
    );
  });
  return onClose;
}

describe("SetupDialog", () => {
  it("runs nothing until the person presses Run", async () => {
    const { api, finished } = fakeApi({ kind: "removed" }, 0);
    const start = vi.spyOn(api, "start");
    await open(api);
    expect(screen.getByText("brew install rtk")).toBeTruthy();
    expect(start).not.toHaveBeenCalled();
    expect(finished).toHaveLength(0);
  });

  it("shows the result of RTK's check after the command ends, once", async () => {
    const { api, finished } = fakeApi({ kind: "installed", version: "rtk 1.3.0", path: "/opt/homebrew/bin/rtk" }, 0);
    const onClose = await open(api);
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Run" }));
    });
    await act(async () => {
      await new Promise((r) => setTimeout(r, 10));
    });
    expect(finished).toEqual([[7, 0]]);
    expect(screen.getByRole("status").textContent).toContain("Installed: rtk 1.3.0, at /opt/homebrew/bin/rtk");
    // The footer button (the header X has the same label).
    fireEvent.click(screen.getAllByRole("button", { name: "Close" }).at(-1) as HTMLElement);
    expect(onClose).toHaveBeenCalledWith(true);
  });

  it("never calls a failed command a success", () => {
    expect(outcomeMessage({ kind: "failed", code: 1 }).good).toBe(false);
    expect(outcomeMessage({ kind: "not_found_yet" }).good).toBe(false);
    expect(outcomeMessage({ kind: "still_present", path: "/x/rtk" }).good).toBe(false);
    expect(outcomeMessage({ kind: "updated", from: "rtk 1.2.1", to: "rtk 1.3.0" }).good).toBe(true);
  });
});
