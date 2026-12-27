import { useSyncExternalStore } from "react";
import { SHORTEST_DEFAULT } from "./sessions";

/** Kept here until P.3 moves it into the settings store. */
const KEY = "ui.session_min_minutes";

const listeners = new Set<() => void>();
let chosen: number | null = null;

function load(): number {
  try {
    const stored = localStorage.getItem(KEY);
    return stored === null ? SHORTEST_DEFAULT : Number(stored);
  } catch {
    return SHORTEST_DEFAULT;
  }
}

function choose(minutes: number) {
  chosen = minutes;
  try {
    localStorage.setItem(KEY, String(minutes));
  } catch {
    // Not stored: the choice lasts until the window closes.
  }
  listeners.forEach((tell) => {
    tell();
  });
}

function subscribe(tell: () => void) {
  listeners.add(tell);
  return () => {
    listeners.delete(tell);
  };
}

/** The shortest session listed, in minutes, the same in every list. */
export function useShortest(): [number, (minutes: number) => void] {
  const minutes = useSyncExternalStore(subscribe, () => chosen ?? load());
  return [minutes, choose];
}
