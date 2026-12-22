import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { call, change } from "./error";
import { TRACKING_EVENT, type TrackingStatus } from "./generated";

export function trackingStatus(): Promise<TrackingStatus> {
  return call("tracking_status");
}

/** Pauses for `minutes` (1–1440) from now, or until resumed for `null`. */
export function trackingPause(minutes: number | null): Promise<void> {
  return change("tracking_pause", { minutes });
}

export function trackingResume(): Promise<void> {
  return change("tracking_resume");
}

/** Calls `onChange` on each `tracking` event; resolves to the unsubscriber. */
export function onTracking(
  onChange: (status: TrackingStatus) => void,
): Promise<UnlistenFn> {
  return listen<TrackingStatus>(TRACKING_EVENT, (e) => {
    onChange(e.payload);
  });
}
