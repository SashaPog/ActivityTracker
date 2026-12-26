import { categoriesGet } from "../../api";
import { usePage } from "../../settings/pageState";

/** The tree, the rules and the level names; `reload` after a change. */
export function useCategories() {
  const { value: page, error, reload } = usePage(categoriesGet);
  return { page, error, reload };
}
