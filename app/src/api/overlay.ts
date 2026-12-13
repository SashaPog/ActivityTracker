import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { call, change } from "./error";
import type {
  OverlayPayload,
  OverlaySettings,
  OverlayStatus,
} from "./generated";

export function overlayGet(): Promise<OverlayStatus> {
  return call<OverlayStatus>("overlay_get");
}

/** Validates, stores and applies; rejects with `invalid_argument`. */
export function overlaySet(settings: OverlaySettings): Promise<OverlayStatus> {
  return change<OverlayStatus>("overlay_set", { settings });
}

export function overlayMoveStart(): Promise<OverlayStatus> {
  return change<OverlayStatus>("overlay_move_start");
}

/** Ends Move mode; `save` keeps the dragged position. */
export function overlayMoveEnd(save: boolean): Promise<void> {
  return change("overlay_move_end", { save });
}

/** Sent to the dashboard when the hotkey or Move mode changed the status. */
export function onOverlayChanged(cb: () => void): Promise<UnlistenFn> {
  return listen<null>("overlay-changed", () => {
    cb();
  });
}

/**
 * Calls `cb` with each `overlay` event sent to this window. Rust addresses
 * each overlay window by its label; a global `listen` would also get the
 * other windows' payloads.
 */
export function onOverlay(
  cb: (p: OverlayPayload) => void,
): Promise<UnlistenFn> {
  return getCurrentWebviewWindow().listen<OverlayPayload>("overlay", (e) => {
    cb(e.payload);
  });
}
