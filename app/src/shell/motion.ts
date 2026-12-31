import { useEffect } from "react";
import { settingsGet, type Settings } from "../api";

type Motion = Settings["ui.motion"];

const REDUCED = "(prefers-reduced-motion: reduce)";

/** What Windows says ("Animation effects"); jsdom has no `matchMedia`. */
const windowsAsks = () =>
  typeof window.matchMedia === "function" ? window.matchMedia(REDUCED) : null;

let chosen: Motion = "on";

function refresh() {
  const still =
    chosen === "off" ||
    (chosen === "system" && windowsAsks()?.matches === true);
  document.documentElement.toggleAttribute("data-still", still);
}

/** Applies the setting `ui.motion` to the window (SPEC §9.1). */
export function setMotion(motion: Motion) {
  chosen = motion;
  refresh();
}

/** Whether nothing may move now; the styles ask `:root[data-still]`. */
export const isStill = () =>
  document.documentElement.hasAttribute("data-still");

/** Applies the stored choice, and follows Windows while that is chosen. */
export function useMotion() {
  useEffect(() => {
    settingsGet().then(
      (s) => {
        setMotion(s["ui.motion"]);
      },
      () => undefined,
    );
    const windows = windowsAsks();
    windows?.addEventListener("change", refresh);
    return () => {
      windows?.removeEventListener("change", refresh);
    };
  }, []);
}
