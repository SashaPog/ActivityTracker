import type { Settings } from "../api";
import { onWindowsChange, windowsAsks } from "./windowsAsks";

type Motion = Settings["ui.motion"];

/** "Animation effects" are off. */
const REDUCED = "(prefers-reduced-motion: reduce)";

let chosen: Motion = "on";

function refresh() {
  const still =
    chosen === "off" || (chosen === "system" && windowsAsks(REDUCED));
  document.documentElement.toggleAttribute("data-still", still);
}

/** Applies the setting `ui.motion` to the window (SPEC §9.1). */
export function setMotion(motion: Motion) {
  chosen = motion;
  refresh();
}

/** Follows Windows while that is chosen; returns how to stop. */
export const followMotion = () => onWindowsChange(REDUCED, refresh);

/** Whether nothing may move now; the styles ask `:root[data-still]`. */
export const isStill = () =>
  document.documentElement.hasAttribute("data-still");
