import { call, change } from "./error";
import type { ModuleInfo } from "./generated";

/** The modules that have a switch, with what is chosen and what runs (R.15.2). */
export function modulesGet(): Promise<ModuleInfo[]> {
  return call<ModuleInfo[]>("modules_get");
}

/** Switches the module `key` on or off at once; returns the new rows. */
export function modulesSet(key: string, on: boolean): Promise<ModuleInfo[]> {
  return change("modules_set", { key, on });
}
