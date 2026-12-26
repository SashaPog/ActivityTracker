import type { SyntheticEvent } from "react";
import {
  categoriesChange,
  type CategoriesPage,
  type CategoryChange,
} from "../../api";
import { useSave } from "../../settings/pageState";
import { Dialog, DialogActions } from "../../shell/Dialog";
import { PreviewList } from "./PreviewList";

/** A change that needs only a yes, after what it would move. */
export interface Confirmed {
  title: string;
  action: string;
  change: CategoryChange;
}

export function ConfirmChange(props: {
  confirmed: Confirmed;
  page: CategoriesPage;
  onDone: () => void;
  onClose: () => void;
}) {
  const { confirmed, page, onDone, onClose } = props;
  const { error, save } = useSave();
  const submit = (e: SyntheticEvent) => {
    e.preventDefault();
    save(categoriesChange(confirmed.change), onDone);
  };
  return (
    <Dialog title={confirmed.title} onClose={onClose}>
      <form onSubmit={submit}>
        <PreviewList change={confirmed.change} page={page} />
        {error && <p className="error">{error}</p>}
        <DialogActions action={confirmed.action} onClose={onClose} careful />
      </form>
    </Dialog>
  );
}
