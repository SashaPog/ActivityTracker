import { useState } from "react";
import {
  categoriesSearch,
  type CategoriesPage,
  type CategoryEntry,
  type CategoryRuleDraft,
} from "../../api";
import { formatDuration } from "../../format";
import { HistoryBox } from "../../settings/HistoryBox";
import { categoryName } from "./tree";

/** What a pick fills in. */
export type Picked = Pick<CategoryRuleDraft, "match_type" | "pattern">;

/** Most pages of a site that are listed under it. */
const PAGES = 8;

function Hit(props: {
  entry: CategoryEntry;
  page: CategoriesPage;
  onPick: (picked: Picked) => void;
}) {
  const { entry, page, onPick } = props;
  const [open, setOpen] = useState(false);
  const site = entry.kind === "site";
  const pages = site ? entry.pages.filter((p) => p.url !== null) : [];
  return (
    <li>
      <div className="cats-row">
        <button
          type="button"
          className="control cats-name"
          onClick={() => {
            onPick({
              match_type: site ? "domain" : "app",
              pattern: entry.value,
            });
          }}
        >
          {entry.name}
        </button>
        <span className="settings-hint">
          {categoryName(page.categories, entry.category)}
        </span>
        <span className="cats-time">{formatDuration(entry.ms)}</span>
        {pages.length > 0 && (
          <button
            type="button"
            className="control"
            aria-expanded={open}
            aria-label={`Pages of ${entry.name}`}
            onClick={() => {
              setOpen(!open);
            }}
          >
            Pages
          </button>
        )}
      </div>
      {open && (
        <ul className="cats-list cats-pages">
          {pages.slice(0, PAGES).map((p) => (
            <li key={p.url}>
              <button
                type="button"
                className="control cats-name"
                title={p.url ?? undefined}
                onClick={() => {
                  onPick({ match_type: "url_prefix", pattern: p.url ?? "" });
                }}
              >
                {p.title || p.url}
              </button>
            </li>
          ))}
        </ul>
      )}
    </li>
  );
}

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
            <Hit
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
