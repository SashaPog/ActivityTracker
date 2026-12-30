import { useState, type ReactNode } from "react";
import type { CategoriesPage, CategoryEntry, CategoryPage } from "../../api";
import { formatDuration } from "../../format";
import { SiteTile } from "../../site/SiteTile";
import { Tag } from "../../shell/Tag";
import { dragged, ruleFor, tileOf, type Picked } from "./entries";
import { categoryName } from "./tree";

/** Most pages of a site that are listed under it. */
const PAGES = 8;

/** The pages of a site: each can be picked or dragged on its own. */
function Pages({
  pages,
  onPick,
}: {
  pages: CategoryPage[];
  onPick: (picked: Picked) => void;
}) {
  return (
    <ul className="cats-list cats-pages">
      {pages.slice(0, PAGES).map((p) => {
        const url = p.url ?? "";
        const picked: Picked = { match_type: "url_prefix", pattern: url };
        return (
          <li key={url} {...dragged(picked)}>
            <button
              type="button"
              className="control cats-name"
              title={url}
              onClick={() => {
                onPick(picked);
              }}
            >
              {p.title || url}
            </button>
          </li>
        );
      })}
    </ul>
  );
}

/** An app or a site with its time: picked by a click, or dragged. */
export function EntryRow(props: {
  entry: CategoryEntry;
  page: CategoriesPage;
  onPick: (picked: Picked) => void;
  /** What stands before the name. */
  lead?: ReactNode;
  /** The title or address a search found it by, if not by its name. */
  foundIn?: string | null;
}) {
  const { entry, page, onPick, lead, foundIn } = props;
  const [open, setOpen] = useState(false);
  const pages =
    entry.kind === "site" ? entry.pages.filter((p) => p.url !== null) : [];
  return (
    <li>
      <div className="cats-row" {...dragged(ruleFor(entry))}>
        {lead}
        <SiteTile tile={tileOf(entry)} />
        <button
          type="button"
          className="cats-entry-name cats-name"
          onClick={() => {
            onPick(ruleFor(entry));
          }}
        >
          {entry.name}
          {foundIn && (
            <span className="cats-found" title={foundIn}>
              Found in: {foundIn}
            </span>
          )}
        </button>
        {entry.category !== null && (
          <Tag>{categoryName(page.categories, entry.category)}</Tag>
        )}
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
      {open && <Pages pages={pages} onPick={onPick} />}
    </li>
  );
}
