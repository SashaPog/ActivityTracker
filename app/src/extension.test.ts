// The browser extension's pure helpers (SPEC §7.3, task 4.4) and its video
// content script (§4.2.1, task 5.4).
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  APP_STALE_MS,
  formatDuration,
  hostOf,
  popupView,
  siteName,
} from "../../browser-extension/popupModel.js";
import {
  BACKOFF_MAX_MS,
  BACKOFF_MIN_MS,
  detectBrowser,
  focusNoneMessage,
  getStatusMessage,
  getAliasesMessage,
  popupRequest,
  quickAddMessage,
  helloMessage,
  incognitoMessage,
  keepaliveMessage,
  nextBackoff,
  videoMessage,
} from "../../browser-extension/protocol.js";
import {
  audibleMessage,
  changesAudible,
  focusReport,
  reportKey,
  focusChangeCounts,
  isRelevantChange,
  tabMessage,
} from "../../browser-extension/report.js";
import {
  tabsToInject,
  VIDEO_PING,
  VIDEO_STALE_MS,
  VideoPages,
} from "../../browser-extension/videoPages.js";
import manifestText from "../../browser-extension/manifest.json?raw";
import videoScript from "../../browser-extension/video.js?raw";

const brands = (...names: string[]) => names.map((brand) => ({ brand }));

describe("detectBrowser", () => {
  it("names each Chromium browser", () => {
    expect(detectBrowser(brands("Google Chrome", "Chromium"), false)).toBe(
      "chrome",
    );
    expect(detectBrowser(brands("Microsoft Edge", "Chromium"), false)).toBe(
      "edge",
    );
    expect(detectBrowser(brands("Chromium"), true)).toBe("brave");
    expect(detectBrowser(brands("Brave", "Chromium"), false)).toBe("brave");
    expect(detectBrowser(brands("Opera GX", "Chromium"), false)).toBe("opera");
    expect(detectBrowser(brands("Chromium"), false)).toBe("chromium");
    expect(detectBrowser(undefined, false)).toBe("chromium");
  });
});

describe("messages", () => {
  it("carry t and v: 1", () => {
    expect(helloMessage("chrome", "0.4.0")).toEqual({
      t: "hello",
      v: 1,
      browser: "chrome",
      ext_version: "0.4.0",
    });
    expect(helloMessage("chrome", "0.4.1", false)).toEqual({
      t: "hello",
      v: 1,
      browser: "chrome",
      ext_version: "0.4.1",
      incognito_allowed: false,
    });
    expect(focusNoneMessage(5)).toEqual({ t: "focus_none", v: 1, ts: 5 });
    expect(incognitoMessage(7)).toEqual({ t: "incognito", v: 1, ts: 7 });
    expect(keepaliveMessage(6)).toEqual({ t: "keepalive", v: 1, ts: 6 });
  });

  it("builds a tab message with defaults", () => {
    expect(tabMessage({ id: 3, windowId: 1 }, 9)).toEqual({
      t: "tab",
      v: 1,
      ts: 9,
      window_id: 1,
      tab_id: 3,
      url: "",
      title: "",
      audible: false,
    });
    expect(tabMessage({ windowId: 1 }, 9)).toBeNull();
    // Task 4.12: an incognito tab never becomes a tab message.
    expect(tabMessage({ id: 3, windowId: 1, incognito: true }, 9)).toBeNull();
  });

  it("lists the tabs that play, with sound or a visible video", () => {
    const tab = (id: number) => ({
      id,
      windowId: 2,
      url: `https://${String(id)}.example/`,
      title: "A",
    });
    const msg = audibleMessage(
      [
        { ...tab(1), audible: true },
        { ...tab(3), audible: true, incognito: true },
        { ...tab(4), audible: true, mutedInfo: { muted: true } },
        { ...tab(5), audible: true, mutedInfo: { muted: true } },
        { ...tab(6), audible: true },
        { windowId: 2, audible: true },
        tab(7),
      ],
      new Set([3, 5, 6]),
    );
    expect(msg.tabs.map((t) => [t.tab_id, t.audible, t.video])).toEqual([
      [1, true, false],
      [5, false, true],
      [6, true, true],
    ]);
    expect(msg.tabs[0]).toEqual({
      window_id: 2,
      tab_id: 1,
      url: "https://1.example/",
      title: "A",
      audible: true,
      video: false,
    });
  });

  it("sends the playing tabs again when one plays the next page", () => {
    const none = new Set<number>();
    expect(changesAudible({ audible: true }, {}, none)).toBe(true);
    expect(changesAudible({ mutedInfo: {} }, {}, none)).toBe(true);
    const next = { title: "Next" };
    expect(changesAudible(next, { audible: true }, none)).toBe(true);
    expect(changesAudible(next, { id: 1 }, new Set([1]))).toBe(true);
    expect(changesAudible(next, { audible: false }, none)).toBe(false);
    expect(changesAudible({}, { audible: true }, none)).toBe(false);
  });

  it("cares about url, title and audible changes only", () => {
    expect(isRelevantChange({ title: "x" })).toBe(true);
    expect(isRelevantChange({ audible: false })).toBe(true);
    expect(isRelevantChange({})).toBe(false);
  });
});

