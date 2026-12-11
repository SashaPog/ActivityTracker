import { describe, expect, it } from "vitest";
import { blockBars, formatClock, hotkeyFromEvent, stateBar } from "./view";

describe("formatClock", () => {
  it("shows m:ss, and h:mm:ss from the first hour on (task 4.10.5)", () => {
    expect(formatClock(0)).toBe("0:00");
    expect(formatClock(22_400)).toBe("0:22");
    expect(formatClock((12 * 60 + 5) * 1000)).toBe("12:05");
    expect(formatClock(41 * 60_000 + 10_999)).toBe("41:10");
    expect(formatClock(3_599_999)).toBe("59:59");
    expect(formatClock(3_600_000)).toBe("1:00:00");
    expect(formatClock((62 * 60 + 33) * 1000)).toBe("1:02:33");
    expect(formatClock(25 * 3_600_000)).toBe("25:00:00");
    expect(formatClock(-5)).toBe("0:00");
  });
});

describe("stateBar", () => {
  it("gives shares of the parts with time", () => {
    expect(
      stateBar({ active_ms: 720, passive_ms: 170, afk_ms: 110, pending_ms: 0 }),
    ).toEqual([
      { className: "active", pct: 72 },
      { className: "passive", pct: 17 },
      { className: "afk", pct: 11 },
    ]);
    expect(
      stateBar({ active_ms: 0, passive_ms: 0, afk_ms: 0, pending_ms: 0 }),
    ).toEqual([]);
  });
});

describe("blockBars", () => {
  it("scales to the largest and keeps items that are off", () => {
    expect(blockBars([72, 160, null, 0])).toEqual([45, 100, null, 0]);
    expect(blockBars([0, null])).toEqual([0, null]);
  });
});

describe("hotkeyFromEvent", () => {
  const ev = (code: string, mods: Partial<Record<string, boolean>> = {}) => ({
    ctrlKey: false,
    altKey: false,
    shiftKey: false,
    metaKey: false,
    code,
    ...mods,
  });

  it("builds the canonical form", () => {
    expect(hotkeyFromEvent(ev("KeyO", { ctrlKey: true, shiftKey: true }))).toBe(
      "Ctrl+Shift+O",
    );
    expect(hotkeyFromEvent(ev("Digit5", { metaKey: true, altKey: true }))).toBe(
      "Alt+Win+5",
    );
    expect(hotkeyFromEvent(ev("F12", { ctrlKey: true }))).toBe("Ctrl+F12");
  });

  it("waits for a real key and needs Ctrl, Alt or Win", () => {
    expect(hotkeyFromEvent(ev("ControlLeft", { ctrlKey: true }))).toBeNull();
    expect(hotkeyFromEvent(ev("KeyO", { shiftKey: true }))).toBeNull();
    expect(hotkeyFromEvent(ev("Space", { ctrlKey: true }))).toBeNull();
    expect(hotkeyFromEvent(ev("F25", { ctrlKey: true }))).toBeNull();
  });
});
