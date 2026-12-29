import type { Level, MatchType, PrivacyRule, RuleInput } from "../../api";

export const MATCH_TYPES: readonly MatchType[] = [
  "domain",
  "url",
  "title",
  "app",
];
export const LEVELS: readonly Level[] = ["ignore", "alias", "hidden"];

export const TYPE_LABELS: Record<MatchType, string> = {
  domain: "Site",
  url: "Address",
  title: "Title",
  app: "App",
};
export const TYPE_HINTS: Record<MatchType, string> = {
  domain: "reddit.com, or *.reddit.com with its subdomains",
  url: "reddit.com/r/rust (and the pages below it)",
  title: "a word of a window title, or a pattern with *",
  app: "game.exe, or a full path",
};
export const LEVEL_LABELS: Record<Level, string> = {
  ignore: "Ignore",
  alias: "Alias",
  hidden: "Hidden",
};
export const LEVEL_HINTS: Record<Level, string> = {
  ignore: "The real name is never stored.",
  alias: "Shown only under the name you give, even after the PIN.",
  hidden: "Stored, and shown only after the PIN.",
};

/** Names that give away what they hide. */
const TELLING = /secret|private|hidden|porn|adult|dating|casino|bet/i;

/** A warning for an alias name, or `null`. */
export function aliasHint(name: string): string | null {
  return TELLING.test(name)
    ? "This name tells that something is hidden. A plain one, such as “Reading”, does not."
    : null;
}

/**
 * An Alias rule's choice to keep the real names in the database, so that
 * deleting it brings them back. In the design only, until it is approved:
 * Rust does not send it yet, and a rule without it behaves as before.
 */
export type Keeps = { keep_name?: boolean };

export const NEW_RULE: RuleInput & Keeps = {
  keep_name: true,
  match_type: "domain",
  pattern: "",
  level: "alias",
  alias: "",
  record_duration: true,
};

export function toInput(rule: PrivacyRule & Keeps): RuleInput & Keeps {
  const { match_type, pattern, level, alias, record_duration } = rule;
  const { keep_name } = rule;
  return { match_type, pattern, level, alias, record_duration, keep_name };
}

/** The apps of which nothing but, at most, the time is recorded. */
export function neverRecorded(rule: PrivacyRule): boolean {
  return rule.match_type === "app" && rule.level === "ignore";
}

/** What deleting a rule changes. */
export function deleteEffect(rule: PrivacyRule & Keeps): string {
  if (rule.level === "hidden")
    return "Its time, past and new, shows the real names again.";
  if (rule.level === "alias" && rule.keep_name === true)
    return "The real names were kept: its time shows them again.";
  if (rule.level === "alias" && rule.keep_name === false)
    return "The real names were not kept and cannot be brought back. Its past time stays under the alias; from now on it is recorded as usual.";
  return "From now on it is recorded as usual. Past data stays as it was stored.";
}

/** Whether deleting the rule can give its past time back to a site. */
export function canRestore(rule: PrivacyRule & Keeps): boolean {
  if (rule.keep_name !== undefined) return false;
  const site = rule.match_type === "domain" || rule.match_type === "url";
  return rule.level === "alias" && site;
}

export function restoredNote(entries: number): string {
  return entries > 0
    ? `Gave ${String(entries)} recorded entries back to the site.`
    : "No recorded time could be given back.";
}
