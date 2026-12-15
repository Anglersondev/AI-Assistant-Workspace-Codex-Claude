import { describe, expect, it } from "vitest";

// docs/RELEASING.md, step 1: every file carries the same release version, or
// the installers, the About page and the update check disagree. Read as
// files (tests run from apps/desktop; the interface has no Node types).
// `\r?\n`: Windows checkouts may turn line ends into CRLF.
const fs: { readFileSync: (path: string, encoding: "utf8") => string } = await import("node:fs" as string);
const read = (path: string) => fs.readFileSync(path, "utf8");

function versions(): Record<string, string | undefined> {
  const lock = JSON.parse(read("package-lock.json")) as { version: string; packages: Record<string, { version?: string }> };
  const cargoLock = read("src-tauri/Cargo.lock");
  const locked = (name: string) => new RegExp(`name = "${name}"\\r?\\nversion = "([^"]+)"`).exec(cargoLock)?.[1];
  return {
    "package.json": (JSON.parse(read("package.json")) as { version: string }).version,
    "package-lock.json": lock.version,
    'package-lock.json packages[""]': lock.packages[""]?.version,
    "src-tauri/tauri.conf.json": (JSON.parse(read("src-tauri/tauri.conf.json")) as { version: string }).version,
    "src-tauri/Cargo.toml": /\[workspace\.package\]\r?\nversion = "([^"]+)"/.exec(read("src-tauri/Cargo.toml"))?.[1],
    "Cargo.lock ai-assistant-workspace": locked("ai-assistant-workspace"),
    "Cargo.lock aiw_core": locked("aiw_core"),
  };
}

describe("release version", () => {
  it("is the same in every file the release guide lists", () => {
    const found = versions();
    const expected = found["package.json"];
    expect(expected).toMatch(/^\d+\.\d+\.\d+$/);
    for (const [file, version] of Object.entries(found)) {
      expect({ file, version }).toEqual({ file, version: expected });
    }
  });

  it("has an entry in the changelog", () => {
    const version = versions()["package.json"]!;
    expect(read("../../CHANGELOG.md")).toContain(`## ${version} — `);
  });
});
