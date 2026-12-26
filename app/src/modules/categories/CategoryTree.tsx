import { useState, type DragEvent } from "react";
import type { CategoriesPage, Category } from "../../api";
import { canMove, placed } from "./tree";

export interface TreeActions {
  onAdd: (parent: number | null) => void;
  onEdit: (category: Category) => void;
  onDelete: (category: Category) => void;
  onMove: (id: number, parent: number | null) => void;
}

/** The type of the drag data: the id of a dragged category. */
const DRAGGED = "application/x-category";

/** The props that let a dragged category be dropped into `parent`. */
function useDrop(
  categories: Category[],
  onMove: TreeActions["onMove"],
  parent: number | null,
) {
  const [over, setOver] = useState(false);
  return {
    "data-over": over || undefined,
    onDragOver: (e: DragEvent) => {
      if (!e.dataTransfer.types.includes(DRAGGED)) return;
      e.preventDefault();
      setOver(true);
    },
    onDragLeave: () => {
      setOver(false);
    },
    onDrop: (e: DragEvent) => {
      e.preventDefault();
      setOver(false);
      const id = Number(e.dataTransfer.getData(DRAGGED));
      if (canMove(categories, id, parent)) onMove(id, parent);
    },
  };
}

function Row(props: {
  category: Category;
  depth: number;
  page: CategoriesPage;
  actions: TreeActions;
}) {
  const { category, depth, page, actions } = props;
  const drop = useDrop(page.categories, actions.onMove, category.id);
  const { name } = category;
  return (
    <li
      className="cats-row"
      style={{ paddingLeft: `calc(${String(depth)} * var(--space-7))` }}
      draggable
      onDragStart={(e) => {
        e.dataTransfer.setData(DRAGGED, String(category.id));
      }}
      {...drop}
    >
      <i className="cats-swatch" style={{ background: category.color }} />
      <span className="cats-name">{name}</span>
      <span className="settings-hint">
        {page.levels[category.productivity]}
      </span>
      <button
        type="button"
        className="control"
        aria-label={`Add inside ${name}`}
        onClick={() => {
          actions.onAdd(category.id);
        }}
      >
        Add
      </button>
      <button
        type="button"
        className="control"
        aria-label={`Edit ${name}`}
        onClick={() => {
          actions.onEdit(category);
        }}
      >
        Edit
      </button>
      <button
        type="button"
        className="control"
        aria-label={`Delete ${name}`}
        onClick={() => {
          actions.onDelete(category);
        }}
      >
        Delete
      </button>
    </li>
  );
}

export function CategoryTree({
  page,
  actions,
}: {
  page: CategoriesPage;
  actions: TreeActions;
}) {
  const top = useDrop(page.categories, actions.onMove, null);
  return (
    <section className="card settings-card" aria-label="Categories">
      <div className="cats-head">
        <h2 {...top}>Categories</h2>
        <button
          type="button"
          className="control"
          onClick={() => {
            actions.onAdd(null);
          }}
        >
          New category
        </button>
      </div>
      <ul className="cats-list">
        {placed(page.categories).map(({ category, depth }) => (
          <Row
            key={category.id}
            category={category}
            depth={depth}
            page={page}
            actions={actions}
          />
        ))}
      </ul>
      <p className="settings-note">
        Drag a category onto another to move it inside, or onto the heading to
        put it at the top level.
      </p>
    </section>
  );
}
