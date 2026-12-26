import { useState, type SyntheticEvent } from "react";
import {
  categoriesChange,
  type CategoriesPage,
  type Category,
  type CategoryChange,
} from "../../api";
import { useSave } from "../../settings/pageState";
import { Dialog, DialogActions } from "../../shell/Dialog";
import { CategorySelect } from "./CategoryFields";
import { PreviewList } from "./PreviewList";

/** Asks where the time of a deleted category goes, and shows what moves. */
export function DeleteCategory(props: {
  category: Category;
  page: CategoriesPage;
  onDone: () => void;
  onClose: () => void;
}) {
  const { category, page, onDone, onClose } = props;
  const [to, setTo] = useState(category.parent);
  const { error, save } = useSave();
  const change: CategoryChange = {
    kind: "delete_category",
    id: category.id,
    to,
  };
  const submit = (e: SyntheticEvent) => {
    e.preventDefault();
    save(categoriesChange(change), onDone);
  };
  return (
    <Dialog title={`Delete ${category.name}?`} onClose={onClose}>
      <form onSubmit={submit}>
        <CategorySelect
          label="Where does its time go?"
          value={to}
          categories={page.categories.filter((c) => c.id !== category.id)}
          none="Without category"
          onChange={setTo}
        />
        <PreviewList change={change} page={page} />
        <p className="settings-note">
          Its sub-categories move one level up. Deleting cannot be undone.
        </p>
        {error && <p className="error">{error}</p>}
        <DialogActions action="Delete" onClose={onClose} careful />
      </form>
    </Dialog>
  );
}
