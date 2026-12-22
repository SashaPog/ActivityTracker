import type { ModuleInfo } from "../api";

/**
 * The line under a module's switch, or `null` when there is nothing to say:
 * a module that is off because of another says which one, so that the greyed
 * switch has a reason (TARGET-ARCHITECTURE §3).
 */
export function moduleNote(m: ModuleInfo): string | null {
  if (m.in_effect || m.blocked_by === null) return null;
  return m.chosen
    ? `Off for now: it needs ${m.blocked_by}. It comes back when ${m.blocked_by} is on.`
    : `It needs ${m.blocked_by}, which is off.`;
}
