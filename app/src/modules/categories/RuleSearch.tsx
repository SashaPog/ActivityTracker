import { categoriesSearch, type CategoriesPage } from "../../api";
import { HistoryBox } from "../../settings/HistoryBox";
import type { Picked } from "./entries";
import { EntryRow } from "./EntryRow";

/** The search in the recorded history: a pick fills in the rule. */
export function RuleSearch(props: {
  page: CategoriesPage;
  onPick: (picked: Picked) => void;
}) {
  const { page, onPick } = props;
  return (
    <HistoryBox search={categoriesSearch}>
      {(found, clear) => (
        <ul className="cats-list">
          {found.map(({ entry, found_in }) => (
            <EntryRow
              // One app or site has a row for each category it is in.
              key={`${entry.kind} ${entry.value} ${String(entry.category)}`}
              entry={entry}
              page={page}
              foundIn={found_in}
              onPick={(picked) => {
                onPick(picked);
                clear();
              }}
            />
          ))}
        </ul>
      )}
    </HistoryBox>
  );
}
