import { categoriesChange, type CategoriesPage } from "../../api";
import { useSave } from "../../settings/pageState";
import type { Open } from "./CategoryDialogs";
import { CategoryTree } from "./CategoryTree";
import { LevelsCard } from "./LevelsCard";

const NEUTRAL = 2;

/** A new category takes its parent's color and level, or the next color. */
function newCategory(page: CategoriesPage, parent: number | null): Open {
  const { categories } = page;
  const from =
    categories.find((c) => c.id === parent) ??
    categories.find((_, i) => i === categories.length % 11);
  const start = {
    name: "",
    parent,
    color: from?.color ?? "",
    productivity: from?.productivity ?? NEUTRAL,
  };
  return { box: "category", id: null, start };
}

export function TreePart(props: {
  page: CategoriesPage;
  show: (open: Open) => void;
  reload: () => void;
}) {
  const { page, show, reload } = props;
  const { error, save } = useSave();
  return (
    <>
      {error && <p className="error">{error}</p>}
      <CategoryTree
        page={page}
        actions={{
          onAdd: (parent) => {
            show(newCategory(page, parent));
          },
          onEdit: (c) => {
            show({ box: "category", id: c.id, start: c });
          },
          onDelete: (category) => {
            show({ box: "delete", category });
          },
          onMove: (id, parent) => {
            save(
              categoriesChange({
                kind: "move_category",
                id,
                parent,
                index: 0,
              }),
              reload,
            );
          },
        }}
      />
      <LevelsCard levels={page.levels} onChanged={reload} />
    </>
  );
}
