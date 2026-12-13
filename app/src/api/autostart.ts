import { call, change } from "./error";
import type { Autostart } from "./generated";

export function autostartGet(): Promise<Autostart> {
  return call<Autostart>("autostart_get");
}

export function autostartSet(on: boolean): Promise<void> {
  return change("autostart_set", { on });
}
