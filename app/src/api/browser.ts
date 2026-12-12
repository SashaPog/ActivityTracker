import { call } from "./error";

/** A browser's link to the app (task 4.7). */
export type LinkState = "connected" | "no_messages" | "not_connected";

export interface BrowserLink {
  /** `chrome`, `edge`, … */
  id: string;
  name: string;
  state: LinkState;
  ext_version: string | null;
  last_message_ms: number | null;
  /** Connected extensions of this browser: one per profile (task 4.12). */
  profiles: number;
  /**
   * "Allow in Incognito": true only if every connected profile has it on,
   * false if any has it off, null if none reports it (before 0.4.1).
   */
  incognito_allowed: boolean | null;
  /** This browser's registry key points at the app's host manifest. */
  host_registered: boolean;
}

/** Settings → Tracking → Browser extension. */
export interface BrowserStatus {
  /** This flavour's extension ID. */
  extension_id: string;
  app_version: string;
  browsers: BrowserLink[];
  /** The last native host registration's error, if it failed. */
  register_error: string | null;
  /** The bundled extension folder to load unpacked, if known. */
  extension_dir: string | null;
  /** The popup shows durations with seconds (task 4.7.2). */
  popup_show_seconds: boolean;
}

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
