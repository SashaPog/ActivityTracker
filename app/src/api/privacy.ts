import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { call, change } from "./error";
import {
  RULE_REQUEST_EVENT,
  type RuleRequest,
  type FoundInHistory,
  type MatchType,
  type PinStatus,
  type PrivacyPage,
  type PrivacyRule,
  type RuleInput,
} from "./generated";

/** The rules (none while locked) and the aliases. */
export function privacyGet(): Promise<PrivacyPage> {
  return call("privacy_get");
}

/** Adds a rule; returns how many recorded segments it converted. */
export function privacyAdd(
  rule: RuleInput,
  applyPast: boolean,
): Promise<number> {
  return change("privacy_add", { rule, applyPast });
}

export function privacyUpdate(id: number, rule: RuleInput): Promise<void> {
  return change("privacy_update", { id, rule });
}

/**
 * With `restore` the past time of an Alias rule goes back to its site;
 * returns how many recorded segments did.
 */
export function privacyDelete(id: number, restore: boolean): Promise<number> {
  return change("privacy_delete", { id, restore });
}

/** The rules that match `text`, the winner first. */
export function privacyTest(text: string): Promise<PrivacyRule[]> {
  return call("privacy_test", { text });
}

/** Recorded apps, sites and pages that hold `text`. */
export function privacySearch(text: string): Promise<FoundInHistory[]> {
  return call("privacy_search", { text });
}

/** The recorded time a rule for `pattern` would cover, in ms. */
export function privacyCovers(
  matchType: MatchType,
  pattern: string,
): Promise<number> {
  return call("privacy_covers", { matchType, pattern });
}

export function aliasRename(id: number, name: string): Promise<void> {
  return change("alias_rename", { id, name });
}

export function aliasDelete(id: number): Promise<void> {
  return change("alias_delete", { id });
}

export function privateModeGet(): Promise<boolean> {
  return call("private_mode_get");
}

/** Turning it off needs the PIN. */
export function privateModeSet(on: boolean): Promise<void> {
  return change("private_mode_set", { on });
}

export function pinStatus(): Promise<PinStatus> {
  return call("pin_status");
}

export function pinUnlock(pin: string): Promise<PinStatus> {
  return change("pin_unlock", { pin });
}

export function pinLock(): Promise<void> {
  return change("pin_lock");
}

/** The UI is being used: an unlocked session stays open. */
export function pinTouch(): Promise<void> {
  return call("pin_touch");
}

export function pinSet(pin: string): Promise<PinStatus> {
  return change("pin_set", { pin });
}

export function pinRemove(): Promise<PinStatus> {
  return change("pin_remove");
}

export function pinSetDetailed(on: boolean): Promise<PinStatus> {
  return change("pin_set_detailed", { on });
}

export function pinReset(): Promise<PinStatus> {
  return change("pin_reset");
}

/** The rule window that "Hide this site" asked for, once. */
export function privacyTakeRequest(): Promise<RuleRequest | null> {
  return call("privacy_take_request");
}

/** Calls `onRequest` when a rule window is waiting. */
export function onRuleRequest(onRequest: () => void): Promise<UnlistenFn> {
  return listen(RULE_REQUEST_EVENT, () => {
    onRequest();
  });
}
