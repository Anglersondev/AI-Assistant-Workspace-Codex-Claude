// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { I18nProvider, loadDictionary } from "../../i18n";
import type { LibraryState } from "../../lib/workspaceIpc";
import { LibraryPage, type LibraryApi } from "./LibraryPage";

afterEach(cleanup);
beforeAll(async () => {
  await loadDictionary("pt-BR");
});

function fakeApi(initial: LibraryState) {
  let state = initial;
  const api: LibraryApi = {
    state: vi.fn(async () => state),
    favorite: vi.fn(async (id: string, favorite: boolean) => {
      state = { ...state, favorites: favorite ? [...state.favorites, id] : state.favorites.filter((f) => f !== id) };
      return state;
    }),
    remove: vi.fn(async (id: string) => {
      state = { ...state, prompts: state.prompts.filter((p) => p.id !== id) };
      return state;
    }),
  };
  return api;
}

const renderPage = async (api: LibraryApi) => {
  await act(async () => {
    render(
      <I18nProvider language="pt-BR">
        <LibraryPage launch={vi.fn()} api={api} />
      </I18nProvider>,
    );
  });
  // The prompts of the language load in a separate file; wait until they are listed.
  await waitFor(() => expect(screen.getByRole("list", { name: "Biblioteca" }).querySelectorAll("li button").length).toBeGreaterThan(0));
};

describe("LibraryPage", () => {
  it("shows the ready-made prompts in the app's language", async () => {
    await renderPage(fakeApi({ favorites: [], prompts: [] }));
    // The prompts of each language load on demand; under a busy test run that can take a moment.
    await waitFor(() => expect(screen.getByRole("list", { name: "Biblioteca" }).querySelectorAll("li").length).toBe(21));
    expect(screen.getByRole("heading", { level: 2 }).textContent).toBe("Auditoria completa");
  });

  it("marks a favourite and filters by it", async () => {
    const api = fakeApi({ favorites: [], prompts: [] });
    await renderPage(api);
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Adicionar aos favoritos" }));
    });
    expect(api.favorite).toHaveBeenCalledWith("builtin:auditoria", true);
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Favoritos" }));
    });
    expect(screen.getByRole("list", { name: "Biblioteca" }).querySelectorAll("li").length).toBe(1);
  });

  it("deletes an own prompt only after confirmation", async () => {
    const api = fakeApi({ favorites: [], prompts: [{ id: "user:1", title: "Deploy", category: "", text: "Passos de deploy", updated: 1 }] });
    await renderPage(api);
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Meus" }));
    });
    expect(screen.getByRole("heading", { level: 2 }).textContent).toBe("Deploy");
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Excluir" }));
    });
    expect(api.remove).not.toHaveBeenCalled();
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Excluir de vez" }));
    });
    expect(api.remove).toHaveBeenCalledWith("user:1");
  });
});
