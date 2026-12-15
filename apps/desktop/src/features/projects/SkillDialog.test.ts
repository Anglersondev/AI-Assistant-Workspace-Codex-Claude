import { describe, expect, it } from "vitest";
import { skillSlug, validSkillName } from "./SkillDialog";

describe("skill names", () => {
  it("accepts the rule both agents share", () => {
    for (const name of ["start-here", "plan", "a1-b2"]) expect(validSkillName(name), name).toBe(true);
    for (const name of ["", "-x", "x-", "a--b", "Upper", "with space", "x".repeat(65)]) expect(validSkillName(name), name).toBe(false);
  });

  it("makes a valid name from a prompt title", () => {
    expect(skillSlug("Revisão de segurança")).toBe("revisao-de-seguranca");
    expect(skillSlug("  API & Banco!! ")).toBe("api-banco");
    expect(validSkillName(skillSlug("Auditoría completa — v2"))).toBe(true);
  });
});
