import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { I18nProvider } from "../i18n";
import { CommandPalette, filterCommands, normalize, type Command } from "./CommandPalette";

const ran: string[] = [];
const command = (id: string, label: string, group: string, keywords?: string): Command => ({ id, label, group, keywords, run: () => ran.push(id) });

const COMMANDS = [
  command("settings", "Configurações", "Ir para"),
  command("terminal", "Terminal", "Ir para"),
  command("diagnostics", "Diagnóstico", "Ir para"),
  command("focus", "Modo foco", "Ações", "focus"),
  command("dark", "Tema: Escuro", "Aparência", "dark theme"),
  command("loja", "Loja Virtual", "Projetos", "/Users/ana/Projetos/loja"),
];

describe("command palette", () => {
  afterEach(() => {
    cleanup();
    ran.length = 0;
  });

  it("finds labels without accents and by keyword", () => {
    expect(normalize("Configurações")).toBe("configuracoes");
    expect(filterCommands(COMMANDS, "configuracoes").map((c) => c.id)).toEqual(["settings"]);
    expect(filterCommands(COMMANDS, "dark").map((c) => c.id)).toEqual(["dark"]);
    expect(filterCommands(COMMANDS, "ana loja").map((c) => c.id)).toEqual(["loja"]);
    expect(filterCommands(COMMANDS, "")).toHaveLength(COMMANDS.length);
    expect(filterCommands(COMMANDS, "zzz")).toEqual([]);
  });

  it("keeps groups together and puts labels that start with the word first", () => {
    const list = [command("a", "Abrir terminal", "G1"), command("b", "Terminal", "G1"), command("c", "Terminal", "G2")];
    expect(filterCommands(list, "term").map((c) => c.id)).toEqual(["b", "a", "c"]);
  });

  it("runs the chosen command with the keyboard and closes", () => {
    let closed = 0;
    render(
      <I18nProvider language="en">
        <CommandPalette commands={COMMANDS} onClose={() => closed++} />
      </I18nProvider>,
    );
    const box = screen.getByRole("combobox");
    expect(document.activeElement).toBe(box);
    fireEvent.change(box, { target: { value: "o" } });
    fireEvent.keyDown(box, { key: "ArrowDown" });
    const selected = screen.getAllByRole("option").find((o) => o.getAttribute("aria-selected") === "true");
    expect(box.getAttribute("aria-activedescendant")).toBe(selected?.id);
    fireEvent.keyDown(box, { key: "Enter" });
    expect(closed).toBe(1);
    expect(ran).toHaveLength(1);
  });

  it("says when nothing matches and closes with Escape", () => {
    let closed = 0;
    render(
      <I18nProvider language="en">
        <CommandPalette commands={COMMANDS} onClose={() => closed++} />
      </I18nProvider>,
    );
    const box = screen.getByRole("combobox");
    fireEvent.change(box, { target: { value: "zzz" } });
    expect(screen.queryAllByRole("option")).toHaveLength(0);
    fireEvent.keyDown(box, { key: "Escape" });
    expect(closed).toBe(1);
    expect(ran).toEqual([]);
  });
});
