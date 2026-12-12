import { call } from "./error";
import type { BrowserStatus } from "./generated";

export function browserStatus(): Promise<BrowserStatus> {
  return call<BrowserStatus>("browser_status");
}

/** Settings → Tracking → "Show seconds in the popup" (task 4.7.2). */
export function browserSetPopupSeconds(on: boolean): Promise<void> {
  return call<undefined>("browser_set_popup_seconds", { on });
}

/** Writes the native host manifest and registry keys again. */
export function browserReregister(): Promise<void> {
  return call<undefined>("browser_reregister");
}
