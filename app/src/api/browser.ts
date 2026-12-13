import { call } from "./error";
import type { BrowserStatus } from "./generated";

export function browserStatus(): Promise<BrowserStatus> {
  return call<BrowserStatus>("browser_status");
}

/** Writes the native host manifest and registry keys again. */
export function browserReregister(): Promise<void> {
  return call<undefined>("browser_reregister");
}
