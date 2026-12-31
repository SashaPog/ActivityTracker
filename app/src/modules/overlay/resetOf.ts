import type { OverlaySettings, OverlayStatus } from "../../api";
import { isSame } from "../../settings/changed";

/** Takes one overlay setting back; `undefined` while it is the default. */
export function resetOf(
  { settings, defaults }: OverlayStatus,
  key: keyof OverlaySettings,
  save: (next: OverlaySettings) => void,
): (() => void) | undefined {
  if (isSame(settings[key], defaults[key])) return undefined;
  return () => {
    save({ ...settings, [key]: defaults[key] });
  };
}
