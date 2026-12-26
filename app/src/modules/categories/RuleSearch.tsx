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
          {found.map((entry) => (
            <EntryRow
              key={`${entry.kind} ${entry.value}`}
              entry={entry}
              page={page}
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
