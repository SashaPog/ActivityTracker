// The service worker's connection to the app: when it connects again and how
// long it waits (SPEC §7.3).
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { OFF_RETRY_MS } from "../../browser-extension/switch.js";

/** A glob, so that tsc does not check it with the app's types. */
const worker = import.meta.glob("../../browser-extension/background.js");

function fakeEvent() {
  const handlers: ((...args: unknown[]) => unknown)[] = [];
  return {
    addListener: (h: (...args: unknown[]) => unknown) => handlers.push(h),
    fire: (...args: unknown[]) => {
      for (const h of handlers) h(...args);
    },
  };
}

function fakePort() {
  return {
    onMessage: fakeEvent(),
    onDisconnect: fakeEvent(),
    postMessage: vi.fn(),
    disconnect: vi.fn(),
  };
}

async function start(failures = 0) {
  const ports: ReturnType<typeof fakePort>[] = [];
  let calls = 0;
  vi.stubGlobal("chrome", {
    runtime: {
      connectNative: () => {
        calls += 1;
        if (calls <= failures) throw new Error("no host");
        const port = fakePort();
        ports.push(port);
        return port;
      },
      getManifest: () => ({ version: "1" }),
      sendMessage: () => Promise.resolve(),
      onConnect: fakeEvent(),
      onMessage: fakeEvent(),
    },
    extension: { isAllowedIncognitoAccess: () => Promise.resolve(false) },
    windows: {
      WINDOW_ID_NONE: -1,
      getLastFocused: () => Promise.resolve({ id: 1, focused: false }),
      onFocusChanged: fakeEvent(),
    },
    tabs: {
      query: () => Promise.resolve([]),
      onActivated: fakeEvent(),
      onUpdated: fakeEvent(),
      onRemoved: fakeEvent(),
    },
    scripting: { executeScript: () => Promise.resolve([]) },
  });
  vi.resetModules();
  await Promise.all(Object.values(worker).map((load) => load()));
  await vi.advanceTimersByTimeAsync(0);
  const drop = () => {
    ports[ports.length - 1].onDisconnect.fire();
  };
  return { ports, drop, calls: () => calls };
}

/** Waits just short of `ms`, then the rest; says how many connects each saw. */
async function around(b: { calls: () => number }, ms: number) {
  await vi.advanceTimersByTimeAsync(ms - 1);
  const before = b.calls();
  await vi.advanceTimersByTimeAsync(1);
  return [before, b.calls()];
}

describe("background.js connection", () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });
  afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  it("waits twice as long after each lost connection", async () => {
    const b = await start();
    b.drop();
    expect(await around(b, 1000)).toEqual([1, 2]);
    b.drop();
    expect(await around(b, 2000)).toEqual([2, 3]);
    b.drop();
    expect(await around(b, 4000)).toEqual([3, 4]);
  });

  it("starts from a second again once the app has answered", async () => {
    const b = await start();
    b.drop();
    await vi.advanceTimersByTimeAsync(1000);
    b.ports[1].onMessage.fire({ t: "hello_ack" });
    b.drop();
    expect(await around(b, 1000)).toEqual([2, 3]);
  });

  it("tries again when the helper can't be started", async () => {
    const b = await start(1);
    expect(b.ports).toHaveLength(0);
    expect(await around(b, 1000)).toEqual([1, 2]);
    expect(b.ports).toHaveLength(1);
  });

  it("lets go of the host on bye and looks again at its own pace", async () => {
    const b = await start();
    b.ports[0].onMessage.fire({ t: "bye" });
    expect(b.ports[0].disconnect).toHaveBeenCalled();
    expect(await around(b, OFF_RETRY_MS)).toEqual([1, 2]);
  });
});
