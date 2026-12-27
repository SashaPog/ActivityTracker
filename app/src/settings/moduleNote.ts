import type { ModuleInfo } from "../api";

/**
 * The line under a module's switch, or `null` when there is nothing to say:
 * a module that is off because of another says which one, so that the greyed
 * switch has a reason (ARCHITECTURE §10).
 */
export function moduleNote(m: ModuleInfo): string | null {
  if (m.in_effect || m.blocked_by === null) return null;
  return m.chosen
    ? `Off for now: it needs ${m.blocked_by}. It comes back when ${m.blocked_by} is on.`
    : `It needs ${m.blocked_by}, which is off.`;
}

/** What each module does, by its key. */
const ABOUT: Partial<Record<string, string>> = {
  browser: "Sites and pages from the extension.",
  video: "A playing video counts as passive.",
  sound: "App and tab sound counts as passive.",
  microphone: "A call counts as passive.",
  fullscreen: "A window that covers the screen counts as passive.",
  gamepad: "A controller counts as input.",
  background: "What plays beside the window in front.",
  categories: "Categories, their share and colors.",
  reports: "The weekly report.",
};

/** The line under a module's switch: why it is off, then what it does. */
export function moduleHint(m: ModuleInfo): string | undefined {
  const lines = [moduleNote(m), ABOUT[m.key]].filter(Boolean);
  return lines.length > 0 ? lines.join(" ") : undefined;
}
