import { describe, expect, it } from "vitest";
import type { Capabilities } from "../../lib/ipc";
import { displayCommand, effortChoices, modelChoices, planAvailable } from "./options";

const codex: Capabilities = {
  agent: "codex",
  sandbox_modes: ["read-only", "workspace-write", "danger-full-access"],
  approval_policies: ["on-request", "never"],
  config_override: true,
  cd_flag: true,
  models: [
    { id: "gpt-6.3-astra", label: "GPT-6.3-Astra", efforts: ["low", "high", "persistent"], default_effort: "low" },
    { id: "gpt-5.5", label: "gpt-5.5", efforts: ["low", "high"], default_effort: null },
  ],
};
const claude: Capabilities = { agent: "claude", permission_modes: ["acceptEdits", "plan"], efforts: ["low", "max"], model_aliases: ["opus", "sonnet"] };

describe("terminal options", () => {
  it("offers only what the CLI listed", () => {
    expect(modelChoices(codex).map((c) => c.value)).toEqual(["gpt-6.3-astra", "gpt-5.5"]);
    expect(modelChoices(claude).map((c) => c.value)).toEqual(["opus", "sonnet"]);
    expect(modelChoices(null)).toEqual([]);
  });

  it("limits effort to the chosen model, or to levels every model shares", () => {
    expect(effortChoices(codex, "gpt-6.3-astra")).toEqual(["low", "high", "persistent"]);
    expect(effortChoices(codex, null)).toEqual(["low", "high"]);
    expect(effortChoices({ ...codex, config_override: false }, null)).toEqual([]);
    expect(effortChoices(claude, "opus")).toEqual(["low", "max"]);
  });

  it("offers Plan only when the read-only mode is listed", () => {
    expect(planAvailable(codex)).toBe(true);
    expect(planAvailable({ ...claude, permission_modes: ["acceptEdits"] })).toBe(false);
  });

  it("quotes arguments with spaces or shell characters for display", () => {
    expect(displayCommand("codex", ["--cd", "/tmp/My Project", "--", "it's & done"])).toBe(
      "codex --cd '/tmp/My Project' -- 'it'\\''s & done'",
    );
  });
});
