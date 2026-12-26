import { icons } from "../../shell/icons";
import type { Manifest } from "../../shell/manifest";
import { CategoriesScreen } from "./CategoriesScreen";
import { PieceRule } from "./PieceRule";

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
  pieceActions: [
    {
      id: "category-rule",
      label: "Create a rule from this",
      order: 10,
      Dialog: PieceRule,
    },
  ],
};