describe("nextBackoff", () => {
  it("doubles up to the cap", () => {
    expect(nextBackoff(BACKOFF_MIN_MS)).toBe(2 * BACKOFF_MIN_MS);
    expect(nextBackoff(BACKOFF_MAX_MS)).toBe(BACKOFF_MAX_MS);
    expect(nextBackoff(0)).toBe(BACKOFF_MIN_MS);
  });
});

describe("popup (task 4.7)", () => {
  const T = 1_000_000;
  const MIN = 60_000;
  const reply = (status: Record<string, unknown> | null, seen = T) => ({
    connected: true,
    appSeenMs: seen,
    status,
  });

  it("formats durations like the app", () => {
    expect(formatDuration(45_000)).toBe("45 s");
    expect(formatDuration(46 * MIN)).toBe("46 min");
    expect(formatDuration(312 * MIN)).toBe("5 h 12 min");
    expect(formatDuration(120 * MIN)).toBe("2 h");
  });

  it("shows tracking with the site and today's used time", () => {
    const v = popupView(
      reply({
        t: "status",
        tracking: true,
        today_used_ms: 312 * MIN,
        site: { domain: "youtube.com", today_ms: 46 * MIN },
      }),
      T,
      T,
    );
    expect(v).toEqual({
      state: "tracking",
      site: { domain: "youtube.com", today: "46 min" },
      usedToday: "5 h 12 min",
    });
  });

  it("shows the pause with minutes left, rounded up", () => {
    const paused = (until: number | null) =>
      popupView(reply({ tracking: false, paused_until: until }), T, T);
    expect(paused(T + 11 * MIN + 1)).toEqual({
      state: "paused",
      title: "Paused · 12 min left",
    });
    expect(paused(null)).toEqual({
      state: "paused",
      title: "Paused until resumed",
    });
  });

  it("shows the app as not running without a fresh status", () => {
    expect(popupView(null, T, T).state).toBe("down");
    expect(popupView({ ...reply({}), connected: false }, T, T).state).toBe(
      "down",
    );
    expect(popupView(reply(null), T, T).state).toBe("down");
    // An old status is fine right after opening, not after the grace time.
    const old = reply({ tracking: true }, T - 60_000);
    expect(popupView(old, T, T).state).toBe("tracking");
    expect(popupView(old, T + APP_STALE_MS + 1, T).state).toBe("down");
  });
});

