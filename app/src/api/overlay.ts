import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { call } from "./error";
import type { NowLabel } from "./live";

/** Overlay settings (SPEC §9.10). */
export type Corner = "top_left" | "top_right" | "bottom_left" | "bottom_right";

export type OverlayPosition =
  | { type: "corner"; corner: Corner }
  | { type: "custom"; monitor: string; x: number; y: number };

export interface OverlayItems {
  app: boolean;
  used: boolean;
  active: boolean;
  afk: boolean;
  game: boolean;
}

export interface OverlaySettings {
  enabled: boolean;
  visible: boolean;
  /** Canonical form, e.g. "Ctrl+Shift+O". */
  hotkey: string;
  position: OverlayPosition;
  items: OverlayItems;
  /** 30–100 (%). */
  opacity: number;
  auto_hide: "off" | "games";
}

export interface OverlayStatus {
  settings: OverlaySettings;
  /** Set when another app holds the hotkey. */
  hotkey_error: string | null;
  move_mode: boolean;
}

export function overlayGet(): Promise<OverlayStatus> {
  return call<OverlayStatus>("overlay_get");
}

/** Validates, stores and applies; rejects with `invalid_argument`. */
export function overlaySet(settings: OverlaySettings): Promise<OverlayStatus> {
  return call<OverlayStatus>("overlay_set", { settings });
}

export function overlayMoveStart(): Promise<OverlayStatus> {
  return call<OverlayStatus>("overlay_move_start");
}

/** Ends Move mode; `save` keeps the dragged position. */
export function overlayMoveEnd(save: boolean): Promise<void> {
  return call<undefined>("overlay_move_end", { save });
}

/** Sent to the dashboard when the hotkey or Move mode changed the status. */
export function onOverlayChanged(cb: () => void): Promise<UnlistenFn> {
  return listen<null>("overlay-changed", () => {
    cb();
  });
}

/** The `overlay` event payload (sent to the overlay window only). */
export interface OverlayPayload {
  opacity: number;
  move_mode: boolean;
  anchor: "top" | "bottom";
  app: { label: NowLabel; on_ms: number | null } | null;
  today: {
    used_ms: number | null;
    active_ms: number | null;
    afk_ms: number | null;
  };
  game: { name: string; played_ms: number; afk_ms: number } | null;
}

export function onOverlay(
  cb: (p: OverlayPayload) => void,
): Promise<UnlistenFn> {
  return listen<OverlayPayload>("overlay", (e) => {
    cb(e.payload);
  });
}
