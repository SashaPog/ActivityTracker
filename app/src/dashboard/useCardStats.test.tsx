// @vitest-environment jsdom
import { act, renderHook } from "@testing-library/react";
import type { ReactNode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Live, RangeArg, TimeRange } from "../api";
import { useCardStats, type CardQuery } from "./useCardStats";
import { LiveProvider } from "./useLive";

const HOUR = 3_600_000;
const D1 = Date.UTC(2026, 11, 9);
const D2 = D1 + 24 * HOUR;

/** The live events of the api, driven by the test. */
const events = vi.hoisted(() => {
  const send: { current: null | ((l: unknown) => void) } = { current: null };
  const now: { current: unknown } = { current: null };
  return { send, now };
});
vi.mock("../api", async (importActual) => ({
  ...(await importActual<typeof import("../api")>()),
  liveNow: () => Promise.resolve(events.now.current),
  onLive: (cb: (l: unknown) => void) => {
    events.send.current = cb;
    return Promise.resolve(() => undefined);
  },
}));

interface Stored {
  range: TimeRange;
  used: number;
  /** Live time added by `combine`. */
  until: number | null;
}

/** Each ask waits for the test to answer it. */
interface Ask {
  arg: RangeArg;
  until: number | null;
  answer: (used: number | Error) => void;
}
let asks: Ask[] = [];

const query: CardQuery<Stored, { used: number }> = {
  fetch: (arg, until) =>
    new Promise((resolve, reject) => {
      const from = arg.kind === "day" && arg.day === "2026-12-10" ? D2 : D1;
      asks.push({
        arg,
        until,
        answer: (used) => {
          if (used instanceof Error) reject(used);
          else
            resolve({
              range: { from_ms: from, to_ms: from + 24 * HOUR },
              used,
              until,
            });
        },
      });
    }),
  rangeTo: (s) => s.range.to_ms,
  combine: (s, live) => ({ used: s.used + (live?.days.length ?? 0) }),
};

const wrapper = ({ children }: { children: ReactNode }) => (
  <LiveProvider>{children}</LiveProvider>
);

const liveAt = (settled: number): Live => ({
  settled_ms: settled,
  now_ms: settled,
  days: [],
  now: null,
  trouble: null,
});

const mount = (day: string | null = "2026-12-09", enabled = true) =>
  renderHook(({ d }) => useCardStats(query, { kind: "day", day: d, enabled }), {
    wrapper,
    initialProps: { d: day },
  });

/** Answers the oldest ask that is waiting. */
async function answerNext(used: number | Error) {
  await act(async () => {
    asks.shift()?.answer(used);
    await Promise.resolve();
  });
}

const send = async (live: Live) => {
  await act(async () => {
    events.send.current?.(live);
    await Promise.resolve();
  });
};
const wait = (ms: number) =>
  act(async () => {
    await vi.advanceTimersByTimeAsync(ms);
  });

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["setInterval", "clearInterval", "Date"] });
  vi.setSystemTime(D1);
  asks = [];
  events.send.current = null;
  events.now.current = null;
});
afterEach(() => {
  vi.useRealTimers();
});

