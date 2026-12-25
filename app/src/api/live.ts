import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { call, change } from "./error";
import { LIVE_EVENT, type Live } from "./generated";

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
  return call("live_now");
}

/**
 * Tells Rust whether the dashboard shows Detailed: only then does the
 * `live` event carry live time per page (task 4.10).
 */
export function liveSetDetail(on: boolean): Promise<void> {
  return change("live_set_detail", { on });
}

/**
 * For a clock behind the stored time (task F.1.5): removes what is stored
 * after now, backup first, so that recording starts again.
 */
export function recordAgain(): Promise<void> {
  return change("record_again");
}
