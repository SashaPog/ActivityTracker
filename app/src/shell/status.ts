import type { TrackingStatus } from "../api";
import { formatDuration } from "../format";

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
