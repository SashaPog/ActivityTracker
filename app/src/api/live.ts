import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { call } from "./error";
import type { Live } from "./generated";

/** The event Rust sends every second while a window is open (task 3.5.1). */
export const LIVE_EVENT = "live";

/** Calls `onUpdate` with each `live` event; resolves to the unsubscriber. */
export function onLive(onUpdate: (live: Live) => void): Promise<UnlistenFn> {
  return listen<Live>(LIVE_EVENT, (e) => {
    onUpdate(e.payload);
  });
}

/**
 * The `live` payload right now (task 4.10.1), `null` without a tracker:
 * asked for when the window opens or gets the focus.
 */
export function liveNow(): Promise<Live | null> {
  return call<Live | null>("live_now");
}

/**
 * Tells Rust whether the dashboard shows Detailed: only then does the
 * `live` event carry live time per page (task 4.10).
 */
export function liveSetDetail(on: boolean): Promise<undefined> {
  return call<undefined>("live_set_detail", { on });
}
