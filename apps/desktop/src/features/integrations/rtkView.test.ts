import { describe, expect, it } from "vitest";
import type { RtkStatus } from "../../lib/ipc";
import { actionsFor, formatCount, hookTone, rtkHeadline } from "./rtkView";

const found: RtkStatus = {
  probe: { tool: "rtk", path: "/opt/homebrew/bin/rtk", state: "found", version: "rtk 1.3.0", checked_at: 1 },
  identity: { state: "confirmed" },
  savings: null,
  hooks: [],
};

describe("RTK view helpers", () => {
  it("never shows a partial or unknown hook as active", () => {
    expect(hookTone("active").tone).toBe("ok");
    expect(hookTone("partial").tone).toBe("warn");
    expect(hookTone("unknown").tone).toBe("warn");
    expect(hookTone("inactive").tone).toBe("idle");
  });

  it("offers only changes RTK can make from each state", () => {
    expect(actionsFor("active")).toEqual(["disable"]);
    expect(actionsFor("inactive")).toEqual(["enable"]);
    expect(actionsFor("partial")).toEqual(["enable", "disable"]);
    expect(actionsFor("unknown")).toEqual([]);
  });

  it("flags a program called rtk that is not RTK", () => {
    expect(rtkHeadline(found, false).label).toBe("status.found");
    expect(rtkHeadline({ ...found, identity: { state: "not_rtk", detail: "x" } }, false).tone).toBe("bad");
    expect(rtkHeadline({ ...found, probe: { tool: "rtk", path: null, state: "missing", checked_at: 1 } }, false).label).toBe("status.missing");
    expect(rtkHeadline(null, true).tone).toBe("busy");
  });

  it("formats counts for the person's language", () => {
    expect(formatCount(53, "en")).toBe("53");
    expect(formatCount(1_250_000, "en")).toBe("1.3M");
    expect(formatCount(1234, "pt-BR")).toBe("1.234");
  });
});
