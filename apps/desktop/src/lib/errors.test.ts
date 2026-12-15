import { describe, expect, it } from "vitest";
import en from "../i18n/en.json";
import { format, type MessageKey } from "../i18n";
import { describeError } from "./errors";
import { OutsideAppError } from "./ipc";

const t = (key: MessageKey, values?: Record<string, string | number>) => format(en[key], values);

/** The text of every Rust source file of the backend, read by Vite at test time. */
const sources = Object.values(
  import.meta.glob<string>(["../../src-tauri/core/src/**/*.rs", "../../src-tauri/src/**/*.rs"], { query: "?raw", import: "default", eager: true }),
);

describe("describeError", () => {
  it("gives known codes their own sentence, with the detail", () => {
    expect(describeError(t, { code: "project.missing", detail: "/a/b" })).toBe("The folder no longer exists: /a/b");
    expect(describeError(t, { code: "worktree.not_clean", detail: "" })).toBe("This worktree has changes. Commit or discard them first.");
  });

  it("shows the backend's detail for codes it does not know", () => {
    expect(describeError(t, { code: "something.new", detail: "it broke" })).toBe("Something failed: it broke");
  });

  it("explains that the browser preview has no system access", () => {
    expect(describeError(t, new OutsideAppError())).toBe(en["err.outside_app"]);
  });
});

describe("every backend message has a translation", () => {
  it("covers every rule code the Rust code can return", () => {
    const codes = new Set<string>();
    for (const text of sources) {
      for (const match of text.matchAll(/"((?:archive|git|library|organize|progress|project|skill|worktree)\.[a-z_]+)"/g)) codes.add(match[1] as string);
    }
    // Blockers and the organize preview use some codes as data, shown with their own keys.
    for (const blocker of ["organize.override_file", "organize.link", "organize.not_a_file"]) codes.delete(blocker);
    expect(codes.size).toBeGreaterThan(40);
    const missing = [...codes].filter((code) => !(`err.${code}` in en));
    expect(missing).toEqual([]);
  });

  it("covers every finding of the context audit", () => {
    const ids = new Set<string>();
    for (const text of sources) for (const match of text.matchAll(/Finding::new\("([a-z_0-9]+)"\)/g)) ids.add(match[1] as string);
    expect(ids.size).toBeGreaterThan(10);
    expect([...ids].filter((id) => !(`find.${id}` in en))).toEqual([]);
  });
});
