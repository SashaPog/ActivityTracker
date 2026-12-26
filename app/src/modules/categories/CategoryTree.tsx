import { useState, type DragEvent } from "react";
import type { CategoriesPage, Category } from "../../api";
import { DRAGGED_ENTRY, type Picked } from "./entries";
import { canMove, placed } from "./tree";

export interface TreeActions {
  onAdd: (parent: number | null) => void;
  onDefaultColors: () => void;
  onEdit: (category: Category) => void;
  onDelete: (category: Category) => void;
  onMove: (id: number, parent: number | null) => void;
  /** An app, a site or a page was dropped on a category. */
  onDropRule: (picked: Picked, category: number) => void;
}

/** The type of the drag data: the id of a dragged category. */
const DRAGGED = "application/x-category";

/** What was dropped on `parent`: a category to move, or an entry. */
function drop(
  e: DragEvent,
  categories: Category[],
  actions: TreeActions,
  parent: number | null,
) {
  const entry = e.dataTransfer.getData(DRAGGED_ENTRY);
  if (entry !== "") {
    if (parent !== null)
      actions.onDropRule(JSON.parse(entry) as Picked, parent);
    return;
  }
  const id = Number(e.dataTransfer.getData(DRAGGED));
  if (canMove(categories, id, parent)) actions.onMove(id, parent);
}

/** The props that let something be dropped into `parent`. */
function useDrop(
  categories: Category[],
  actions: TreeActions,
  parent: number | null,
) {
  const [over, setOver] = useState(false);
  const takes = (type: string) =>
    type === DRAGGED || (type === DRAGGED_ENTRY && parent !== null);
  return {
    "data-over": over || undefined,
    onDragOver: (e: DragEvent) => {
      if (!e.dataTransfer.types.some(takes)) return;
      e.preventDefault();
      setOver(true);
    },
    onDragLeave: () => {
      setOver(false);
    },
    onDrop: (e: DragEvent) => {
      e.preventDefault();
      setOver(false);
      drop(e, categories, actions, parent);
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
  const into = useDrop(page.categories, actions, category.id);
  const { name } = category;
  return (
    <li
      className="cats-row"
      style={{ paddingLeft: `calc(${String(depth)} * var(--space-7))` }}
      draggable
      onDragStart={(e) => {
        e.dataTransfer.setData(DRAGGED, String(category.id));
      }}
      {...into}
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
  const top = useDrop(page.categories, actions, null);
  return (
    <section className="card settings-card" aria-label="Categories">
      <div className="cats-head">
        <h2 {...top}>Categories</h2>
        <span className="settings-inline">
          <button
            type="button"
            className="control"
            onClick={actions.onDefaultColors}
          >
            Default colors
          </button>
          <button
            type="button"
            className="control"
            onClick={() => {
              actions.onAdd(null);
            }}
          >
            New category
          </button>
        </span>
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
