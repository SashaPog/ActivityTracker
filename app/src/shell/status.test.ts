import { describe, expect, it } from "vitest";
import { MORE_PAUSES, QUICK_PAUSE_MINUTES, statusView } from "./status";

const T = 1_765_000_000_000;

describe("statusView", () => {
  it("shows tracking or AFK with a pause button", () => {
    const running = { paused: false, paused_until_ms: null };
    expect(statusView(running, false, T)).toEqual({
      label: "Tracking",
      tone: "tracking",
      action: "pause",
    });
    expect(statusView(running, true, T)).toEqual({
      label: "AFK",
      tone: "afk",
      action: "pause",
    });
  });

  it("shows the minutes left of a timed pause, rounded up", () => {
    const paused = { paused: true, paused_until_ms: T + 12 * 60_000 };
    expect(statusView(paused, false, T)).toEqual({
      label: "Paused · 12\u00a0min left",
      tone: "paused",
      action: "resume",
    });
    expect(statusView(paused, false, T + 12 * 60_000 - 1000).label).toBe(
      "Paused · 1\u00a0min left",
    );
    expect(statusView(paused, false, T + 13 * 60_000).label).toBe(
      "Paused · 1\u00a0min left",
    );
    const hour = { paused: true, paused_until_ms: T + 60 * 60_000 };
    expect(statusView(hour, false, T).label).toBe(
      "Paused · 1\u00a0h 0\u00a0min left",
    );
  });

  it("shows a pause until resumed, even while AFK", () => {
    expect(
      statusView({ paused: true, paused_until_ms: null }, true, T),
    ).toEqual({
      label: "Paused until resumed",
      tone: "paused",
      action: "resume",
    });
  });
});

describe("pause lengths", () => {
  it("offers the tray's lengths: 15 min on the button, the rest in the menu", () => {
    expect(QUICK_PAUSE_MINUTES).toBe(15);
    expect(MORE_PAUSES.map((p) => p.minutes)).toEqual([30, 60, null]);
  });
});
