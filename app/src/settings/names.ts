import type { OverlaySettings, Settings } from "../api";

/**
 * What each setting is called, on its row and in "Reset all". One that is not
 * here is no matter of taste (privacy), and "Reset all" leaves it.
 */
export const NAMES: Partial<Record<keyof Settings, string>> = {
  "ui.layout": "Design",
  "ui.calm": "Calm mode",
  "ui.theme": "Theme",
  "ui.motion": "Animations",
  "ui.time_format": "Time format",
  "ui.open_kind": "The dashboard opens on",
  day_start_hour: "The day starts at",
  "report.notify": "Notify when the weekly report is ready",
  "dashboard.show_seconds": "Show seconds",
  "dashboard.hidden": "Hidden blocks",
  "dashboard.order": "Order of the blocks",
  "dashboard.block_number": "The big number of a block",
  "dashboard.strip_span": "The timeline starts with",
  "dashboard.strip_height": "Timeline height",
  "dashboard.one_row": "Entries shown as one row",
  "ui.block_levels": "Blocks always shown as Compact or Detailed",
  "afk.default_s": "AFK in apps",
  "afk.browser_s": "AFK in browsers",
  "afk.game_s": "AFK in games",
  "afk.passive_cap_h": "Passive limit",
  "afk.trust_synthetic": "Trust synthetic input",
  "popup.show_seconds": "Show seconds in the popup",
};

export const OVERLAY_NAMES: Partial<Record<keyof OverlaySettings, string>> = {
  hotkey: "Overlay: hotkey",
  layout: "Overlay: layout",
  position: "Overlay: position",
  opacity: "Overlay: opacity",
  auto_hide: "Overlay: only show over games",
  session_rule: "Overlay: when a session restarts",
  session_keep_min: "Overlay: break that keeps the session",
  show_seconds: "Overlay: show seconds",
};
