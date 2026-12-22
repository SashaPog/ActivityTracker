// @vitest-environment jsdom
import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Live, Summary } from "../api";
import { useDashboardStats } from "./useDashboardStats";

const HOUR = 3_600_000;
const D1 = Date.UTC(2026, 11, 9);
const D2 = D1 + 24 * HOUR;
const none = { active_ms: 0, passive_ms: 0, afk_ms: 0, used_ms: 0 };

/** The api module, replaced: each call waits for the test to answer it. */
const api = vi.hoisted(() => {
  type Pending = { arg: unknown; until: unknown; done: (v: unknown) => void };
  const calls = new Map<string, Pending[]>();
  const ask =
    (name: string) =>
    (arg: unknown, ...rest: unknown[]) =>
      new Promise((done, fail) => {
        const list = calls.get(name) ?? [];
        calls.set(name, list);
        list.push({
          arg,
          until: rest[rest.length - 1],
          done: (v) => {
            if (v instanceof Error) fail(v);
            else done(v);
          },
        });
      });
  const onLiveCb: { current: null | ((l: unknown) => void) } = {
    current: null,
  };
  const nowAnswer: { current: unknown } = { current: null };
  return { calls, onLiveCb, nowAnswer, ask };
});

vi.mock("../api", async (importActual) => ({
  ...(await importActual<typeof import("../api")>()),
  statsSummary: api.ask("summary"),
  statsBlocks: api.ask("blocks"),
  statsStrips: api.ask("strips"),
  statsTop: (arg: unknown, _b: string, _l: number, until: unknown) =>
    api.ask("top")(arg, until),
  statsBackground: api.ask("background"),
  liveNow: () => Promise.resolve(api.nowAnswer.current),
  onLive: (cb: (l: unknown) => void) => {
    api.onLiveCb.current = cb;
    return Promise.resolve(() => undefined);
  },
}));

const day = (from: number) => ({ from_ms: from, to_ms: from + 24 * HOUR });

type Taken = Map<string, { done: (v: unknown) => void }[]>;

/** The answers to every query, as a day starting at `from`. */
function results(from: number, used: number): Record<string, unknown> {
  const range = day(from);
  const summary: Summary = {
    range,
    active_ms: used,
    passive_ms: 0,
    afk_ms: 0,
    away_ms: 0,
    desktop_ms: 0,
    used_ms: used,
  };
  return {
    summary,
    blocks: { range, browser: none, games: none, apps: none },
    strips: { days: [] },
    top: { range, entries: [], total: 0 },
    background: { range, watch_ms: 0, audio_ms: 0 },
  };
}

/** Takes the queries the hook has made so far, to answer them later. */
function takeAll(): Taken {
  const taken: Taken = new Map();
  for (const [name, list] of api.calls) taken.set(name, list.splice(0));
  return taken;
}

async function answer(taken: Taken, from: number, used: number) {
  const r = results(from, used);
  await act(() => {
    for (const [name, list] of taken) for (const p of list) p.done(r[name]);
    return Promise.resolve();
  });
}

/** Answers every query the hook has made so far. */
const answerAll = (from: number, used: number) => answer(takeAll(), from, used);

const liveAt = (settled: number): Live => ({
  settled_ms: settled,
  now_ms: settled,
  days: [],
  now: null,
});

const pending = (name: string) => api.calls.get(name)?.length ?? 0;
const first = (name: string) => api.calls.get(name)?.[0];

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["setInterval", "clearInterval", "Date"] });
  vi.setSystemTime(D1);
  api.calls.clear();
  api.onLiveCb.current = null;
  api.nowAnswer.current = null;
});
afterEach(() => {
  vi.useRealTimers();
});

