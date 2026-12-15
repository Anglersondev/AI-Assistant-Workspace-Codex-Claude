import { act, cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { I18nProvider } from "../../i18n";
import type { AppLink } from "../../lib/ipc";
import { SettingsPage } from "./SettingsPage";

function show(openLink: (link: AppLink) => Promise<void>) {
  return render(
    <I18nProvider language="en">
      <SettingsPage version="0.1.0" openLink={openLink} />
    </I18nProvider>,
  );
}

describe("about", () => {
  afterEach(cleanup);

  it("credits the author and opens only the app's own links", async () => {
    const opened: AppLink[] = [];
    show(async (link) => {
      opened.push(link);
    });
    expect(screen.getByText("Developed by Anglerson")).toBeTruthy();
    expect(screen.getByText("Version 0.1.0")).toBeTruthy();
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: /anglerson\.com\.br/ }));
      fireEvent.click(screen.getByRole("button", { name: "Buy me a coffee" }));
    });
    expect(opened).toEqual(["website", "donate"]);
  });

  it("says so when the browser cannot be opened", async () => {
    show(async () => {
      throw new Error("no xdg-open");
    });
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Buy me a coffee" }));
    });
    expect(screen.getByRole("alert").textContent).toBe("Could not open the browser on this computer.");
  });
});

describe("settings", () => {
  afterEach(() => {
    cleanup();
    window.localStorage.clear();
  });

  const appearance = () => ({
    theme: "dark" as const,
    onTheme: vi.fn(),
    accent: "default" as const,
    onAccent: vi.fn(),
    sidebar: true,
    onSidebar: vi.fn(),
    language: "en" as const,
    onLanguage: vi.fn(),
    onReset: vi.fn(),
  });

  const showAll = async (settings: ReturnType<typeof appearance>) => {
    await act(async () => {
      render(
        <I18nProvider language="en">
          <SettingsPage
            version="1.0.0"
            dataDir="/data/aiw"
            appearance={settings}
            loadExternal={async () => ({ kind: "mac_terminal", name: "Terminal", has_profiles: true })}
            revealData={async () => {}}
          />
        </I18nProvider>,
      );
    });
  };

  it("changes the look, the language and where sessions open", async () => {
    const settings = appearance();
    await showAll(settings);
    fireEvent.click(within(screen.getByRole("radiogroup", { name: "Theme" })).getByRole("radio", { name: /Black/ }));
    expect(settings.onTheme).toHaveBeenCalledWith("black");
    fireEvent.click(screen.getByRole("radio", { name: "Purple" }));
    expect(settings.onAccent).toHaveBeenCalledWith("purple");
    fireEvent.change(screen.getByRole("combobox", { name: "Language" }), { target: { value: "pt-BR" } });
    expect(settings.onLanguage).toHaveBeenCalledWith("pt-BR");
    fireEvent.click(screen.getByRole("radio", { name: "Terminal" }));
    expect(JSON.parse(window.localStorage.getItem("aiw.terminal") ?? "{}").openIn).toBe("system");
  });

  it("lists the shortcuts and asks before resetting the interface", async () => {
    const settings = appearance();
    await showAll(settings);
    expect(screen.getByText("Command palette")).toBeTruthy();
    expect(screen.getByText("/data/aiw")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Reset interface preferences" }));
    expect(settings.onReset).not.toHaveBeenCalled();
    fireEvent.click(screen.getByRole("button", { name: "Reset" }));
    expect(settings.onReset).toHaveBeenCalledTimes(1);
    expect(screen.getByText("Interface preferences were reset.")).toBeTruthy();
  });
});
