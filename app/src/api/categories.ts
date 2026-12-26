import { call, change } from "./error";
import type {
  CategoriesPage,
  CategoryChange,
  CategoryPreview,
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

export function categoriesLevels(names: string[]): Promise<void> {
  return change("categories_levels", { names });
}

export function categoriesAlias(
  alias: number,
  category: number | null,
): Promise<void> {
  return change("categories_alias", { alias, category });
}
