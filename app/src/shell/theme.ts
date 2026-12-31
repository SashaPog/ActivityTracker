import { useSyncExternalStore } from "react";
import type { Settings } from "../api";
import { onWindowsChange, windowsAsks } from "./windowsAsks";

type Theme = Settings["ui.theme"];

/**
 * The last choice, so that a window opens in its theme and not in a flash;
 * the tray window, which cannot ask for the settings, takes it from here.
 */
const KEPT = "ui.theme";

/** The mode for apps is "Light". */
const LIGHT = "(prefers-color-scheme: light)";

let chosen: Theme = localStorage.getItem(KEPT) ?? "dark";

const watching = new Set<() => void>();

function refresh() {
  const light =
    chosen === "light" || (chosen === "system" && windowsAsks(LIGHT));
  document.documentElement.dataset.theme = light ? "light" : "dark";
  for (const tell of watching) tell();
}
refresh();

/** Applies the setting `ui.theme` to the window (SPEC §9.1). */
export function setTheme(theme: Theme) {
  chosen = theme;
  localStorage.setItem(KEPT, theme);
  refresh();
}

/** Follows Windows while that is chosen; returns how to stop. */
export const followTheme = () => onWindowsChange(LIGHT, refresh);

const watch = (tell: () => void) => {
  watching.add(tell);
  return () => {
    watching.delete(tell);
  };
};

/** The theme shown now, for what draws with values and not with styles. */
export const useShownTheme = () =>
  useSyncExternalStore(watch, () => document.documentElement.dataset.theme);
