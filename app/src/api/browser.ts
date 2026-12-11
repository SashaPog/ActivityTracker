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
  /** This browser's registry key points at the app's host manifest. */
  host_registered: boolean;
}

/** Settings → Tracking → Browser extension. */
export interface BrowserStatus {
  /** This flavour's extension ID. */
  extension_id: string;
  browsers: BrowserLink[];
  /** The last native host registration's error, if it failed. */
  register_error: string | null;
  /** The bundled extension folder to load unpacked, if known. */
  extension_dir: string | null;
}

export function browserStatus(): Promise<BrowserStatus> {
  return call<BrowserStatus>("browser_status");
}

/** Writes the native host manifest and registry keys again. */
export function browserReregister(): Promise<void> {
  return call<undefined>("browser_reregister");
}
