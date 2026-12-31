import { drawn } from "../../site/color";
import { useState, type DragEvent } from "react";
import type { CategoriesPage, Category } from "../../api";
import { formatDuration } from "../../format";
import { icons } from "../../shell/icons";
import { Tag } from "../../shell/Tag";
import { DRAGGED_ENTRY, type Picked } from "./entries";
import { RowMenu } from "./RowMenu";
import { canMove, placed } from "./tree";
import { useWeekTimes } from "./useWeekTimes";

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
  ms: number;
}) {
  const { category, depth, page, actions, ms } = props;
  const into = useDrop(page.categories, actions, category.id);
  const { name, id, productivity } = category;
  return (
    <li
      className="cats-row cats-node"
      style={{
        paddingLeft: `calc(var(--space-2) + ${String(depth)} * var(--space-6))`,
      }}
      draggable
      onDragStart={(e) => {
        e.dataTransfer.setData(DRAGGED, String(id));
      }}
      {...into}
    >
      <span className="cats-handle">{icons.drag}</span>
      <i
        className="cats-swatch"
        style={{ background: drawn(category.color) }}
      />
      <span className="cats-name">{name}</span>
      <Tag color={`var(--level-${String(productivity)})`}>
        {page.levels[productivity]}
      </Tag>
      <span className="cats-time">{formatDuration(ms)}</span>
      <RowMenu
        label={`${name} options`}
        items={[
          [
            "Add inside",
            () => {
              actions.onAdd(id);
            },
          ],
          [
            "Edit",
            () => {
              actions.onEdit(category);
            },
          ],
          [
            "Delete…",
            () => {
              actions.onDelete(category);
            },
          ],
        ]}
      />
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
  const times = useWeekTimes(page);
  return (
    <section className="card settings-card" aria-label="Categories">
      <div className="table-head cats-head">
        <h2 {...top}>Categories</h2>
        <span className="settings-hint">time this week</span>
        <span className="grow" />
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
          {icons.plus}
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
            ms={times.get(category.id) ?? 0}
          />
        ))}
      </ul>
      <p className="settings-note">
        Drag a category onto another to move it inside, or onto the heading to
        put it at the top level. Drop an app or a site from the right to make a
        rule.
      </p>
    </section>
  );
}
