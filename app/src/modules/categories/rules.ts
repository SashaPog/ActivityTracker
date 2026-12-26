import type {
  CategoriesPage,
  CategoryMatch,
  CategoryRule,
  CategoryRuleDraft,
} from "../../api";
import { categoryName } from "./tree";

export const MATCH_LABELS: Record<CategoryMatch, string> = {
  app: "App",
  domain: "Site",
  url_prefix: "Address starts with",
  title: "Title contains",
  genre: "Genre",
  app_kind: "App kind",
};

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
