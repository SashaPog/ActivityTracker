import { categoriesUncategorized } from "../../api";
import { usePage } from "../../settings/pageState";

/** What has no category; asked again when the rules change. */
export function useUncategorized(rules: unknown) {
  return usePage(categoriesUncategorized, { reloadOn: rules });
}