describe("popup focus (task 4.7.1)", () => {
  const NONE = -1;
  it("sends no focus_none while the popup is open", () => {
    expect(focusChangeCounts(NONE, NONE, true)).toBe(false);
    expect(focusChangeCounts(NONE, NONE, false)).toBe(true);
    expect(focusChangeCounts(7, NONE, true)).toBe(true);
    expect(focusChangeCounts(7, NONE, false)).toBe(true);
  });
  it("asks for the status of the popup's own tab", () => {
    expect(getStatusMessage("https://www.youtube.com/watch?v=x")).toEqual({
      t: "get_status",
      v: 1,
      url: "https://www.youtube.com/watch?v=x",
    });
    expect(getStatusMessage(undefined)).toEqual({ t: "get_status", v: 1 });
    expect(getStatusMessage("")).toEqual({ t: "get_status", v: 1 });
  });
});

describe("popup seconds (task 4.7.2)", () => {
  const T = 1_000_000;
  const reply = (show_seconds: boolean) => ({
    connected: true,
    appSeenMs: T,
    status: {
      tracking: true,
      today_used_ms: 3_725_000,
      site: { domain: "youtube.com", today_ms: 425_000 },
      show_seconds,
    },
  });
  it("formats with and without seconds", () => {
    expect(formatDuration(425_000, true)).toBe("7 min 5 s");
    expect(formatDuration(7_200_000, true)).toBe("2 h 0 min 0 s");
    expect(formatDuration(7_200_000)).toBe("2 h");
    expect(formatDuration(45_000, true)).toBe("45 s");
  });
  it("the popup follows the app's setting", () => {
    expect(popupView(reply(true), T, T)).toEqual({
      state: "tracking",
      site: { domain: "youtube.com", today: "7 min 5 s" },
      usedToday: "1 h 2 min 5 s",
    });
    expect(popupView(reply(false), T, T)).toEqual({
      state: "tracking",
      site: { domain: "youtube.com", today: "7 min" },
      usedToday: "1 h 2 min",
    });
  });
});

describe("incognito (task 4.12)", () => {
  const tab = {
    id: 3,
    windowId: 1,
    url: "https://secret.example/",
    title: "S",
  };
  it("a focused incognito window sends no URL or title", () => {
    for (const popupOpen of [false, true]) {
      expect(
        focusReport(
          { id: 1, type: "normal", focused: true, incognito: true },
          { ...tab, incognito: true },
          popupOpen,
          5,
        ),
      ).toEqual(incognitoMessage(5));
    }
    // An unfocused incognito window is not ours to report.
    expect(
      focusReport(
        { id: 1, type: "normal", focused: false, incognito: true },
        null,
        false,
        5,
      ),
    ).toEqual(focusNoneMessage(5));
    // DevTools of an incognito tab is incognito too.
    expect(
      focusReport(
        { id: 2, type: "devtools", focused: true, incognito: true },
        null,
        false,
        5,
      ),
    ).toEqual(incognitoMessage(5));
  });
});

describe("focus report (task 4.6.2)", () => {
  const T = 5;
  const tab = {
    id: 3,
    windowId: 1,
    url: "chrome://extensions/",
    title: "Extensions",
  };
  it("focus_none only when no window is focused and no popup is open", () => {
    expect(
      focusReport({ id: 1, type: "normal", focused: false }, tab, false, T),
    ).toEqual(focusNoneMessage(T));
    expect(focusReport(null, null, false, T)).toEqual(focusNoneMessage(T));
    // The popup has the focus: still its tab.
    expect(
      focusReport({ id: 1, type: "normal", focused: false }, tab, true, T)?.t,
    ).toBe("tab");
    // A browser page is a normal tab.
    expect(
      focusReport({ id: 1, type: "normal", focused: true }, tab, false, T),
    ).toMatchObject({
      t: "tab",
      url: "chrome://extensions/",
    });
  });
  it("DevTools is a browser page, never private", () => {
    expect(
      focusReport({ id: 9, type: "devtools", focused: true }, null, false, T),
    ).toMatchObject({
      t: "tab",
      window_id: 9,
      url: "devtools://devtools",
      title: "DevTools",
    });
  });
  it("the periodic check sends only changes", () => {
    const a = focusReport(
      { id: 1, type: "normal", focused: true },
      tab,
      false,
      1,
    );
    const b = focusReport(
      { id: 1, type: "normal", focused: true },
      tab,
      false,
      2,
    );
    expect(reportKey(a)).toBe(reportKey(b));
    const c = focusReport(
      { id: 1, type: "normal", focused: true },
      { ...tab, title: "X" },
      false,
      3,
    );
    expect(reportKey(c)).not.toBe(reportKey(a));
    expect(reportKey(focusNoneMessage(1))).toBe("focus_none");
    expect(reportKey(null)).toBeNull();
  });
});

