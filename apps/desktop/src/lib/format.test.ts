import { describe, expect, it } from "vitest";
import { baseName, estimateTokens, formatBytes, formatIsoDate, localIsoMinute, parentOf, relativeTime } from "./format";

describe("localIsoMinute", () => {
  it("writes local time to the minute with the UTC offset, as the progress file expects", () => {
    const value = localIsoMinute(new Date(2026, 11, 14, 18, 55, 42));
    expect(value).toMatch(/^2026-12-14T18:55[+-]\d{2}:\d{2}$/);
    const offset = -new Date(2026, 11, 14, 18, 55).getTimezoneOffset();
    const sign = offset >= 0 ? "+" : "-";
    const abs = Math.abs(offset);
    expect(value.endsWith(`${sign}${String(Math.floor(abs / 60)).padStart(2, "0")}:${String(abs % 60).padStart(2, "0")}`)).toBe(true);
  });
});

describe("sizes", () => {
  it("uses decimal steps, matching the unit names, in the reader's language", () => {
    expect(formatBytes(512, "en")).toMatch(/512\s?byte/);
    expect(formatBytes(32768, "en")).toMatch(/^32\.8\s?kB$/i);
    expect(formatBytes(1500, "pt-BR")).toMatch(/^1,5\s?kB$/i);
    expect(formatBytes(2_500_000, "en")).toMatch(/^2\.5\s?MB$/i);
  });

  it("estimates about four bytes per token, rounding up", () => {
    expect(estimateTokens(0)).toBe(0);
    expect(estimateTokens(1)).toBe(1);
    expect(estimateTokens(32768)).toBe(8192);
  });
});

describe("paths", () => {
  it("takes the last folder and the parent on both separators", () => {
    expect(baseName("/Users/a/Projects/site/")).toBe("site");
    expect(baseName("C:\\work\\api")).toBe("api");
    expect(parentOf("/Users/a/Projects/site")).toBe("/Users/a/Projects");
    expect(parentOf("C:\\work\\api")).toBe("C:\\work");
  });
});

describe("relativeTime", () => {
  it("speaks in the reader's language", () => {
    const now = Date.UTC(2026, 11, 14, 12);
    expect(relativeTime(now / 1000 - 3 * 86400, "en", now)).toBe("3 days ago");
    expect(relativeTime(now / 1000 - 2 * 3600, "pt-BR", now)).toBe("há 2 horas");
  });
});

describe("formatIsoDate", () => {
  it("reads the progress file's dates and leaves other text alone", () => {
    expect(formatIsoDate("2026-12-14T18:55-03:00", "en")).not.toBe("2026-12-14T18:55-03:00");
    expect(formatIsoDate("2026-12-14T18:55-03:00", "en")).toMatch(/2026/);
    expect(formatIsoDate("ontem à tarde", "pt-BR")).toBe("ontem à tarde");
  });
});
