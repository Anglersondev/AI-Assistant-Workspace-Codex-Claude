// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { I18nProvider } from "../../i18n";
import type { ApplyReport, PlanView } from "../../lib/ipc";
import { ChangeDialog, type ChangeApi } from "./ChangeDialog";

afterEach(cleanup);

const plan: PlanView = {
  id: 7,
  agent: "claude",
  action: "enable",
  command: ["/opt/homebrew/bin/rtk", "init", "-g", "--auto-patch"],
  preview: "[dry-run] would patch settings.json (PreToolUse, matcher \"Bash\"): /Users/a/.claude/settings.json\n",
  files: [
    { path: "/Users/a/.claude/settings.json", existed: true, size: 233 },
    { path: "/Users/a/.claude/RTK.md", existed: false, size: 0 },
  ],
};

const report = (confirmed: boolean): ApplyReport => ({
  backup_id: "20261213-031000-rtk-enable-claude",
  exit_code: 0,
  output: "RTK hook registered (global).",
  after: { agent: "claude", state: confirmed ? "active" : "partial", lines: [], error: null },
  confirmed,
});

function api(overrides: Partial<ChangeApi> = {}): ChangeApi {
  return {
    plan: vi.fn(async () => plan),
    apply: vi.fn(async () => report(true)),
    cancel: vi.fn(async () => {}),
    restore: vi.fn(async () => ({ safety_backup: "s", restored: ["/Users/a/.claude/settings.json"], removed: ["/Users/a/.claude/RTK.md"] })),
    ...overrides,
  };
}

async function open(fake: ChangeApi, onClose = vi.fn()) {
  await act(async () => {
    render(
      <I18nProvider language="en">
        <ChangeDialog agent="claude" action="enable" onClose={onClose} api={fake} />
      </I18nProvider>,
    );
  });
  return onClose;
}

describe("ChangeDialog", () => {
  it("shows the exact command, RTK's preview and the files, and changes nothing before authorization", async () => {
    const fake = api();
    await open(fake);
    expect(screen.getByText("/opt/homebrew/bin/rtk init -g --auto-patch")).toBeTruthy();
    expect(screen.getByText(/would patch settings.json/)).toBeTruthy();
    expect(screen.getByText("233 bytes")).toBeTruthy();
    expect(screen.getByText("new file")).toBeTruthy();
    expect(fake.apply).not.toHaveBeenCalled();
  });

  it("cancelling discards the plan on the backend and reports nothing changed", async () => {
    const fake = api();
    const onClose = await open(fake);
    fireEvent.click(screen.getByText("Cancel"));
    expect(fake.cancel).toHaveBeenCalledWith(7);
    expect(onClose).toHaveBeenCalledWith(false);
  });

  it("applies the authorized plan, shows RTK's verification and can undo it", async () => {
    const fake = api();
    const onClose = await open(fake);
    await act(async () => {
      fireEvent.click(screen.getByText("Authorize and apply"));
    });
    expect(fake.apply).toHaveBeenCalledWith(7);
    expect(screen.getByText("Done. RTK's own check confirms the change.")).toBeTruthy();
    expect(screen.getByText(/20261213-031000-rtk-enable-claude/)).toBeTruthy();

    await act(async () => {
      fireEvent.click(screen.getByText("Undo"));
    });
    expect(fake.restore).toHaveBeenCalledWith("20261213-031000-rtk-enable-claude");
    expect(screen.getByText(/1 files put back, 1 files created by the change removed/)).toBeTruthy();
    // The "confirmed" box describes the state before the undo, so it goes away.
    expect(screen.queryByText(/confirms the change/)).toBeNull();
    fireEvent.click(screen.getByText("Close"));
    expect(onClose).toHaveBeenCalledWith(true);
  });

  it("does not call an unconfirmed change done", async () => {
    await open(api({ apply: vi.fn(async () => report(false)) }));
    await act(async () => {
      fireEvent.click(screen.getByText("Authorize and apply"));
    });
    expect(screen.queryByText(/confirms the change/)).toBeNull();
    expect(screen.getByText(/does not confirm the change/)).toBeTruthy();
    expect(screen.getByText(/Incomplete/)).toBeTruthy();
  });

  it("shows a refused plan as an error and never applies", async () => {
    const fake = api({ plan: vi.fn(async () => Promise.reject({ code: "rtk.not_rtk", detail: "the program called rtk is not RTK" })) });
    await open(fake);
    expect(screen.getByRole("alert").textContent).toContain("is not RTK");
    expect(fake.apply).not.toHaveBeenCalled();
  });
});
