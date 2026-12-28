import type { CategoriesPage, CategoryEntry } from "../../api";
import type { Open } from "./CategoryDialogs";
import { OverviewEntry } from "./OverviewEntry";

export function EntryList(props: {
  entries: CategoryEntry[];
  page: CategoriesPage;
  show: (open: Open) => void;
}) {
  const { entries, page, show } = props;
  return (
    <ul className="cats-list">
      {entries.map((entry) => (
        <OverviewEntry
          key={`${entry.kind} ${entry.value} ${entry.name}`}
          entry={entry}
          page={page}
          show={show}
        />
      ))}
    </ul>
  );
}
