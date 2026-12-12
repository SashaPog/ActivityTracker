import { call } from "./error";
import type { Autostart } from "./generated";

export function autostartGet(): Promise<Autostart> {
  return call<Autostart>("autostart_get");
}

export function autostartSet(on: boolean): Promise<void> {
  return call<undefined>("autostart_set", { on });
}
