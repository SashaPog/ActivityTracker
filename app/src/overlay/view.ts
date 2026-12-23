import type { TodayStates } from "../api/generated";

/**
 * A session clock (SPEC §9.10), compact (task 4.10.5): "0:22", "12:05",
 * and hours only from the first hour on: "1:02:33". Rounds down; negative
 * input counts as 0.
 */
export function formatClock(ms: number): string {
  const total = Math.max(0, Math.floor(ms / 1000));
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  const two = (n: number) => String(n).padStart(2, "0");
  return h > 0 ? `${String(h)}:${two(m)}:${two(s)}` : `${String(m)}:${two(s)}`;
}

/** A part of today's state bar: its class and width in %. */
export interface BarPart {
  className: "active" | "passive" | "afk" | "pending";
  pct: number;
}

/**
 * Today's state bar (widget B): active, passive, AFK and pending as shares
 * of their sum; parts with no time are left out. Rust sends the totals;
 * this only turns them into widths.
 */
export function stateBar(t: TodayStates): BarPart[] {
  const parts: [BarPart["className"], number][] = [
    ["active", t.active_ms],
    ["passive", t.passive_ms],
    ["afk", t.afk_ms],
    ["pending", t.pending_ms],
  ];
  const total = parts.reduce((a, [, ms]) => a + Math.max(0, ms), 0);
  if (total <= 0) return [];
  return parts
    .filter(([, ms]) => ms > 0)
    .map(([className, ms]) => ({ className, pct: (ms * 100) / total }));
}

/**
 * Bar widths in % for widget C's blocks, scaled to the largest (as in the
 * mockup); `null` values (items off) stay `null`.
 */
export function blockBars(values: (number | null)[]): (number | null)[] {
  const max = Math.max(0, ...values.map((v) => v ?? 0));
  return values.map((v) => (v === null ? null : barWidth(v, max)));
}

function barWidth(value: number, max: number): number {
  return max > 0 ? (Math.max(0, value) * 100) / max : 0;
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
