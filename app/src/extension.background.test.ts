// The extension's service worker (`background.js`) against a fake `chrome`:
// what it sends without a tab or focus event (SPEC §3.3, task 5.6.1).
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { FOCUS_CHECK_MS } from "../../browser-extension/report.js";
import { VIDEO_PING } from "../../browser-extension/videoPages.js";

/** A glob, so that tsc does not check it with the app's types. */
const worker = import.meta.glob("../../browser-extension/background.js");

interface FakeTab {
  id: number;
  windowId: number;
  url: string;
  title: string;
  audible: boolean;
  active?: boolean;
}

type Handler = (...args: unknown[]) => unknown;

function fakeEvent() {
  const handlers: Handler[] = [];
  return {
    addListener: (h: Handler) => handlers.push(h),
    fire: (...args: unknown[]) => {
      for (const h of handlers) h(...args);
    },
  };
}

async function start(tabs: FakeTab[]) {
  const sent: { t: string; tabs?: { tab_id: number; video: boolean }[] }[] = [];
  const port = {
    onMessage: fakeEvent(),
    onDisconnect: fakeEvent(),
    postMessage: (m: (typeof sent)[number]) => sent.push(m),
  };
  const events = {
    onActivated: fakeEvent(),
    onUpdated: fakeEvent(),
    onRemoved: fakeEvent(),
    onMessage: fakeEvent(),
  };
  /** Tabs in which a working `video.js` answers. */
  const answering = new Set<number>();
  const executeScript = vi.fn<
    (o: { target: { tabId: number } }) => Promise<unknown[]>
  >(() => Promise.resolve([]));
  vi.stubGlobal("chrome", {
    runtime: {
      connectNative: () => port,
      getManifest: () => ({ version: "1" }),
      sendMessage: () => Promise.resolve(),
      onConnect: fakeEvent(),
      onMessage: events.onMessage,
    },
    extension: { isAllowedIncognitoAccess: () => Promise.resolve(false) },
    windows: {
      WINDOW_ID_NONE: -1,
      // Another app is in front the whole time.
      getLastFocused: () => Promise.resolve({ id: 1, focused: false }),
      onFocusChanged: fakeEvent(),
    },
    tabs: {
      query: (q: { audible?: boolean }) =>
        Promise.resolve(
          q.audible === true ? tabs.filter((t) => t.audible) : [...tabs],
        ),
      get: (id: number) => {
        const tab = tabs.find((t) => t.id === id);
        return tab ? Promise.resolve(tab) : Promise.reject(new Error("gone"));
      },
      sendMessage: (id: number, m: unknown) => {
        expect(m).toEqual({ t: VIDEO_PING });
        return answering.has(id)
          ? Promise.resolve(true)
          : Promise.reject(new Error("Receiving end does not exist."));
      },
      onActivated: events.onActivated,
      onUpdated: events.onUpdated,
      onRemoved: events.onRemoved,
    },
    scripting: { executeScript },
  });
  vi.resetModules();
  await Promise.all(Object.values(worker).map((load) => load()));
  await vi.advanceTimersByTimeAsync(0);
  port.onMessage.fire({ t: "resync" });
  await vi.advanceTimersByTimeAsync(0);
  /** The `audible` messages since the last call: tab ids, `v` = video. */
  const audible = async () => {
    await vi.advanceTimersByTimeAsync(0);
    const out = sent
      .splice(0)
      .filter((m) => m.t === "audible")
      .map((m) =>
        (m.tabs ?? []).map((t) => `${String(t.tab_id)}${t.video ? "v" : ""}`),
      );
    return out;
  };
  return { port, events, audible, answering, executeScript };
}

const song = (audible: boolean): FakeTab => ({
  id: 7,
  windowId: 1,
  url: "https://music.youtube.com/",
  title: "Song",
  audible,
});

describe("background.js", () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });
  afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  it("sends the playing tabs on a resync, also when nothing changed", async () => {
    const b = await start([song(true)]);
    expect(await b.audible()).toContainEqual(["7"]);
    b.port.onMessage.fire({ t: "resync" });
    expect(await b.audible()).toEqual([["7"]]);
  });

  it("sends a tab that starts or stops playing without a tab switch", async () => {
    const tabs = [song(false)];
    const b = await start(tabs);
    await b.audible();
    tabs[0] = song(true);
    b.events.onUpdated.fire(7, { audible: true }, tabs[0]);
    expect(await b.audible()).toEqual([["7"]]);
    tabs[0] = song(false);
    b.events.onUpdated.fire(7, { audible: false }, tabs[0]);
    expect(await b.audible()).toEqual([[]]);
  });

  it("finds a change whose event was missed, and sends it once", async () => {
    const tabs = [song(false)];
    const b = await start(tabs);
    await b.audible();
    tabs[0] = song(true);
    await vi.advanceTimersByTimeAsync(FOCUS_CHECK_MS);
    expect(await b.audible()).toEqual([["7"]]);
    await vi.advanceTimersByTimeAsync(FOCUS_CHECK_MS * 3);
    expect(await b.audible()).toEqual([]);
  });

  it("marks the tab whose video can be seen", async () => {
    const b = await start([song(true), { ...song(false), id: 8 }]);
    await b.audible();
    const report = (id: number, playing: boolean) => {
      const sender = { tab: { id }, frameId: 0 };
      b.events.onMessage.fire({ t: "video", playing }, sender, vi.fn());
    };
    report(7, true);
    expect(await b.audible()).toEqual([["7v"]]);
    report(8, true); // silent, but it can be seen
    expect(await b.audible()).toEqual([["7v", "8v"]]);
    report(7, false);
    expect(await b.audible()).toEqual([["7", "8v"]]);
  });

  it("runs video.js in a tab without a working copy", async () => {
    const tabs = [song(true)];
    const b = await start(tabs);
    const injected = () =>
      b.executeScript.mock.calls.splice(0).map(([a]) => a.target.tabId);
    expect(injected()).toEqual([7]); // every open page, at the start
    b.events.onActivated.fire({ tabId: 7 });
    await vi.advanceTimersByTimeAsync(0);
    expect(injected()).toEqual([7]);
    b.events.onUpdated.fire(7, { audible: true }, tabs[0]);
    await vi.advanceTimersByTimeAsync(0);
    expect(injected()).toEqual([7]);
    b.answering.add(7);
    b.events.onActivated.fire({ tabId: 7 });
    await vi.advanceTimersByTimeAsync(0);
    expect(injected()).toEqual([]);
  });
});
