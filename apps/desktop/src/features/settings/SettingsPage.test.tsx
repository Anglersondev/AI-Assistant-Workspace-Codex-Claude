import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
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