describe("VideoPages", () => {
  it("plays while any frame of any tab does", () => {
    const pages = new VideoPages();
    expect(pages.playing(0)).toBe(false);
    pages.report(1, 0, true, 0);
    pages.report(1, 5, true, 0);
    pages.report(2, 0, true, 0);
    pages.report(1, 0, false, 10);
    expect(pages.playing(10)).toBe(true);
    pages.removeTab(1);
    expect(pages.playing(10)).toBe(true);
    pages.report(2, 0, false, 20);
    expect(pages.playing(20)).toBe(false);
  });

  it("forgets a page that went silent", () => {
    const pages = new VideoPages();
    pages.report(1, 0, true, 0);
    expect(pages.playing(VIDEO_STALE_MS)).toBe(true);
    expect(pages.playing(VIDEO_STALE_MS + 1)).toBe(false);
  });

  it("tells the app yes or no, nothing else", () => {
    expect(videoMessage(true)).toEqual({ t: "video", v: 1, playing: true });
  });
});

describe("tabsToInject", () => {
  it("takes the loaded web pages only", () => {
    expect(
      tabsToInject([
        { id: 1, url: "https://www.youtube.com/watch?v=a" },
        { id: 2, url: "http://example.com/", discarded: false },
        { id: 3, url: "https://example.com/", discarded: true },
        { id: 4, url: "chrome://extensions/" },
        { id: 5 },
        { url: "https://example.com/" },
      ]),
    ).toEqual([1, 2]);
  });

  it("the manifest allows it on the pages of the content script", () => {
    const manifest = JSON.parse(manifestText) as {
      permissions: string[];
      host_permissions: string[];
      content_scripts: { matches: string[] }[];
    };
    expect(manifest.permissions).toContain("scripting");
    expect(manifest.host_permissions).toEqual(
      manifest.content_scripts[0]?.matches,
    );
  });
});

