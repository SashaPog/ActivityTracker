import type { TrackingStatus } from "../api";
import { formatDuration } from "../format";

/** The main pause button's length, in minutes. */
export const QUICK_PAUSE_MINUTES = 15;

/**
 * The other pause lengths in the split button's menu; with the main
 * button, the same choices as the tray (SPEC §9.8). `null` = until resumed.
 */
export const MORE_PAUSES: readonly { label: string; minutes: number | null }[] =
  [
    { label: "Pause 30 min", minutes: 30 },
    { label: "Pause 1 h", minutes: 60 },
    { label: "Pause until resumed", minutes: null },
  ];

/** The tracking status box in the sidebar (SPEC §9.1). */
export interface StatusView {
  label: string;
  /** Picks the dot colour. */
  tone: "tracking" | "paused" | "afk";
  /** What the box's button does. */
  action: "pause" | "resume";
}

/**
 * The status box for `status` at `nowMs`; `afk` from the live "Now" state.
 * A timed pause shows its minutes left, rounded up ("1 min left" until the
 * end). Private mode arrives with phase 6.
 */
export function statusView(
  status: TrackingStatus,
  afk: boolean,
  nowMs: number,
): StatusView {
  if (status.paused) {
    const until = status.paused_until_ms;
    if (until === null) {
      return {
        label: "Paused until resumed",
        tone: "paused",
        action: "resume",
      };
    }
    const minutes = Math.max(1, Math.ceil((until - nowMs) / 60_000));
    return {
      label: `Paused · ${formatDuration(minutes * 60_000)} left`,
      tone: "paused",
      action: "resume",
    };
  }
  return afk
    ? { label: "AFK", tone: "afk", action: "pause" }
    : { label: "Tracking", tone: "tracking", action: "pause" };
}

/**
 * The item a menu key moves to (WAI-ARIA menu): arrows wrap around, Home and
 * End go to the ends. `null` for any other key. `current` is -1 when no item
 * has the focus yet.
 */
export function menuTarget(
  key: string,
  current: number,
  count: number,
): number | null {
  if (count <= 0) return null;
  switch (key) {
    case "ArrowDown":
      return (current + 1) % count;
    case "ArrowUp":
      return current <= 0 ? count - 1 : current - 1;
    case "Home":
      return 0;
    case "End":
      return count - 1;
    default:
      return null;
  }
}
