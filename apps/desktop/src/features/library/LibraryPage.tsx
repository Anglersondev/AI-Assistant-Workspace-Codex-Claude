import { BookOpen, Copy, Pencil, Play, Plus, Search, Sparkles, Star, Trash2 } from "lucide-react";
import { lazy, Suspense, useCallback, useEffect, useMemo, useState } from "react";
import { Panel } from "../../components/Panel";
import { Badge, Button, Empty, IconButton, inputClass, Notice } from "../../components/ui";
import { useI18n } from "../../i18n";
import { describeError } from "../../lib/errors";
import { libraryIpc, type LibraryState } from "../../lib/workspaceIpc";
import type { Launch } from "../terminal/launch";
import { CATEGORIES, CATEGORY_LABELS, filterLibrary, isCategory, loadBuiltins, mergeLibrary, type BuiltinPrompt, type LibraryEntry, type LibraryFilter } from "./library";

const PromptEditor = lazy(() => import("./PromptEditor").then((m) => ({ default: m.PromptEditor })));
const UsePromptDialog = lazy(() => import("./UsePromptDialog").then((m) => ({ default: m.UsePromptDialog })));

export interface LibraryApi {
  state: typeof libraryIpc.state;
  favorite: typeof libraryIpc.favorite;
  remove: typeof libraryIpc.remove;
}

/**
 * Ready-made prompts in the app's language, plus the person's own. A prompt
 * can be copied, started in a session, or added to a project as a skill.
 */
