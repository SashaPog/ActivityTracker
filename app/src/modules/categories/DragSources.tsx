import type { CategoriesPage } from "../../api";
import type { Picked } from "./entries";
import { EntryRow } from "./EntryRow";
import { RuleSearch } from "./RuleSearch";
import { useUncategorized } from "./useUncategorized";

/** How many entries without a category stand next to the tree. */
const SHOWN = 10;

/** Apps and sites to drag onto a category of the tree. */
export function DragSources(props: {
  page: CategoriesPage;
  onPick: (picked: Picked) => void;
}) {
  const { page, onPick } = props;
  const { value, error } = useUncategorized(page);
  return (
    <section className="card settings-card" aria-label="Drag onto a category">
      <h2>Drag onto a category</h2>
      <p className="settings-note">
        Or click one to make its rule. Search for one that already has a
        category.
      </p>
      <RuleSearch page={page} onPick={onPick} />
      <ul className="cats-list">
        {value?.slice(0, SHOWN).map((entry) => (
          <EntryRow
            key={`${entry.kind} ${entry.value}`}
            entry={entry}
            page={page}
            onPick={onPick}
          />
        ))}
      </ul>
      {error && <p className="error">{error}</p>}
    </section>
  );
}
