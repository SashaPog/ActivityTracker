import type { CategoriesPage, Category, CategoryRuleDraft } from "../../api";
import type { CategoryDraft } from "./CategoryFields";
import { CategoryDialog } from "./CategoryDialog";
import { ConfirmChange, type Confirmed } from "./ConfirmChange";
import { DeleteCategory } from "./DeleteCategory";
import { RuleDialog } from "./RuleDialog";

/** The box that is open over the screen. */
export type Open =
  | { box: "category"; id: number | null; start: CategoryDraft }
  | { box: "delete"; category: Category }
  /** `periodMs`: what the entry it was opened from has in the shown range. */
  | { box: "rule"; start: CategoryRuleDraft; periodMs?: number }
  | { box: "confirm"; confirmed: Confirmed };

export function CategoryDialogs(props: {
  open: Open;
  page: CategoriesPage;
  onDone: () => void;
  onClose: () => void;
}) {
  const { open, ...rest } = props;
  switch (open.box) {
    case "category":
      return <CategoryDialog id={open.id} start={open.start} {...rest} />;
    case "delete":
      return <DeleteCategory category={open.category} {...rest} />;
    case "rule":
      return (
        <RuleDialog start={open.start} periodMs={open.periodMs} {...rest} />
      );
    case "confirm":
      return <ConfirmChange confirmed={open.confirmed} {...rest} />;
  }
}
