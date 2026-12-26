import { useState } from "react";
import "../../settings/settings.css";
import "./categories.css";
import { CategoryDialogs, type Open } from "./CategoryDialogs";
import { TreePart } from "./TreePart";
import { useCategories } from "./useCategories";

/** What each piece of time was, and how useful it was (SPEC §9.5). */
export function CategoriesScreen() {
  const { page, error, reload } = useCategories();
  const [open, setOpen] = useState<Open | null>(null);
  if (page === null)
    return error === null ? null : <p className="error">{error}</p>;
  const close = () => {
    setOpen(null);
  };
  return (
    <>
      <header className="topbar">
        <div className="topbar-title">
          <h1>Categories</h1>
        </div>
      </header>
      {error && <p className="error">{error}</p>}
      <TreePart page={page} show={setOpen} reload={reload} />
      {open && (
        <CategoryDialogs
          open={open}
          page={page}
          onDone={() => {
            close();
            reload();
          }}
          onClose={close}
        />
      )}
    </>
  );
}
