import { useState, type SyntheticEvent } from "react";
import { categoriesChange, type CategoriesPage } from "../../api";
import { useSave } from "../../settings/pageState";
import { Dialog, DialogActions } from "../../shell/Dialog";
import {
  CategorySelect,
  LevelSelect,
  type CategoryDraft,
} from "./CategoryFields";

async function saveCategory(id: number | null, draft: CategoryDraft) {
  const { parent, ...fields } = draft;
  if (id === null)
    return categoriesChange({ kind: "add_category", parent, ...fields });
  await categoriesChange({ kind: "edit_category", id, ...fields });
}

/** Also moves an edited category whose parent was changed. */
async function save(
  id: number | null,
  draft: CategoryDraft,
  from: number | null,
) {
  await saveCategory(id, draft);
  if (id !== null && draft.parent !== from)
    await categoriesChange({
      kind: "move_category",
      id,
      parent: draft.parent,
      index: 0,
    });
}

/** Adds a category (`id` null) or changes one. */
export function CategoryDialog(props: {
  id: number | null;
  start: CategoryDraft;
  page: CategoriesPage;
  onDone: () => void;
  onClose: () => void;
}) {
  const { id, start, page, onDone, onClose } = props;
  const [draft, setDraft] = useState(start);
  const saving = useSave();
  const set = (changes: Partial<CategoryDraft>) => {
    setDraft((d) => ({ ...d, ...changes }));
  };
  const submit = (e: SyntheticEvent) => {
    e.preventDefault();
    saving.save(save(id, draft, start.parent), onDone);
  };
  return (
    <Dialog
      title={id === null ? "New category" : "Edit category"}
      onClose={onClose}
    >
      <form onSubmit={submit}>
        <label className="settings-field">
          Name
          <input
            className="control"
            value={draft.name}
            required
            maxLength={80}
            autoFocus
            onChange={(e) => {
              set({ name: e.target.value });
            }}
          />
        </label>
        <label className="settings-inline">
          Color
          <input
            type="color"
            value={draft.color}
            onChange={(e) => {
              set({ color: e.target.value });
            }}
          />
        </label>
        <LevelSelect
          label="Default productivity"
          value={draft.productivity}
          levels={page.levels}
          onChange={(level) => {
            set({ productivity: level ?? draft.productivity });
          }}
        />
        <CategorySelect
          label="Inside"
          value={draft.parent}
          categories={page.categories}
          none="Top level"
          except={id ?? undefined}
          onChange={(parent) => {
            set({ parent });
          }}
        />
        {saving.error && <p className="error">{saving.error}</p>}
        <DialogActions action="Save" onClose={onClose} />
      </form>
    </Dialog>
  );
}