describe("useCardStats", () => {
  it("asks for the range at once and shows the answer", async () => {
    const { result } = mount();
    expect(result.current.value).toBeNull();
    expect(asks).toHaveLength(1);
    expect(asks[0]?.arg).toEqual({ kind: "day", day: "2026-12-09" });
    await answerNext(5);
    expect(result.current.value).toEqual({ used: 5 });
    expect(result.current.error).toBeNull();
  });

  it("asks for nothing without a day, or when it is off", () => {
    mount(null);
    mount("2026-12-09", false);
    expect(asks).toHaveLength(0);
  });

  it("keeps the last range for a moment only", async () => {
    vi.useFakeTimers();
    const { result, rerender } = mount();
    await answerNext(5);
    rerender({ d: "2026-12-10" });
    await wait(100);
    expect(result.current.value).toEqual({ used: 5 });
    await wait(200);
    expect(result.current.value).toBeNull();
    await answerNext(7);
    expect(result.current.value).toEqual({ used: 7 });
  });

  it("asks again every 10 s while no live event comes", async () => {
    mount();
    await answerNext(1);
    await wait(10_000);
    expect(asks).toHaveLength(1);
  });

  it("asks again at a new settled point, and not while events only tick", async () => {
    const { result } = mount();
    await answerNext(1);
    const settled = D1 + HOUR;
    await send(liveAt(settled));
    expect(asks).toHaveLength(1);
    expect(asks[0]?.until).toBe(settled);
    await answerNext(2);
    for (let i = 0; i < 5; i++) {
      await wait(4_000);
      await send(liveAt(settled));
    }
    expect(asks).toHaveLength(0);
    expect(result.current.value).toEqual({ used: 2 });
  });

  it("keeps the old result while the new settled point is asked", async () => {
    const { result } = mount();
    await answerNext(1);
    await send(liveAt(D1 + HOUR));
    await answerNext(100);
    await send(liveAt(D1 + 2 * HOUR));
    expect(asks).toHaveLength(1);
    expect(result.current.value).toEqual({ used: 100 });
  });

  it("adds the live time once the ask of its settled point is back", async () => {
    const { result } = mount();
    await answerNext(10);
    await send({ ...liveAt(D1 + HOUR), days: [{}] as Live["days"] });
    // The stored part was asked up to the old point: it does not fit yet.
    expect(result.current.value).toEqual({ used: 10 });
    await answerNext(20);
    expect(result.current.value).toEqual({ used: 21 });
  });

  it("is not drawn again when its value did not change", async () => {
    let renders = 0;
    const { result } = renderHook(
      () => {
        renders += 1;
        return useCardStats(query, { kind: "day", day: "2026-12-09" });
      },
      { wrapper },
    );
    await answerNext(5);
    await send(liveAt(D1 + HOUR));
    await answerNext(5);
    const before = renders;
    await send(liveAt(D1 + HOUR));
    await send(liveAt(D1 + HOUR));
    expect(renders).toBe(before);
    expect(result.current.value).toEqual({ used: 5 });
  });

  it("asks for the live time when the window opens", async () => {
    events.now.current = liveAt(D1 + HOUR);
    mount();
    await act(async () => {
      await Promise.resolve();
    });
    expect(asks.some((a) => a.until === D1 + HOUR)).toBe(true);
  });

  it("goes back to polling when live events stop", async () => {
    const { result } = mount();
    await send(liveAt(D1 + HOUR));
    // The ask of the first render was left behind by the settled point.
    asks.shift();
    await answerNext(1);
    await wait(10_000);
    // No event for 10 s: the snapshot is forgotten and the card asks, uncut.
    // The last ask is the one that counts; those before it are left behind.
    expect(asks[asks.length - 1]?.until).toBeNull();
    await act(async () => {
      for (const a of asks.splice(0)) a.answer(3);
      await Promise.resolve();
    });
    expect(result.current.value).toEqual({ used: 3 });
  });

  it("shows an error, and clears it with the next good answer", async () => {
    const { result } = mount();
    await answerNext(new Error("db is busy"));
    expect(result.current.error).toBe("db is busy");
    await wait(10_000);
    await answerNext(7);
    expect(result.current.error).toBeNull();
    expect(result.current.value).toEqual({ used: 7 });
  });

  it("on a day change keeps the old day until the new one comes", async () => {
    const { result, rerender } = mount();
    await answerNext(5);
    rerender({ d: "2026-12-10" });
    expect(result.current.value).toEqual({ used: 5 });
    await answerNext(9);
    expect(result.current.value).toEqual({ used: 9 });
  });

  it("drops a late answer of the day that was left", async () => {
    const { result, rerender } = mount();
    const first = asks.splice(0);
    rerender({ d: "2026-12-10" });
    await answerNext(9);
    await act(async () => {
      first[0]?.answer(1);
      await Promise.resolve();
    });
    expect(result.current.value).toEqual({ used: 9 });
  });

  it("asks again when what it asks by changes", async () => {
    const { rerender, result } = renderHook(
      ({ extra }) =>
        useCardStats(query, { kind: "day", day: "2026-12-09", extra }),
      { wrapper, initialProps: { extra: "20" } },
    );
    await answerNext(1);
    rerender({ extra: "40" });
    expect(asks).toHaveLength(1);
    expect(result.current.value).toEqual({ used: 1 });
  });

  it("drops an older re-query answered after a newer one (F.1.4)", async () => {
    const { result } = mount();
    await answerNext(10);
    await send(liveAt(D1 + HOUR));
    const older = asks.splice(0);
    await send(liveAt(D1 + 2 * HOUR));
    await answerNext(30);
    await act(async () => {
      older[0]?.answer(20);
      await Promise.resolve();
    });
    expect(result.current.value).toEqual({ used: 30 });
  });
});
