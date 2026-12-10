// The browser extension's pure helpers (SPEC §7.3, task 4.4).
import { describe, expect, it } from "vitest";
import {
  BACKOFF_MAX_MS,
  BACKOFF_MIN_MS,
  audibleMessage,
  detectBrowser,
  focusNoneMessage,
  helloMessage,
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
    expect(focusNoneMessage(5)).toEqual({ t: "focus_none", v: 1, ts: 5 });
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
  });

  it("lists audible tabs with ids only", () => {
    const msg = audibleMessage([
      { id: 1, windowId: 2, url: "https://a.example/", title: "A" },
      { windowId: 2 },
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
