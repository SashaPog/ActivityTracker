import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { call, change } from "./error";
import {
  OVERLAY_CHANGED_EVENT,
  OVERLAY_EVENT,
  type OverlayPayload,
  type OverlaySettings,
  type OverlayStatus,
} from "./generated";

export function overlayGet(): Promise<OverlayStatus> {
  return call("overlay_get");
}

/** Validates, stores and applies; rejects with `invalid_argument`. */
export function overlaySet(settings: OverlaySettings): Promise<OverlayStatus> {
  return change("overlay_set", { settings });
}

export function overlayMoveStart(): Promise<OverlayStatus> {
  return change("overlay_move_start");
}

/** Says that this overlay window listens: its content comes at once. */
export function overlayReady(): Promise<void> {
  return change("overlay_ready");
}

/** Ends Move mode; `save` keeps the dragged position. */
export function overlayMoveEnd(save: boolean): Promise<void> {
  return change("overlay_move_end", { save });
}

/** Sent to the dashboard when the hotkey or Move mode changed the status. */
export function onOverlayChanged(cb: () => void): Promise<UnlistenFn> {
  return listen<null>(OVERLAY_CHANGED_EVENT, () => {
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
  return getCurrentWebviewWindow().listen<OverlayPayload>(
    OVERLAY_EVENT,
    (e) => {
      cb(e.payload);
    },
  );
}
