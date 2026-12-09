import { beforeEach, describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import {
  ApiError,
  appSetKind,
  statsBlocks,
  statsCurrentDay,
  statsSummary,
  statsTop,
  toApiError,
} from ".";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

const invokeMock = vi.mocked(invoke);

beforeEach(() => {
  invokeMock.mockReset();
});

describe("toApiError", () => {
  it("keeps known codes and messages", () => {
    const e = toApiError({ code: "db", message: "database error: locked" });
    expect(e).toBeInstanceOf(ApiError);
    expect(e.code).toBe("db");
    expect(e.message).toBe("database error: locked");
  });

  it("maps unexpected shapes to unknown", () => {
    expect(toApiError({ code: "nope", message: "x" }).code).toBe("unknown");
    expect(toApiError("boom")).toMatchObject({
      code: "unknown",
      message: "boom",
    });
  });
});

describe("stats wrappers", () => {
  it("call the commands with typed arguments", async () => {
    invokeMock.mockResolvedValue({});
    await statsSummary({ kind: "day", day: "2026-12-09" });
    await statsTop({ kind: "ms", from_ms: 0, to_ms: 10 }, "apps", 5);
    await statsBlocks({ kind: "week", day: "2026-12-09" });
    invokeMock.mockResolvedValue("2026-12-09");
    await expect(statsCurrentDay()).resolves.toBe("2026-12-09");
    expect(invokeMock.mock.calls).toEqual([
      ["stats_summary", { range: { kind: "day", day: "2026-12-09" } }],
      [
        "stats_top",
        {
          range: { kind: "ms", from_ms: 0, to_ms: 10 },
          block: "apps",
          limit: 5,
        },
      ],
      ["stats_blocks", { range: { kind: "week", day: "2026-12-09" } }],
      ["stats_current_day", undefined],
    ]);
  });

  it("reject with ApiError", async () => {
    invokeMock.mockRejectedValue({ code: "invalid_argument", message: "bad" });
    await expect(
      statsTop({ kind: "day", day: "x" }, "apps", 5),
    ).rejects.toMatchObject({
      name: "ApiError",
      code: "invalid_argument",
      message: "bad",
    });
  });
});

describe("appSetKind", () => {
  it("sends the kind, or null to reset", async () => {
    invokeMock.mockResolvedValue(null);
    await appSetKind(7, "game");
    await appSetKind(7, null);
    expect(invokeMock.mock.calls).toEqual([
      ["app_set_kind", { id: 7, kind: "game" }],
      ["app_set_kind", { id: 7, kind: null }],
    ]);
  });
});