describe("useDashboardStats", () => {
  it("loads the range at once and shows it", async () => {
    const { result } = renderHook(() => useDashboardStats("day", "2026-12-09"));
    expect(result.current.stats).toBeNull();
    await answerAll(D1, 5000);
    expect(result.current.stats?.summary.used_ms).toBe(5000);
    expect(result.current.error).toBeNull();
    expect(result.current.query?.key).toBe("day:2026-12-09");
  });

  it("asks for nothing while there is no day", () => {
    renderHook(() => useDashboardStats("day", null));
    expect(pending("summary")).toBe(0);
  });

  it("polls every 10 s while no live event comes", async () => {
    renderHook(() => useDashboardStats("day", "2026-12-09"));
    await answerAll(D1, 1);
    await act(async () => {
      await vi.advanceTimersByTimeAsync(10_000);
    });
    expect(pending("summary")).toBe(1);
  });

  it("does not poll while live events arrive, and re-queries at the new settled point", async () => {
    const { result } = renderHook(() => useDashboardStats("day", "2026-12-09"));
    await answerAll(D1, 1);
    const settled = D1 + HOUR;
    act(() => {
      api.onLiveCb.current?.(liveAt(settled));
    });
    expect(result.current.live?.settled_ms).toBe(settled);
    expect(first("summary")?.until).toBe(settled);
    await answerAll(D1, 2);
    // Fresh events every 4 s: nothing to poll for.
    for (let i = 0; i < 5; i++) {
      await act(async () => {
        await vi.advanceTimersByTimeAsync(4_000);
        api.onLiveCb.current?.(liveAt(settled));
      });
    }
    expect(pending("summary")).toBe(0);
    expect(result.current.stats?.summary.used_ms).toBe(2);
  });

  it("keeps the old result while a new settled point is queried", async () => {
    const { result } = renderHook(() => useDashboardStats("day", "2026-12-09"));
    await answerAll(D1, 1);
    act(() => {
      api.onLiveCb.current?.(liveAt(D1 + HOUR));
    });
    await answerAll(D1, 100);
    act(() => {
      api.onLiveCb.current?.(liveAt(D1 + 2 * HOUR));
    });
    expect(pending("summary")).toBe(1);
    expect(result.current.stats?.summary.used_ms).toBe(100);
  });

  it("asks for the live time when the window opens", async () => {
    api.nowAnswer.current = liveAt(D1 + HOUR);
    const { result } = renderHook(() => useDashboardStats("day", "2026-12-09"));
    await act(async () => {
      await Promise.resolve();
    });
    expect(result.current.live?.settled_ms).toBe(D1 + HOUR);
  });

  it("goes back to polling when live events stop", async () => {
    const { result } = renderHook(() => useDashboardStats("day", "2026-12-09"));
    act(() => {
      api.onLiveCb.current?.(liveAt(D1 + HOUR));
    });
    await answerAll(D1, 1);
    await act(async () => {
      await vi.advanceTimersByTimeAsync(10_000);
    });
    expect(result.current.live).toBeNull();
    await answerAll(D1, 3);
    expect(result.current.stats?.summary.used_ms).toBe(3);
  });

  it("shows an error, and clears it with the next good answer", async () => {
    const { result } = renderHook(() => useDashboardStats("day", "2026-12-09"));
    await act(() => {
      for (const p of takeAll().get("summary") ?? [])
        p.done(new Error("db is busy"));
      return Promise.resolve();
    });
    expect(result.current.error).toBe("db is busy");
    await act(async () => {
      await vi.advanceTimersByTimeAsync(10_000);
    });
    await answerAll(D1, 7);
    expect(result.current.error).toBeNull();
    expect(result.current.stats?.summary.used_ms).toBe(7);
  });

  it("on a day change keeps the old day until the new one comes", async () => {
    const { result, rerender } = renderHook(
      ({ d }) => useDashboardStats("day", d),
      { initialProps: { d: "2026-12-09" } },
    );
    await answerAll(D1, 5);
    rerender({ d: "2026-12-10" });
    expect(result.current.query).toBeNull();
    expect(result.current.stats?.summary.used_ms).toBe(5);
    await answerAll(D2, 9);
    expect(result.current.stats?.summary.used_ms).toBe(9);
    expect(result.current.query?.key).toBe("day:2026-12-10");
  });

  it("drops a late answer of the day that was left", async () => {
    const { result, rerender } = renderHook(
      ({ d }) => useDashboardStats("day", d),
      { initialProps: { d: "2026-12-09" } },
    );
    const old = takeAll();
    rerender({ d: "2026-12-10" });
    await answerAll(D2, 9);
    // The first day answers last, with other numbers.
    await answer(old, D1, 1);
    expect(result.current.stats?.summary.used_ms).toBe(9);
    expect(result.current.query?.key).toBe("day:2026-12-10");
  });

  it("does not ask for day strips in a month", () => {
    renderHook(() => useDashboardStats("month", "2026-12-09"));
    expect(pending("summary")).toBe(1);
    expect(pending("strips")).toBe(0);
  });
});
