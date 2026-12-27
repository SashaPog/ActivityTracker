import { useState } from "react";
import type { CategoriesPage, CategoryEntry } from "../../api";
import { formatDuration } from "../../format";
import { siteTile, type Tile } from "../../site/badge";
import { SiteTile } from "../../site/SiteTile";
import type { Open } from "./CategoryDialogs";
import { ruleFor } from "./entries";
import { moveDraft } from "./overview";
import { ruleCondition, toDraft } from "./rules";

/** Most pages or titles listed under an entry. */
const PAGES = 20;

function tileOf(entry: CategoryEntry): Tile {
  if (entry.kind === "site") return siteTile(entry.name);
  if (entry.kind === "private") return { kind: "private" };
  return { kind: "letter", letter: entry.name.slice(0, 1).toUpperCase() };
}

/** Why an entry is where it is: its rules, each of which can be edited. */
function Why(props: {
  entry: CategoryEntry;
  page: CategoriesPage;
  show: (open: Open) => void;
}) {
  const { entry, page, show } = props;
  if (entry.kind === "alias")
    return <span className="settings-hint">set on the alias, in Privacy</span>;
  if (entry.kind === "private")
    return <span className="settings-hint">no details are kept</span>;
  const rules = page.rules.filter((r) => entry.rules.includes(r.id));
  if (rules.length === 0)
    return <span className="settings-hint">no rule yet</span>;
  return rules.map((rule) => (
    <button
      key={rule.id}
      type="button"
      className="control"
      title="Edit this rule"
      onClick={() => {
        show({ box: "rule", start: toDraft(rule) });
      }}
    >
      {ruleCondition(rule)}
    </button>
  ));
}

export function OverviewEntry(props: {
  entry: CategoryEntry;
  page: CategoriesPage;
  show: (open: Open) => void;
}) {
  const { entry, page, show } = props;
  const [open, setOpen] = useState(false);
  const named = entry.kind === "app" || entry.kind === "site";
  return (
    <li>
      <div className="cats-row cats-entry">
        <span className="cats-what">
          <SiteTile tile={tileOf(entry)} />
          <span className="cats-name">{entry.name}</span>
        </span>
        <span className="cats-why">
          <Why entry={entry} page={page} show={show} />
        </span>
        <span className="cats-time">{formatDuration(entry.ms)}</span>
        <span className="cats-actions">
          {entry.pages.length > 0 && (
            <button
              type="button"
              className="control"
              aria-expanded={open}
              aria-label={`Pages of ${entry.name}`}
              onClick={() => {
                setOpen(!open);
              }}
            >
              {entry.kind === "site" ? "Pages" : "Titles"}
            </button>
          )}
          {named && (
            <button
              type="button"
              className="control"
              aria-label={`Move ${entry.name}`}
              onClick={() => {
                const start = moveDraft(page, ruleFor(entry), entry.category);
                show({ box: "rule", start, periodMs: entry.ms });
              }}
            >
              Move…
            </button>
          )}
        </span>
      </div>
      {open && (
        <ul className="cats-list cats-pages">
          {entry.pages.slice(0, PAGES).map((p) => (
            <li key={`${p.url ?? ""} ${p.title}`} className="cats-row">
              <span className="cats-name" title={p.url ?? undefined}>
                {p.title || p.url}
              </span>
              <span className="cats-time">{formatDuration(p.ms)}</span>
            </li>
          ))}
        </ul>
      )}
    </li>
  );
}
