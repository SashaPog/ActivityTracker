import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { call } from "./error";
import type { NowLabel } from "./live";

/** Overlay settings (SPEC §9.10). */
export type Corner = "top_left" | "top_right" | "bottom_left" | "bottom_right";

export type OverlayPosition =
  | { type: "corner"; corner: Corner }
  | { type: "custom"; monitor: string; x: number; y: number };

export type WidgetId = "pill" | "card" | "blocks";

export interface PillItems {
  app: boolean;
  session: boolean;
  afk: boolean;
}

export interface CardItems {
  state: boolean;
  session: boolean;
  bar: boolean;
  today: boolean;
  /** The "app today" line (stored as `game` before 3.12.1). */
  app_today: boolean;
}

export interface BlocksItems {
  app: boolean;
  browser: boolean;
  games: boolean;
  apps: boolean;
  today: boolean;
}

export interface Widget<I> {
  on: boolean;
  items: I;
  /** The widget's own position (Separate layout). */
  position: OverlayPosition;
}

export interface Widgets {
  /** Stacking order (Combined) and order at a shared corner (Separate). */
  order: WidgetId[];
  pill: Widget<PillItems>;
  card: Widget<CardItems>;
  blocks: Widget<BlocksItems>;
}

export interface OverlaySettings {
  enabled: boolean;
  visible: boolean;
  /** Canonical form, e.g. "Ctrl+Shift+O". */
  hotkey: string;
  layout: "combined" | "separate";
  /** The Combined panel's position. */
  position: OverlayPosition;
  widgets: Widgets;
  /** 30–100 (%). */
  opacity: number;
  auto_hide: "off" | "games";
  /** "keep": the session continues within `session_keep_min`; "restart": any switch restarts it. */
  session_rule: "keep" | "restart";
  /** 1–30 minutes. */
  session_keep_min: number;
  /** Durations with seconds (task 4.7.2; default on). */
  show_seconds: boolean;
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

export type FocusState = "active" | "passive" | "afk" | "away";

/** Today's time per state (all apps). */
export interface TodayStates {
  active_ms: number;
  passive_ms: number;
  afk_ms: number;
  pending_ms: number;
}

/** One widget's content; `null` = item off or not applying. */
export type WidgetPayload =
  | {
      id: "pill";
      label: NowLabel | null;
      /** The tab's domain with a browser in front (task 4.6.1). */
      site: string | null;
      state: FocusState | null;
      session_ms: number | null;
      afk_ms: number | null;
    }
  | {
      id: "card";
      label: NowLabel | null;
      /** The tab's domain with a browser in front (task 4.6.1). */
      site: string | null;
      state: FocusState | null;
      session_ms: number | null;
      bar: TodayStates | null;
      used_ms: number | null;
      afk_ms: number | null;
      /** The app-today line is on (it keeps its room). */
      app_line_on: boolean;
      app_line: AppLine | null;
    }
  | {
      id: "blocks";
      label: NowLabel | null;
      /** The tab's domain with a browser in front (task 4.6.1). */
      site: string | null;
      state: FocusState | null;
      session_ms: number | null;
      browser_ms: number | null;
      games_ms: number | null;
      apps_ms: number | null;
      used_ms: number | null;
    };

/** The `overlay` event payload, sent to each overlay window with its own widgets. */
export interface OverlayPayload {
  opacity: number;
  move_mode: boolean;
  /** Durations with seconds (task 4.7.2). */
  show_seconds: boolean;
  /** Panels hug this side of the window. */
  align_right: boolean;
  align_bottom: boolean;
  widgets: WidgetPayload[];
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

/** What is in front and its time today (task 3.12.1). */
export interface AppLine {
  label: NowLabel;
  /** A game: `used_ms` is played time. */
  game: boolean;
  used_ms: number;
  afk_ms: number;
  /** Browsers: the site in front and its time today. */
  site: { domain: string; today_ms: number } | null;
}
