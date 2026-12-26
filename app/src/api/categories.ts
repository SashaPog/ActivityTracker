import { call, change } from "./error";
import type {
  CategoriesPage,
  CategoryChange,
  CategoryEntry,
  CategoryPreview,
  CategoryRuleTest,
  CategoriesOverview,
  RangeArg,
} from "./generated";

/** The tree, the rules, the level names and what else the screen shows. */
export function categoriesGet(): Promise<CategoriesPage> {
  return call("categories_get");
}

export function categoriesChange(made: CategoryChange): Promise<void> {
  return change("categories_change", { change: made });
}

/** What a change would move; nothing is written. */
export function categoriesPreview(
  made: CategoryChange,
): Promise<CategoryPreview> {
  return call("categories_preview", { change: made });
}

/** Restores the rules before the last change; false if there is none. */
export function categoriesUndo(): Promise<boolean> {
  return change("categories_undo");
}

/** Recorded apps and sites that hold `text`, the most time first. */
export function categoriesSearch(text: string): Promise<CategoryEntry[]> {
  return call("categories_search", { text });
}

/** Time by category in a range, and what each holds. */
export function categoriesOverview(
  range: RangeArg,
): Promise<CategoriesOverview> {
  return call("categories_overview", { range });
}

/** Apps and sites with no category, the most time first. */
export function categoriesUncategorized(): Promise<CategoryEntry[]> {
  return call("categories_uncategorized");
}

/** Which rules match an app, an address or a title. */
export function categoriesTest(text: string): Promise<CategoryRuleTest> {
  return call("categories_test", { text });
}

export function categoriesLevels(names: string[]): Promise<void> {
  return change("categories_levels", { names });
}

export function categoriesAlias(
  alias: number,
  category: number | null,
): Promise<void> {
  return change("categories_alias", { alias, category });
}
