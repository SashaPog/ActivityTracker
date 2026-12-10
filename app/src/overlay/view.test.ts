import { describe, expect, it } from "vitest";
import type { OverlayPayload } from "../api/overlay";
import { hotkeyFromEvent, overlayRows } from "./view";

const nb = (s: string) => s.replace(/(\d) /g, "$1 ");

function payload(p: Partial<OverlayPayload> = {}): OverlayPayload {
  return {
    opacity: 85,
    move_mode: false,
    anchor: "top",
    app: { label: { type: "app", name: "VS Code" }, on_ms: 65_000 },
    today: { used_ms: 3_600_000, active_ms: 1_800_000, afk_ms: 5_000 },
    game: null,
    ...p,
  };
}

describe("overlayRows", () => {
  it("shows the app with its time and today's totals", () => {
    const rows = overlayRows(payload());
    expect(rows.map((r) => [r.label, r.value])).toEqual([
      ["VS Code", nb("1 min 5 s")],
      ["Used today", nb("1 h 0 min 0 s")],
      ["Active today", nb("30 min 0 s")],
      ["AFK today", nb("5 s")],
    ]);
  });

  it("adds the game rows only with a game in front", () => {
    const rows = overlayRows(
      payload({ game: { name: "Space Game", played_ms: 120_000, afk_ms: 0 } }),
    );
    expect(rows.slice(4).map((r) => [r.kind, r.label, r.value])).toEqual([
      ["heading", "Space Game", null],
      ["stat", "Played today", nb("2 min 0 s")],
      ["stat", "AFK in game", nb("0 s")],
    ]);
  });

  it("names private, desktop and away without leaking, and leaves out items turned off", () => {
    const priv = overlayRows(
      payload({
        app: { label: { type: "private" }, on_ms: 1000 },
        today: { used_ms: null, active_ms: 0, afk_ms: null },
      }),
    );
    expect(priv.map((r) => r.label)).toEqual(["Private time", "Active today"]);
    const away = overlayRows(
      payload({
        app: { label: { type: "away", reason: "lock" }, on_ms: null },
      }),
    );
    expect(away[0]).toMatchObject({ label: "Locked", value: null });
    expect(overlayRows(payload({ app: null }))[0]?.key).toBe("used");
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