export function LibraryPage({ launch, api = libraryIpc }: { launch: Launch; api?: LibraryApi }) {
  const { t, language } = useI18n();
  const [builtins, setBuiltins] = useState<BuiltinPrompt[]>([]);
  const [state, setState] = useState<LibraryState>({ favorites: [], prompts: [] });
  const [stateError, setStateError] = useState<string | null>(null);
  const [filter, setFilter] = useState<LibraryFilter>("all");
  const [query, setQuery] = useState("");
  const [selected, setSelected] = useState<string | null>(null);
  const [copied, setCopied] = useState<string | null>(null);
  const [dialog, setDialog] = useState<{ kind: "edit"; entry: LibraryEntry | null } | { kind: "use"; entry: LibraryEntry; as: "session" | "skill" } | null>(null);
  const [confirmDelete, setConfirmDelete] = useState(false);

  useEffect(() => {
    let current = true;
    loadBuiltins(language).then(
      (list) => current && setBuiltins(list),
      () => current && setBuiltins([]),
    );
    return () => {
      current = false;
    };
  }, [language]);

  const reload = useCallback(() => {
    api.state().then(
      (value) => {
        setState(value);
        setStateError(null);
      },
      (reason) => setStateError(describeError(t, reason)),
    );
  }, [api, t]);
  useEffect(reload, [reload]);

  const entries = useMemo(() => mergeLibrary(builtins, state), [builtins, state]);
  const shown = useMemo(() => filterLibrary(entries, filter, query), [entries, filter, query]);
  const entry = entries.find((e) => e.id === selected) ?? shown[0] ?? null;

  const toggleFavorite = (item: LibraryEntry) =>
    api.favorite(item.id, !item.favorite).then(setState, (reason) => setStateError(describeError(t, reason)));

  const copy = async (item: LibraryEntry) => {
    try {
      await navigator.clipboard.writeText(item.text);
      setCopied(item.id);
      window.setTimeout(() => setCopied((c) => (c === item.id ? null : c)), 1600);
    } catch {
      setStateError(t("lib.copyFailed"));
    }
  };

  const filters: [LibraryFilter, string][] = [
    ["all", t("lib.all")],
    ["favorites", t("lib.favorites")],
    ["mine", t("lib.mine")],
    ...CATEGORIES.map((c) => [c, t(CATEGORY_LABELS[c])] as [LibraryFilter, string]),
  ];

  return (
    <div className="mx-auto flex h-full max-w-[1280px] min-h-0 gap-6">
      <aside className="flex w-[300px] shrink-0 flex-col">
        <div className="flex items-center justify-between">
          <h1 className="text-[22px] font-semibold tracking-tight text-ink">{t("nav.library")}</h1>
          <Button variant="primary" className="h-7 px-2" onClick={() => setDialog({ kind: "edit", entry: null })}>
            <Plus aria-hidden className="size-3.5" />
            {t("lib.new")}
          </Button>
        </div>
        <label className="relative mt-4 block">
          <span className="sr-only">{t("lib.search")}</span>
          <Search aria-hidden className="pointer-events-none absolute left-2.5 top-2 size-3.5 text-ink-faint" />
          <input value={query} onChange={(e) => setQuery(e.target.value)} placeholder={t("lib.search")} className={`${inputClass} pl-8`} />
        </label>
        <div role="group" aria-label={t("lib.filter")} className="mt-3 flex flex-wrap gap-1">
          {filters.map(([id, label]) => (
            <button
              key={id}
              type="button"
              aria-pressed={filter === id}
              onClick={() => setFilter(id)}
              className={`h-6 rounded-full border px-2.5 text-[11px] font-medium ${filter === id ? "border-accent bg-accent-soft text-accent" : "border-line text-ink-muted hover:text-ink"}`}
            >
              {label}
            </button>
          ))}
        </div>
        <ul className="mt-3 min-h-0 flex-1 overflow-y-auto" aria-label={t("nav.library")}>
          {shown.map((item) => (
            <li key={item.id}>
              <button
                type="button"
                onClick={() => {
                  setSelected(item.id);
                  setConfirmDelete(false);
                }}
                aria-current={entry?.id === item.id}
                className={`flex w-full items-start gap-2 rounded-lg px-2.5 py-2 text-left ${entry?.id === item.id ? "bg-accent-soft" : "hover:bg-canvas"}`}
              >
                <span className="min-w-0 flex-1">
                  <span className="flex items-center gap-1.5">
                    <span className="truncate text-[12.5px] font-medium text-ink">{item.title}</span>
                    {item.favorite ? <Star aria-label={t("lib.favorite")} className="size-3 shrink-0 text-warn" fill="currentColor" /> : null}
                  </span>
                  <span className="block truncate text-[11.5px] text-ink-faint">{item.summary}</span>
                </span>
              </button>
            </li>
          ))}
          {shown.length === 0 ? <li className="px-2.5 py-3 text-[12px] text-ink-faint">{t("lib.noMatch")}</li> : null}
        </ul>
      </aside>

      <section className="min-w-0 flex-1">
        {stateError ? (
          <div className="mb-3">
            <Notice tone="warn">{stateError}</Notice>
          </div>
        ) : null}
        {!entry ? (
          <Empty icon={<BookOpen className="size-8" strokeWidth={1.5} />} title={t("lib.emptyTitle")} />
        ) : (
          <Panel className="p-6">
            <div className="flex items-start gap-3">
              <div className="min-w-0 flex-1">
                <div className="flex flex-wrap items-center gap-1.5">
                  {isCategory(entry.category) ? <Badge>{t(CATEGORY_LABELS[entry.category])}</Badge> : null}
                  <Badge tone={entry.builtin ? "neutral" : "accent"}>{entry.builtin ? t("lib.builtin") : t("lib.own")}</Badge>
                </div>
                <h2 className="mt-2 text-[18px] font-semibold tracking-tight text-ink">{entry.title}</h2>
                {entry.builtin ? <p className="mt-1 text-[12.5px] text-ink-muted">{entry.summary}</p> : null}
              </div>
              <IconButton label={entry.favorite ? t("proj.unfavorite") : t("proj.favorite")} onClick={() => void toggleFavorite(entry)} className={entry.favorite ? "text-warn" : ""}>
                <Star aria-hidden className="size-4" fill={entry.favorite ? "currentColor" : "none"} />
              </IconButton>
            </div>
            <pre className="selectable mt-4 whitespace-pre-wrap rounded-lg border border-line bg-canvas p-4 font-sans text-[12.5px] leading-relaxed text-ink">{entry.text}</pre>
            <div className="mt-4 flex flex-wrap gap-2">
              <Button variant="primary" onClick={() => setDialog({ kind: "use", entry, as: "session" })}>
                <Play aria-hidden className="size-3.5" />
                {t("lib.use")}
              </Button>
              <Button onClick={() => void copy(entry)}>
                <Copy aria-hidden className="size-3.5" />
                {copied === entry.id ? t("lib.copied") : t("lib.copy")}
              </Button>
              <Button onClick={() => setDialog({ kind: "use", entry, as: "skill" })} title={t("lib.asSkillHint")}>
                <Sparkles aria-hidden className="size-3.5" />
                {t("lib.asSkill")}
              </Button>
              {entry.builtin ? (
                <Button variant="ghost" onClick={() => setDialog({ kind: "edit", entry: { ...entry, id: "", builtin: false } })}>
                  <Pencil aria-hidden className="size-3.5" />
                  {t("lib.duplicate")}
                </Button>
              ) : (
                <>
                  <Button variant="ghost" onClick={() => setDialog({ kind: "edit", entry })}>
                    <Pencil aria-hidden className="size-3.5" />
                    {t("lib.edit")}
                  </Button>
                  {confirmDelete ? (
                    <Button
                      variant="danger"
                      onClick={() =>
                        api.remove(entry.id).then(
                          (value) => {
                            setState(value);
                            setSelected(null);
                            setConfirmDelete(false);
                          },
                          (reason) => setStateError(describeError(t, reason)),
                        )
                      }
                    >
                      {t("lib.deleteConfirm")}
                    </Button>
                  ) : (
                    <Button variant="ghost" onClick={() => setConfirmDelete(true)}>
                      <Trash2 aria-hidden className="size-3.5" />
                      {t("lib.delete")}
                    </Button>
                  )}
                </>
              )}
            </div>
          </Panel>
        )}
      </section>

      <Suspense fallback={null}>
        {dialog?.kind === "edit" ? (
          <PromptEditor
            entry={dialog.entry}
            onClose={(saved) => {
              setDialog(null);
              if (saved) {
                reload();
                setSelected(saved);
                setFilter("all");
              }
            }}
          />
        ) : null}
        {dialog?.kind === "use" ? <UsePromptDialog entry={dialog.entry} as={dialog.as} launch={launch} onClose={() => setDialog(null)} /> : null}
      </Suspense>
    </div>
  );
}
