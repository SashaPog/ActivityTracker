import type { CategoriesPage, Category } from "../../api";
import type { CategoryDraft } from "./CategoryFields";
import { CategoryDialog } from "./CategoryDialog";
import { DeleteCategory } from "./DeleteCategory";

/** The box that is open over the screen. */
export type Open =
  | { box: "category"; id: number | null; start: CategoryDraft }
  | { box: "delete"; category: Category };

export function CategoryDialogs(props: {
  open: Open;
  page: CategoriesPage;
  onDone: () => void;
  onClose: () => void;
}) {
  const { open, ...rest } = props;
  if (open.box === "delete")
    return <DeleteCategory category={open.category} {...rest} />;
  return <CategoryDialog id={open.id} start={open.start} {...rest} />;
}
