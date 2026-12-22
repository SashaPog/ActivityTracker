// @vitest-environment jsdom
import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ApiError } from "../api";
import { usePage, useSave } from "./pageState";

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["setInterval", "clearInterval", "Date"] });
});
afterEach(() => {
  vi.useRealTimers();
});

describe("useSave", () => {
  it("hands the result on, and clears the old error first", async () => {
    const { result } = renderHook(() => useSave());
    const done = vi.fn();
    await act(async () => {
      result.current.save(Promise.reject(new ApiError("unknown", "nope")));
      await Promise.resolve();
    });
    expect(result.current.error).toBe("nope");
    await act(async () => {
      result.current.save(Promise.resolve(7), done);
      await Promise.resolve();
    });
    expect(result.current.error).toBeNull();
    expect(done).toHaveBeenCalledWith(7);
  });

  it("does not call onDone when the change failed", async () => {
    const { result } = renderHook(() => useSave());
    const done = vi.fn();
    await act(async () => {
      result.current.save(Promise.reject(new Error("disk")), done);
      await Promise.resolve();
    });
    expect(done).not.toHaveBeenCalled();
    expect(result.current.error).toBe("disk");
  });
});

describe("usePage", () => {
  it("loads, and shows why a load failed", async () => {
    const load = vi
      .fn<() => Promise<number>>()
      .mockRejectedValueOnce(new Error("busy"))
      .mockResolvedValue(3);
    const { result } = renderHook(() => usePage(load));
    await act(() => Promise.resolve());
    expect(result.current.error).toBe("busy");
    expect(result.current.value).toBeNull();
    act(() => {
      result.current.reload();
    });
    await act(() => Promise.resolve());
    expect(result.current.value).toBe(3);
    expect(result.current.error).toBeNull();
  });

  it("loads again every refreshMs and notes when", async () => {
    vi.setSystemTime(1000);
    const load = vi.fn(() => Promise.resolve("x"));
    const { result } = renderHook(() => usePage(load, { refreshMs: 2000 }));
    await act(() => Promise.resolve());
    expect(result.current.loadedAt).toBe(1000);
    await act(async () => {
      await vi.advanceTimersByTimeAsync(2000);
    });
    expect(load).toHaveBeenCalledTimes(2);
    expect(result.current.loadedAt).toBe(3000);
  });

  it("loads again when what it depends on changes", async () => {
    const load = vi.fn(() => Promise.resolve(1));
    const { rerender } = renderHook(
      ({ on }) => usePage(load, { reloadOn: on }),
      { initialProps: { on: "a" } },
    );
    await act(() => Promise.resolve());
    rerender({ on: "b" });
    await act(() => Promise.resolve());
    expect(load).toHaveBeenCalledTimes(2);
  });

  it("drops an answer that came after the page was left", async () => {
    let answer: (v: number) => void = () => undefined;
    const load = () =>
      new Promise<number>((resolve) => {
        answer = resolve;
      });
    const { result, unmount } = renderHook(() => usePage(load));
    unmount();
    answer(5);
    await Promise.resolve();
    expect(result.current.value).toBeNull();
  });
});
