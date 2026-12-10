import { describe, expect, it } from "vitest";
import { statusView } from "./status";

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
      label: "Paused · 12 min left",
      tone: "paused",
      action: "resume",
    });
    expect(statusView(paused, false, T + 12 * 60_000 - 1000).label).toBe(
      "Paused · 1 min left",
    );
    expect(statusView(paused, false, T + 13 * 60_000).label).toBe(
      "Paused · 1 min left",
    );
    const hour = { paused: true, paused_until_ms: T + 60 * 60_000 };
    expect(statusView(hour, false, T).label).toBe("Paused · 1 h 0 min left");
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
