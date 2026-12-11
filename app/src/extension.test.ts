// The browser extension's pure helpers (SPEC §7.3, task 4.4).
import { describe, expect, it } from "vitest";
import {
  BACKOFF_MAX_MS,
  BACKOFF_MIN_MS,
  APP_STALE_MS,
  audibleMessage,
  detectBrowser,
  formatDuration,
  popupView,
  focusNoneMessage,
  focusReport,
  reportKey,
  getStatusMessage,
  helloMessage,
  incognitoMessage,
  onFocusAction,
  isRelevantChange,
  keepaliveMessage,
  nextBackoff,
  tabMessage,
} from "../../browser-extension/lib.js";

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

  it("lists audible tabs with ids only", () => {
    const msg = audibleMessage([
      { id: 1, windowId: 2, url: "https://a.example/", title: "A" },
      { windowId: 2 },
      { id: 4, windowId: 5, url: "https://secret.example/", incognito: true },
    ]);
    expect(msg.tabs).toEqual([
      { window_id: 2, tab_id: 1, url: "https://a.example/", title: "A" },
    ]);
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
    expect(onFocusAction(NONE, NONE, true)).toBe("nothing");
    expect(onFocusAction(NONE, NONE, false)).toBe("focus_none");
    expect(onFocusAction(7, NONE, true)).toBe("tab");
    expect(onFocusAction(7, NONE, false)).toBe("tab");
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
