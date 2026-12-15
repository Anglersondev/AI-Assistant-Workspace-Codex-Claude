// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { I18nProvider, loadDictionary } from "../../i18n";
import type { Imported, V1Found } from "../../lib/migrationIpc";
import { ImportDialog, type ImportChoices } from "./ImportDialog";

beforeAll(async () => {
  await loadDictionary("pt-BR");
});

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

const FOUND: V1Found = {
  sources: ["/home/ana/.local/state/assistente-ia"],
  projects: [
    { path: "/home/ana/Projetos/blog", exists: true, recent: true, favorite: false, last_opened: 3, profile: { agent: "codex", mode: "plan" } },
    { path: "/home/ana/Projetos/loja", exists: true, recent: true, favorite: true, last_opened: 2, profile: { agent: "claude", effort: "high", mode: "plan" } },
    { path: "/home/ana/Projetos/antigo", exists: false, recent: true, favorite: false, last_opened: 1, profile: {} },
  ],
  parent: "/home/ana/Projetos",
  language: "pt-BR",
  left_out: [
    { what: "usage_cache", count: 1 },
    { what: "rtk_switches", count: 2 },
  ],
};

const RESULT: Imported = { added: 2, already_listed: 0, favorites: 1, profiles: 2, missing: 0, over_limit: 0 };

function setup({ found = FOUND, hasParent = false, hasLanguage = false, apply = vi.fn().mockResolvedValue(RESULT), pick = vi.fn().mockResolvedValue(null) } = {}) {
  const scan = vi.fn().mockResolvedValue(found);
  const onApplied = vi.fn<(choices: ImportChoices) => void>();
  render(
    <I18nProvider language="pt-BR">
      <ImportDialog api={{ available: vi.fn(), scan, apply }} pick={pick} hasParent={hasParent} hasLanguage={hasLanguage} onClose={vi.fn()} onApplied={onApplied} />
    </I18nProvider>,
  );
  return { scan, apply, pick, onApplied };
}

describe("ImportDialog", () => {
  it("lists what version 1 kept; a missing folder is shown but cannot be ticked", async () => {
    const { scan } = setup();
    expect(scan).toHaveBeenCalledWith(null);
    const list = await screen.findByRole("region", { name: "Projetos" });
    const boxes = within(list).getAllByRole("checkbox");
    expect(boxes.map((b) => (b as HTMLInputElement).checked)).toEqual([true, true, false, true]);
    expect((boxes[2] as HTMLInputElement).disabled).toBe(true);
    expect(within(list).getByText("A pasta não existe mais, então não dá para importar.")).toBeTruthy();
    expect(within(list).getByText("Favorito")).toBeTruthy();
    expect(within(list).getByText("Claude Code · Planejar (somente leitura) · Esforço: high")).toBeTruthy();
    expect(screen.getByText(/Chaves de ligar e desligar o RTK \(2\)/)).toBeTruthy();
    expect(screen.getByText(/Senhas, tokens e logins nunca são lidos/)).toBeTruthy();
  });

  it("imports the ticked projects and hands back the folder and language", async () => {
    const { apply, onApplied } = setup();
    fireEvent.click(await screen.findByRole("button", { name: "Importar" }));
    await waitFor(() => expect(apply).toHaveBeenCalledWith(null, ["/home/ana/Projetos/blog", "/home/ana/Projetos/loja"], true));
    expect(onApplied).toHaveBeenCalledWith({ parent: "/home/ana/Projetos", language: "pt-BR" });
    expect(await screen.findByText("Importação concluída.")).toBeTruthy();
    expect(screen.getByText("2 projetos adicionados")).toBeTruthy();
    expect(screen.getByText("1 favorito novo")).toBeTruthy();
  });

  it("keeps what the new app already has, and can leave projects and profiles behind", async () => {
    const { apply, onApplied } = setup({ hasParent: true, hasLanguage: true });
    const list = await screen.findByRole("region", { name: "Projetos" });
    fireEvent.click(within(list).getAllByRole("checkbox")[0]!);
    fireEvent.click(screen.getByRole("checkbox", { name: /Trazer também o agente/ }));
    expect((screen.getByRole("checkbox", { name: /Pasta dos projetos novos/ }) as HTMLInputElement).checked).toBe(false);
    expect((screen.getByRole("checkbox", { name: /Idioma da interface/ }) as HTMLInputElement).checked).toBe(false);
    fireEvent.click(screen.getByRole("button", { name: "Importar" }));
    await waitFor(() => expect(apply).toHaveBeenCalledWith(null, ["/home/ana/Projetos/loja"], false));
    expect(onApplied).toHaveBeenCalledWith({ parent: null, language: null });
  });

  it("when nothing is found, offers to pick version 1's folder and reads that one", async () => {
    const empty: V1Found = { sources: [], projects: [], parent: null, language: null, left_out: [] };
    const pick = vi.fn().mockResolvedValue("/media/backup/assistente-ia");
    const { scan } = setup({ found: empty, pick });
    expect(await screen.findByText(/Nenhum dado da versão 1 foi encontrado nos lugares de costume/)).toBeTruthy();
    expect((screen.getByRole("button", { name: "Importar" }) as HTMLButtonElement).disabled).toBe(true);
    fireEvent.click(screen.getByRole("button", { name: /Escolher a pasta/ }));
    await waitFor(() => expect(scan).toHaveBeenLastCalledWith("/media/backup/assistente-ia"));
    expect(await screen.findByText(/Nenhum dado da versão 1 foi encontrado em \/media\/backup\/assistente-ia/)).toBeTruthy();
  });

  it("says when the list changed after the preview, and imports nothing", async () => {
    const apply = vi.fn().mockRejectedValue({ code: "migration.changed", detail: "/home/ana/Projetos/blog" });
    const { onApplied } = setup({ apply });
    fireEvent.click(await screen.findByRole("button", { name: "Importar" }));
    expect(await screen.findByText("A lista da versão 1 mudou depois da prévia (/home/ana/Projetos/blog). Revise de novo.")).toBeTruthy();
    expect(onApplied).not.toHaveBeenCalled();
  });
});
