import { describe, expect, it } from "vitest";
import type { Stretch } from "../api";
import { NOTE_PX, noteTops, railLayout, stretchName } from "./rail";

const HOUR = 3_600_000;

const stretch = (from: number, to: number, ...names: string[]): Stretch => ({
  start_ms: from * HOUR,
  end_ms: to * HOUR,
  items: names.map((name, i) => ({
    id: `app:${String(i)}`,
    key: { type: "app", id: i },
    name,
    used_ms: HOUR,
  })),
});

describe("noteTops", () => {
  it("moves a note down below the one before it", () => {
    expect(noteTops([0, 10, 200], 400)).toEqual([0, NOTE_PX, 200]);
  });

  it("moves notes up where there is no room at the end", () => {
    const tops = noteTops([300, 320], 360);
    expect(tops).toEqual([360 - 2 * NOTE_PX, 360 - NOTE_PX]);
  });
});

describe("stretchName", () => {
  it("names two, or one where two don't fit", () => {
    expect(stretchName(stretch(0, 1, "Editor", "Chat", "Mail"))).toBe(
      "Editor, Chat",
    );
    expect(
      stretchName(stretch(0, 1, "Visual Studio Code", "Telegram Desktop")),
    ).toBe("Visual Studio Code");
  });
});

describe("notes", () => {
  it("go to the longest stretches that fit, in the order of the day", () => {
    const range = { from_ms: 0, to_ms: 20 * HOUR };
    // Seven stretches, the earlier ones shorter; five fit in 240 px.
    const stretches = [1, 2, 3, 4, 5, 6, 7].map((i) =>
      stretch(2 * i, 2 * i + i / 10, `App ${String(i)}`),
    );
    const l = railLayout({
      strip: { day: "2026-12-09", range, bars: [] },
      rail: { range, stretches, background: [] },
      room: 240,
      nowMs: null,
    });
    expect(l.height).toBe(240);
    expect(l.notes.map((n) => n.name)).toEqual(
      [3, 4, 5, 6, 7].map((i) => `App ${String(i)}`),
    );
  });
});

describe("railLayout", () => {
  const layout = (nowMs: number | null, room = 500) =>
    railLayout({
      strip: {
        day: "2026-12-09",
        range: { from_ms: 0, to_ms: 10 * HOUR },
        bars: [
          { start_ms: 0, end_ms: 5 * HOUR, state: "active" },
          { start_ms: 5 * HOUR, end_ms: 10 * HOUR, state: "away" },
        ],
      },
      rail: {
        range: { from_ms: 0, to_ms: 10 * HOUR },
        stretches: [stretch(0, 5, "Editor")],
        background: [{ start_ms: 0, end_ms: HOUR, watched: false }],
      },
      room,
      nowMs,
    });

  it("places time from top to bottom and leaves away empty", () => {
    const l = layout(null);
    expect(l.height).toBe(500);
    expect(l.states).toEqual([{ top: 0, height: 250, state: "active" }]);
    expect(l.background).toEqual([{ top: 0, height: 50, watched: false }]);
    expect(l.notes[0]?.duration).toBe("5\u00a0h 0\u00a0min");
    expect(l.nowTop).toBeNull();
  });

  it("keeps its least and most height, and marks now", () => {
    expect(layout(null, 10).height).toBe(240);
    expect(layout(null, 5000).height).toBe(900);
    expect(layout(5 * HOUR).nowTop).toBe(250);
  });
});
