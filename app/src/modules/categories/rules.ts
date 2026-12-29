import type {
  CategoriesPage,
  CategoryMatch,
  CategoryRule,
  CategoryRuleDraft,
  CategoryUndo,
} from "../../api";
import { holds } from "../../shell/lists";
import { categoryName, family } from "./tree";

export const MATCH_LABELS: Record<CategoryMatch, string> = {
  app: "App",
  domain: "Site",
  url_prefix: "Address starts with",
  title: "Title contains",
  genre: "Genre",
  app_kind: "App kind",
};

/**
 * What a rule can be made to look at. Genre is not offered while genres are
 * switched off (task P.6); a rule that has it keeps it.
 */
export function matchChoices(current: CategoryMatch): [string, string][] {
  return Object.entries(MATCH_LABELS).filter(
    ([type]) => type !== "genre" || current === "genre",
  );
}

export const PATTERN_HINTS: Record<CategoryMatch, string> = {
  app: "code.exe",
  domain: "example.com",
  url_prefix: "example.com/docs",
  title: "a word of the title",
  genre: "Music",
  app_kind: "game",
};

export const NEW_RULE: CategoryRuleDraft = {
  id: null,
  match_type: "domain",
  pattern: "",
  title_contains: null,
  category: null,
  productivity: null,
  enabled: true,
};

export function toDraft(rule: CategoryRule): CategoryRuleDraft {
  const { id, match_type, pattern, title_contains } = rule;
  const { category, productivity, enabled } = rule;
  return {
    id,
    match_type,
    pattern,
    title_contains,
    category,
    productivity,
    enabled,
  };
}

/** "Site example.com + title “docs”". */
export function ruleCondition(rule: CategoryRule): string {
  const narrowed = rule.title_contains
    ? ` + title “${rule.title_contains}”`
    : "";
  return `${MATCH_LABELS[rule.match_type]} ${rule.pattern}${narrowed}`;
}

/** "Video · Distracting": what a rule gives. */
export function ruleAction(page: CategoriesPage, rule: CategoryRule): string {
  const category =
    rule.category === null
      ? null
      : categoryName(page.categories, rule.category);
  const level =
    rule.productivity === null ? null : page.levels[rule.productivity];
  return [category, level].filter(Boolean).join(" · ");
}

/** Whether a draft says enough to be saved or counted. */
export function isComplete(draft: CategoryRuleDraft): boolean {
  const sets = draft.category !== null || draft.productivity !== null;
  return draft.pattern.trim() !== "" && sets;
}

/** What each kind of condition takes, as words of a sentence. */
const SUBJECTS: Record<CategoryMatch, (pattern: string) => string> = {
  app: (p) => `the app ${p}`,
  domain: (p) => `the site ${p}`,
  url_prefix: (p) => `pages that start with ${p}`,
  title: (p) => `windows with “${p}” in the title`,
  genre: (p) => `videos of the genre ${p}`,
  app_kind: (p) => `apps of the kind ${p}`,
};

/** The rule in words; `null` until it says enough. */
export function ruleSentence(
  page: CategoriesPage,
  draft: CategoryRuleDraft,
): string | null {
  if (!isComplete(draft)) return null;
  const narrowed =
    draft.title_contains && draft.match_type !== "title"
      ? ` with “${draft.title_contains}” in the title`
      : "";
  const subject = SUBJECTS[draft.match_type](draft.pattern.trim()) + narrowed;
  const level =
    draft.productivity === null ? null : page.levels[draft.productivity];
  if (draft.category === null)
    return `All time of ${subject} is rated ${level ?? ""}.`;
  const rated = level ? `, rated ${level}` : "";
  const name = categoryName(page.categories, draft.category);
  return `All time of ${subject} counts as ${name}${rated}.`;
}

export interface RuleFilter {
  text: string;
  /** A match type, or "" for every one. */
  when: string;
  /** A category's id, or "" for every one. */
  category: string;
}

/** The rules that pass, the newest first; a category takes its sub-categories along. */
export function filterRules(
  page: CategoriesPage,
  filter: RuleFilter,
): CategoryRule[] {
  const { text, when, category } = filter;
  const wanted = category === "" ? null : family(page.categories, +category);
  const passing = page.rules.filter(
    (r) =>
      (when === "" || r.match_type === when) &&
      (wanted === null || wanted.includes(r.category ?? -1)) &&
      holds(text, r.pattern, r.title_contains),
  );
  return passing.sort((a, b) => b.id - a.id);
}

/** What the next "undo" does, a line for each rule. */
export function undoLines(page: CategoriesPage, undo: CategoryUndo): string[] {
  const said = (rule: CategoryRule) =>
    `${ruleCondition(rule)} → ${ruleAction(page, rule)}`;
  return [
    ...undo.removes.map((r) => `Removes the rule ${said(r)}`),
    ...undo.restores.map((r) => `Brings back the rule ${said(r)}`),
    ...undo.reverts.map((r) => `Sets back the rule ${said(r)}`),
  ];
}
