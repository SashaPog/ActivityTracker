import type { OverlayPayload } from "../api/overlay";
import { formatDuration, nowLabelText } from "../format";

/** One overlay line: a name or label on the left, a duration on the right. */
export interface OverlayRow {
  key: string;
  kind: "app" | "heading" | "stat";
  label: string;
  value: string | null;
}

const live = (ms: number) => formatDuration(ms, { seconds: true });

/**
 * The overlay's lines (SPEC §9.10) from the payload. Rust has already left
 * out items that are turned off (`null`) and privacy-filtered the names;
 * this only labels and formats.
 */
export function overlayRows(p: OverlayPayload): OverlayRow[] {
  const rows: OverlayRow[] = [];
  if (p.app) {
    rows.push({
      key: "app",
      kind: "app",
      label: nowLabelText(p.app.label),
      value: p.app.on_ms === null ? null : live(p.app.on_ms),
    });
  }
  const today: [string, string, number | null][] = [
    ["used", "Used today", p.today.used_ms],
    ["active", "Active today", p.today.active_ms],
    ["afk", "AFK today", p.today.afk_ms],
  ];
  for (const [key, label, ms] of today) {
    if (ms !== null) rows.push({ key, kind: "stat", label, value: live(ms) });
  }
  if (p.game) {
    rows.push(
      { key: "game", kind: "heading", label: p.game.name, value: null },
      {
        key: "played",
        kind: "stat",
        label: "Played today",
        value: live(p.game.played_ms),
      },
      {
        key: "game-afk",
        kind: "stat",
        label: "AFK in game",
        value: live(p.game.afk_ms),
      },
    );
  }
  return rows;
}

/** Keys that can be part of a hotkey, from `KeyboardEvent.code`. */
function keyName(code: string): string | null {
  const letter = /^Key([A-Z])$/.exec(code);
  if (letter) return letter[1];
  const digit = /^Digit([0-9])$/.exec(code);
  if (digit) return digit[1];
  const f = /^F([1-9]|1[0-9]|2[0-4])$/.exec(code);
  if (f) return code;
  return null;
}

/**
 * The hotkey a key press stands for ("Ctrl+Shift+O"), in the canonical
 * order Rust stores; `null` while only modifiers are down or for a key
 * that cannot be a hotkey. Rust validates it again.
 */
export function hotkeyFromEvent(e: {
  ctrlKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
  metaKey: boolean;
  code: string;
}): string | null {
  const key = keyName(e.code);
  if (!key || !(e.ctrlKey || e.altKey || e.metaKey)) return null;
  const parts: string[] = [];
  if (e.ctrlKey) parts.push("Ctrl");
  if (e.altKey) parts.push("Alt");
  if (e.shiftKey) parts.push("Shift");
  if (e.metaKey) parts.push("Win");
  parts.push(key);
  return parts.join("+");
}
