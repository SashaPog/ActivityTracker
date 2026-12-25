import { describe, expect, it, vi } from "vitest";
import type { Live } from "../api";
import { createLiveStore } from "./liveStore";

const live = (settled: number): Live => ({
  settled_ms: settled,
  now_ms: settled,
  days: [],
  now: null,
  trouble: null,
});

describe("the live store", () => {
  it("starts empty and tells its listeners about an event", () => {
    const store = createLiveStore(() => 0);
    const listener = vi.fn();
    store.subscribe(listener);
    expect(store.get()).toEqual({ live: null, polls: 0 });
    store.receive(live(5));
    expect(store.get().live?.settled_ms).toBe(5);
    expect(listener).toHaveBeenCalledTimes(1);
  });

  it("stops telling a listener that left", () => {
    const store = createLiveStore(() => 0);
    const listener = vi.fn();
    store.subscribe(listener)();
    store.receive(live(5));
    expect(listener).not.toHaveBeenCalled();
  });

  it("forgets a snapshot nothing renewed for 5 s, and only then", () => {
    let t = 1000;
    const store = createLiveStore(() => t);
    store.receive(live(1));
    t += 5000;
    store.expire();
    expect(store.get().live).not.toBeNull();
    t += 1;
    store.expire();
    expect(store.get().live).toBeNull();
  });

  it("polls only while no events come", () => {
    let t = 1000;
    const store = createLiveStore(() => t);
    store.poll();
    expect(store.get().polls).toBe(1);
    store.receive(live(1));
    t += 3000;
    store.poll();
    expect(store.get().polls).toBe(1);
    t += 3000;
    store.poll();
    expect(store.get().polls).toBe(2);
  });
});
