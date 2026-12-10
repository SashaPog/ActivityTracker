import { call } from "./error";

/** Start with Windows; `available` is false in dev builds (prod only). */
export interface Autostart {
  available: boolean;
  enabled: boolean;
}

export function autostartGet(): Promise<Autostart> {
  return call<Autostart>("autostart_get");
}

export function autostartSet(on: boolean): Promise<void> {
  return call<undefined>("autostart_set", { on });
}
