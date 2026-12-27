import { beforeEach, describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  ApiError,
  appSetKind,
  appUpdate,
  autostartGet,
  autostartSet,
  onLive,
  onTracking,
  settingsSet,
  statsBackground,
  statsBlocks,
  statsCurrentDay,
  statsStrips,
  statsSummary,
  statsTop,
  toApiError,
  trackingPause,
  trackingResume,
  trackingStatus,
} from ".";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/event", () => ({ listen: vi.fn() }));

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
    await statsBackground({ kind: "day", day: "2026-12-09" }, 5);
    expect(invokeMock.mock.calls).toEqual([
      ["stats_summary", { range: { kind: "day", day: "2026-12-09" } }],
      [
        "stats_top",
        {
          query: {
            range: { kind: "ms", from_ms: 0, to_ms: 10 },
            until_ms: null,
            block: "apps",
            limit: 5,
          },
        },
      ],
      ["stats_blocks", { range: { kind: "week", day: "2026-12-09" } }],
      ["stats_current_day", undefined],
      [
        "stats_background",
        { range: { kind: "day", day: "2026-12-09" }, untilMs: 5 },
      ],
    ]);
  });

  it("pass untilMs only when given", async () => {
    invokeMock.mockResolvedValue({});
    const day = { kind: "day", day: "2026-12-09" } as const;
    await statsSummary(day, 1234);
    await statsStrips(day, null);
    await statsTop(day, "apps", 3, 99);
    expect(invokeMock.mock.calls).toEqual([
      ["stats_summary", { range: day, untilMs: 1234 }],
      ["stats_strips", { range: day }],
      [
        "stats_top",
        { query: { range: day, until_ms: 99, block: "apps", limit: 3 } },
      ],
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

describe("app rules", () => {
  it("send the threshold and policy, or null to inherit", async () => {
    invokeMock.mockResolvedValue(null);
    await appUpdate(7, 30, null);
    expect(invokeMock.mock.calls).toEqual([
      ["app_update", { id: 7, thresholdS: 30, signals: null }],
    ]);
  });
});

describe("settingsSet", () => {
  it("sends one change after the other, also after an error", async () => {
    const answers: (() => void)[] = [];
    invokeMock.mockImplementation(
      () =>
        new Promise((_, reject) => {
          answers.push(() => {
            reject(new Error("no"));
          });
        }),
    );
    const first = settingsSet({ "afk.game_s": 45 });
    const second = settingsSet({ "afk.game_s": 60 });
    await vi.waitFor(() => {
      expect(answers).toHaveLength(1);
    });
    answers[0]?.();
    await expect(first).rejects.toThrow();
    await vi.waitFor(() => {
      expect(answers).toHaveLength(2);
    });
    answers[1]?.();
    await expect(second).rejects.toThrow();
    expect(invokeMock.mock.calls).toEqual([
      ["settings_set", { changes: { "afk.game_s": 45 } }],
      ["settings_set", { changes: { "afk.game_s": 60 } }],
    ]);
  });
});

describe("onLive", () => {
  it("listens to the live event and passes the payload on", async () => {
    const listenMock = vi.mocked(listen);
    const unlisten = vi.fn();
    listenMock.mockResolvedValue(unlisten);
    const got: unknown[] = [];
    const un = await onLive((l) => got.push(l));
    const [name, handler] = listenMock.mock.calls[0] ?? [];
    expect(name).toBe("live");
    const payload = { settled_ms: 1, now_ms: 2, days: [], now: null };
    handler({ event: "live", id: 1, payload });
    expect(got).toEqual([payload]);
    expect(un).toBe(unlisten);
  });
});

describe("tracking wrappers", () => {
  it("sends minutes, or null until resumed", async () => {
    invokeMock.mockResolvedValue(null);
    await trackingPause(15);
    await trackingPause(null);
    await trackingResume();
    expect(invokeMock.mock.calls).toEqual([
      ["tracking_pause", { minutes: 15 }],
      ["tracking_pause", { minutes: null }],
      ["tracking_resume", undefined],
    ]);
  });

  it("returns the status and passes tracking events on", async () => {
    const status = { paused: true, paused_until_ms: 42 };
    invokeMock.mockResolvedValue(status);
    expect(await trackingStatus()).toEqual(status);
    const listenMock = vi.mocked(listen);
    listenMock.mockReset();
    listenMock.mockResolvedValue(vi.fn());
    const got: unknown[] = [];
    await onTracking((s) => got.push(s));
    const [name, handler] = listenMock.mock.calls[0] ?? [];
    expect(name).toBe("tracking");
    handler({ event: "tracking", id: 1, payload: status });
    expect(got).toEqual([status]);
  });
});

describe("autostart wrappers", () => {
  it("reads the status and sends on/off", async () => {
    invokeMock.mockResolvedValueOnce({ available: true, enabled: false });
    expect(await autostartGet()).toEqual({ available: true, enabled: false });
    invokeMock.mockResolvedValue(null);
    await autostartSet(true);
    expect(invokeMock.mock.calls).toEqual([
      ["autostart_get", undefined],
      ["autostart_set", { on: true }],
    ]);
  });
});
