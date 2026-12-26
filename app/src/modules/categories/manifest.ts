import { icons } from "../../shell/icons";
import type { Manifest } from "../../shell/manifest";
import { CategoriesScreen } from "./CategoriesScreen";

/** The categories screen (SPEC §9.5). */
export const categories: Manifest = {
  module: "categories",
  nav: [
    {
      screen: "categories",
      label: "Categories",
      icon: icons.categories,
      order: 40,
      ready: true,
      Page: CategoriesScreen,
    },
  ],
};
