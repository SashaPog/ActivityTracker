import { useState } from "react";
import type { CategoriesPage, CategoryEntry } from "../../api";
import { holds } from "../../shell/lists";
import { SearchBox } from "../../shell/ListTools";
import { Segmented } from "../../shell/Segmented";
import type { Open } from "./CategoryDialogs";
import { EntryList } from "./EntryList";
import { KINDS, kindOf, type Kind } from "./overview";

/** A whole list in its window: by kind and by name, the most time first. */
export function EntryBrowser(props: {
  entries: CategoryEntry[];
  page: CategoriesPage;
  show: (open: Open) => void;
}) {
  const { entries, page, show } = props;
  const [kind, setKind] = useState<Kind | "all">("all");
  const [text, setText] = useState("");
  const kinds = KINDS.filter(([k]) => entries.some((e) => kindOf(e) === k));
  const found = entries
    .filter((e) => kind === "all" || kindOf(e) === kind)
    .filter((e) => holds(text, e.name, e.value))
    .sort((a, b) => b.ms - a.ms);
  return (
    <>
      <div className="list-tools">
        <Segmented<Kind | "all">
          label="Kind"
          options={[["all", "All"], ...kinds.map(([k, m]) => [k, m] as const)]}
          value={kind}
          onChange={setKind}
        />
        <SearchBox
          label="Search the list"
          placeholder="Search by name"
          value={text}
          onChange={setText}
        />
      </div>
      {found.length === 0 && <p>Nothing like that here.</p>}
      <EntryList entries={found} page={page} show={show} />
    </>
  );
}
