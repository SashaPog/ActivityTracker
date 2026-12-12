import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { call } from "./error";
import type { TrackingStatus } from "./generated";

/** The event Rust sends when the pause state changes (task 3.7). */
export const TRACKING_EVENT = "tracking";

export function trackingStatus(): Promise<TrackingStatus> {
  return call<TrackingStatus>("tracking_status");
}

/** Pauses for `minutes` (1–1440) from now, or until resumed for `null`. */
export function trackingPause(minutes: number | null): Promise<void> {
  return call<undefined>("tracking_pause", { minutes });
}

export function trackingResume(): Promise<void> {
  return call<undefined>("tracking_resume");
}

/** Calls `onChange` on each `tracking` event; resolves to the unsubscriber. */
export function onTracking(
  onChange: (status: TrackingStatus) => void,
): Promise<UnlistenFn> {
  return listen<TrackingStatus>(TRACKING_EVENT, (e) => {
    onChange(e.payload);
  });
}
