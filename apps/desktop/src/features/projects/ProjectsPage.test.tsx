// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { I18nProvider, loadDictionary } from "../../i18n";
import { projectsIpc, type ListedProject, type ProjectEntry, type ProjectOverview } from "../../lib/workspaceIpc";
import { ProjectsPage, type ProjectsApi } from "./ProjectsPage";

afterEach(cleanup);
beforeAll(async () => {
  await loadDictionary("pt-BR");
});

const entry = (name: string, extra: Partial<ListedProject> = {}): ListedProject => ({
  path: `/work/${name}`,
  name,
  favorite: false,
  last_opened: Math.floor(Date.now() / 1000) - 3600,
  profile: {},
  exists: true,
  ...extra,
});

function fakeApi(list: ListedProject[]) {
  let items = [...list];
  const api: ProjectsApi = {
    list: vi.fn(async () => items),
    open: vi.fn(async (path: string) => items.find((p) => p.path === path) as ProjectEntry),
    favorite: vi.fn(async (path: string, favorite: boolean) => {
      items = items.map((p) => (p.path === path ? { ...p, favorite } : p));
      return items.find((p) => p.path === path) as ProjectEntry;
    }),
    rename: vi.fn(async (path: string, name: string) => {
      items = items.map((p) => (p.path === path ? { ...p, name } : p));
      return items.find((p) => p.path === path) as ProjectEntry;
    }),
    forget: vi.fn(async (path: string) => {
      items = items.filter((p) => p.path !== path);
    }),
    reveal: vi.fn(async () => {}),
  };
  return api;
}

const renderPage = async (api: ProjectsApi) => {
  await act(async () => {
    render(
      <I18nProvider language="pt-BR">
        <ProjectsPage launch={vi.fn()} api={api} />
      </I18nProvider>,
    );
  });
};

describe("ProjectsPage", () => {
  it("lists favourites apart from recents and opens the first project", async () => {
    await renderPage(fakeApi([entry("site", { favorite: true }), entry("api")]));
    expect(screen.getByText("Favoritos")).toBeTruthy();
    expect(screen.getByText("Recentes")).toBeTruthy();
    expect(screen.getByRole("heading", { name: "site" })).toBeTruthy();
    expect(screen.getByRole("tab", { name: "Andamento" })).toBeTruthy();
  });

  it("filters the list by name or path", async () => {
    await renderPage(fakeApi([entry("site"), entry("api")]));
    await act(async () => {
      fireEvent.change(screen.getByPlaceholderText("Buscar projetos"), { target: { value: "ap" } });
    });
    const list = screen.getByRole("navigation", { name: "Projetos" });
    expect(list.textContent).toContain("api");
    expect(list.textContent).not.toContain("site");
  });

  it("says plainly when a project's folder is gone, and offers no actions on it", async () => {
    await renderPage(fakeApi([entry("old", { exists: false })]));
    expect(screen.getByText(/Esta pasta não existe mais/)).toBeTruthy();
    expect(screen.queryByRole("tab", { name: "Git" })).toBeNull();
  });

  it("forgets a project only after confirmation, without touching the folder", async () => {
    const api = fakeApi([entry("site"), entry("api")]);
    await renderPage(api);
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Remover da lista" }));
    });
    expect(api.forget).not.toHaveBeenCalled();
    expect(screen.getByText(/A pasta e os arquivos não são tocados/)).toBeTruthy();
    await act(async () => {
      fireEvent.click(screen.getAllByRole("button", { name: "Remover da lista" }).at(0) as HTMLElement);
    });
    expect(api.forget).toHaveBeenCalledWith("/work/site");
    expect(screen.getByRole("heading", { name: "api" })).toBeTruthy();
  });

  it("renames the entry in the list", async () => {
    const api = fakeApi([entry("site")]);
    await renderPage(api);
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Renomear na lista" }));
    });
    const input = screen.getByRole("textbox", { name: "Renomear na lista" });
    await act(async () => {
      fireEvent.change(input, { target: { value: "Site da loja" } });
      fireEvent.submit(input.closest("form") as HTMLFormElement);
    });
    expect(api.rename).toHaveBeenCalledWith("/work/site", "Site da loja");
    expect(screen.getByRole("heading", { name: "Site da loja" })).toBeTruthy();
  });

  it("keeps the agent just saved as the project's default on screen", async () => {
    const api = fakeApi([entry("site")]);
    const overview: ProjectOverview = {
      path: "/work/site",
      language: "pt-BR",
      layout: { progress: "DOCS/ANDAMENTO.md", docs: "DOCS", attachments: "ANEXOS", code: "CODIGO", legacy: "DOCS/LEGADO" },
      agents_md: true,
      claude_md: true,
      progress: true,
      v1: false,
      skills: [],
      detected: { folder: "/work/site", technologies: [], commands: {} },
      git_root: null,
    };
    vi.spyOn(projectsIpc, "overview").mockResolvedValue(overview);
    // The backend saves the profile; the next list shows it.
    const saved = vi.spyOn(projectsIpc, "profile").mockImplementation(async (path, profile) => {
      (api.list as ReturnType<typeof vi.fn>).mockResolvedValue([entry("site", { profile })]);
      return { ...entry("site"), path, profile } as ProjectEntry;
    });
    await renderPage(api);
    const claude = await screen.findByRole("tab", { name: "Claude Code" });
    await act(async () => {
      fireEvent.click(claude);
    });
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Salvar como padrão deste projeto" }));
    });
    expect(saved).toHaveBeenCalledWith("/work/site", expect.objectContaining({ agent: "claude" }));
    await waitFor(() => expect(screen.getByText(/Novas sessões neste projeto começam com estas opções/)).toBeTruthy());
    expect(screen.getByRole("tab", { name: "Claude Code" }).getAttribute("aria-selected")).toBe("true");
    vi.restoreAllMocks();
  });
});