describe("video.js", () => {
  /**
   * A page with one muted 1280×720 video in a 1920×1000 viewport, just
   * enough of it for the content script.
   */
  function page(start: { paused?: boolean; frame?: boolean } = {}) {
    const size = { width: 1280, height: 720 };
    const video = {
      paused: start.paused ?? true,
      volume: 1,
      webkitAudioDecodedByteCount: 1000,
      getBoundingClientRect: () => size,
      ended: false,
      readyState: 4,
      HAVE_CURRENT_DATA: 2,
      muted: true,
    };
    const document = Object.assign(new EventTarget(), {
      visibilityState: "visible",
      querySelectorAll: () => [video],
    });
    const window = Object.assign(new EventTarget(), {
      innerWidth: start.frame === true ? 400 : 1920,
      innerHeight: start.frame === true ? 300 : 1000,
      outerWidth: 1920,
      outerHeight: 1080,
      top: {},
    });
    if (start.frame !== true) window.top = window;
    const scope = {};
    const sendMessage = vi.fn(() => Promise.resolve());
    type Listener = (m: unknown, s: unknown, r: (a: boolean) => void) => void;
    const listeners = new Set<Listener>();
    const onMessage = {
      addListener: (l: Listener) => listeners.add(l),
      removeListener: (l: Listener) => listeners.delete(l),
    };
    /** How many copies of the script answer the service worker. */
    const ping = () => {
      const reply = vi.fn();
      for (const l of listeners) l({ t: VIDEO_PING }, {}, reply);
      return reply.mock.calls.length;
    };
    const run = () => {
      // eslint-disable-next-line @typescript-eslint/no-implied-eval, @typescript-eslint/no-unsafe-call
      new Function("document", "window", "chrome", "globalThis", videoScript)(
        document,
        window,
        { runtime: { sendMessage, onMessage } },
        scope,
      );
    };
    run();
    const sent = () => {
      const calls = sendMessage.mock.calls as unknown as [
        { t: string; playing: boolean },
      ][];
      sendMessage.mockClear();
      return calls.map(([m]) => m.playing);
    };
    const fire = (type: string) => document.dispatchEvent(new Event(type));
    return {
      video,
      size,
      document,
      window,
      sendMessage,
      sent,
      fire,
      run,
      ping,
    };
  }

  beforeEach(() => {
    vi.useFakeTimers();
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  it("says nothing on a page where nothing plays", () => {
    const p = page();
    p.fire("loadeddata");
    p.fire("pause");
    p.fire("visibilitychange");
    vi.advanceTimersByTime(60_000);
    expect(p.sent()).toEqual([]);
  });

  it("reports a muted video, repeats it, and reports the pause", () => {
    const p = page();
    p.video.paused = false;
    p.fire("playing");
    expect(p.sent()).toEqual([true]);
    vi.advanceTimersByTime(10_000);
    expect(p.sent()).toEqual([true, true]);
    p.video.paused = true;
    p.fire("pause");
    expect(p.sent()).toEqual([false]);
    vi.advanceTimersByTime(60_000);
    expect(p.sent()).toEqual([]);
  });

  it("an ended or not yet loaded video does not play", () => {
    const p = page();
    Object.assign(p.video, { paused: false, readyState: 0 });
    p.fire("playing");
    expect(p.sent()).toEqual([]);
    p.video.readyState = 4;
    p.fire("loadeddata");
    expect(p.sent()).toEqual([true]);
    p.video.ended = true;
    p.fire("ended");
    expect(p.sent()).toEqual([false]);
  });

  it("stops when the page is hidden or left, and resumes", () => {
    const p = page();
    p.video.paused = false;
    p.fire("playing");
    p.document.visibilityState = "hidden";
    p.fire("visibilitychange");
    p.document.visibilityState = "visible";
    p.fire("visibilitychange");
    p.window.dispatchEvent(new Event("pagehide"));
    expect(p.sent()).toEqual([true, false, true, false]);
  });

  it("a video removed from the page is noticed at the next check", () => {
    const p = page();
    p.video.paused = false;
    p.fire("playing");
    p.document.querySelectorAll = () => [];
    vi.advanceTimersByTime(5_000);
    expect(p.sent()).toEqual([true, false]);
  });

  it("reports a video that already plays when it is injected", () => {
    expect(page({ paused: false }).sent()).toEqual([true]);
  });

  it("run twice, only the newer copy reports", () => {
    const p = page({ paused: false });
    p.run();
    expect(p.sent()).toEqual([true, true]);
    vi.advanceTimersByTime(10_000);
    expect(p.sent()).toEqual([true, true]);
    p.video.paused = true;
    p.fire("pause");
    expect(p.sent()).toEqual([false]);
  });

  it("answers the service worker once, with a fresh report", () => {
    const p = page({ paused: false });
    p.run();
    p.sent();
    expect(p.ping()).toBe(1);
    expect(p.sent()).toEqual([true]);
  });

  it("a small silent video does not count until it grows or has sound", () => {
    const p = page();
    Object.assign(p.size, { width: 640, height: 360 });
    p.video.paused = false;
    p.fire("playing");
    expect(p.sent()).toEqual([]);
    p.size.width = 1600; // 576,000 px, 30 % of the viewport
    vi.advanceTimersByTime(5_000);
    expect(p.sent()).toEqual([true]);
    p.size.width = 640;
    vi.advanceTimersByTime(5_000);
    expect(p.sent()).toEqual([false]);
    p.video.muted = false;
    p.fire("volumechange");
    expect(p.sent()).toEqual([true]);
    // No sound track: silent although not muted.
    p.video.webkitAudioDecodedByteCount = 0;
    vi.advanceTimersByTime(5_000);
    expect(p.sent()).toEqual([false]);
  });

  it("a large player counts on a big screen, a share in a small window", () => {
    const big = page();
    Object.assign(big.window, { innerWidth: 3840, innerHeight: 2000 });
    big.video.paused = false;
    big.fire("playing");
    expect(big.sent()).toEqual([true]);
    const small = page();
    Object.assign(small.window, { innerWidth: 800, innerHeight: 600 });
    Object.assign(small.size, { width: 640, height: 360 });
    small.video.paused = false;
    small.fire("playing");
    expect(small.sent()).toEqual([true]);
  });

  it("a small ad that fills its frame does not count", () => {
    const p = page({ frame: true });
    Object.assign(p.size, { width: 400, height: 300 });
    p.video.paused = false;
    p.fire("playing");
    expect(p.sent()).toEqual([]);
  });

  it("goes quiet once the extension was reloaded", () => {
    const p = page();
    p.sendMessage.mockImplementation(() => {
      throw new Error("Extension context invalidated.");
    });
    p.video.paused = false;
    p.fire("playing");
    vi.advanceTimersByTime(60_000);
    p.fire("playing");
    expect(p.sendMessage).toHaveBeenCalledTimes(1);
  });
});

describe("quick add (SPEC §6.6)", () => {
  it("hides the host of a web page only", () => {
    expect(hostOf("https://old.reddit.com/r/rust?x=1")).toBe("old.reddit.com");
    expect(hostOf("chrome://extensions")).toBeNull();
    expect(hostOf(undefined)).toBeNull();
  });

  it("names the whole site", () => {
    expect(siteName("old.reddit.com", "reddit.com")).toBe("reddit.com");
    expect(siteName("www.example.org", null)).toBe("example.org");
    expect(siteName("evilreddit.com", "reddit.com")).toBe("evilreddit.com");
  });

  it("asks the app in its protocol", () => {
    expect(getAliasesMessage()).toEqual({ t: "get_aliases", v: 1 });
    expect(quickAddMessage(2, "reddit.com", "ignore")).toEqual({
      t: "quick_add",
      v: 1,
      req_id: 2,
      host: "reddit.com",
      level: "ignore",
      apply_past: false,
    });
    const choice = { aliasName: "Reading", applyPast: true };
    expect(quickAddMessage(3, "a.com", "alias", choice)).toMatchObject({
      alias_name: "Reading",
      apply_past: true,
    });
  });

  it("passes on only what the popup may ask", () => {
    expect(popupRequest({ t: "get_aliases" })).toEqual(getAliasesMessage());
    const ask = { t: "quick_add", req_id: 1, host: "a.com", level: "alias" };
    expect(popupRequest({ ...ask, alias_name: "B" })).toEqual(
      quickAddMessage(1, "a.com", "alias", { aliasName: "B" }),
    );
    expect(popupRequest({ ...ask, host: 5 })).toBeNull();
    expect(popupRequest({ t: "get_status" })).toBeNull();
    expect(popupRequest(null)).toBeNull();
  });

  it("says that private mode is on", () => {
    const status = { t: "status", tracking: true, private_mode: true };
    const reply = { connected: true, appSeenMs: 0, status };
    expect(popupView(reply, 0, 0)).toEqual({ state: "private" });
  });
});
