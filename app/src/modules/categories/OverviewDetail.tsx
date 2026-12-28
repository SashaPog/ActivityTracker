import type { CSSProperties } from "react";
import type {
  CategoriesOverview,
  CategoriesPage,
  CategoryEntry,
} from "../../api";
import { formatDuration } from "../../format";
import { icons } from "../../shell/icons";
import { MoreList } from "../../shell/MoreList";
import type { Open } from "./CategoryDialogs";
import { EntryBrowser } from "./EntryBrowser";
import { EntryList } from "./EntryList";
import {
  cards,
  groups,
  kindCounts,
  type CardKey,
  type Group,
} from "./overview";
import { PerDay } from "./PerDay";
import { NEW_RULE } from "./rules";

/** How many entries stand on the page; the rest are in a window. */
const FIRST = 5;

type ListProps = {
  entries: CategoryEntry[];
  page: CategoriesPage;
  show: (open: Open) => void;
};

/** "All N": every entry, in a window with tabs and a search. */
function WholeList(props: ListProps & { name: string }) {
  const { name, ...list } = props;
  const count = list.entries.length;
  return (
    <MoreList
      label={`All ${String(count)}: search and filter`}
      title={`${name} · ${kindCounts(list.entries)}`}
    >
      <EntryBrowser {...list} />
    </MoreList>
  );
}

/** One category's own time and what it is made of; it can be folded. */
function GroupBox(props: {
  group: Group;
  page: CategoriesPage;
  show: (open: Open) => void;
}) {
  const { group, page, show } = props;
  const color = group.color ?? "var(--track-strong)";
  return (
    <details
      open
      className="cats-group"
      style={{ "--cat": color } as CSSProperties}
    >
      <summary>
        <span className="cats-name">
          {group.name}{" "}
          <span className="settings-hint">{kindCounts(group.entries)}</span>
        </span>
        <b className="cats-time">{formatDuration(group.ms)}</b>
      </summary>
      {group.entries.length === 0 && (
        <p className="settings-note">Nothing in this period.</p>
      )}
      <EntryList
        entries={group.entries.slice(0, FIRST)}
        page={page}
        show={show}
      />
      {group.entries.length > FIRST && (
        <WholeList
          name={group.name}
          entries={group.entries}
          page={page}
          show={show}
        />
      )}
    </details>
  );
}

/** What the chosen card holds, and its time day by day. */
export function OverviewDetail(props: {
  page: CategoriesPage;
  overview: CategoriesOverview;
  of: CardKey;
  show: (open: Open) => void;
}) {
  const { page, overview, of, show } = props;
  const card = cards(page, overview).find((c) => c.key === of);
  if (card === undefined) return null;
  const found = groups(page, overview, of);
  const all = found.flatMap((g) => g.entries);
  return (
    <section className="card settings-card" aria-label={card.name}>
      <div className="cats-head">
        <h2 className="cats-title">
          <i
            className="cats-swatch"
            style={{ background: card.color ?? "var(--track-strong)" }}
          />
          {card.name}
          <span className="settings-hint">{formatDuration(card.ms)}</span>
        </h2>
        {typeof of === "number" && (
          <button
            type="button"
            className="control primary cats-add"
            onClick={() => {
              show({ box: "rule", start: { ...NEW_RULE, category: of } });
            }}
          >
            {icons.plus}
            Add rule
          </button>
        )}
      </div>
      <div className="cats-entry cats-columns" aria-hidden="true">
        <span>App or site</span>
        <span>Why it is here</span>
        <span>Time</span>
      </div>
      {found.map((group) => (
        <GroupBox key={group.id} group={group} page={page} show={show} />
      ))}
      {found.length > 1 && all.length > FIRST && (
        <WholeList name={card.name} entries={all} page={page} show={show} />
      )}
      <PerDay
        days={overview.days}
        of={of}
        color={card.color ?? "var(--track-strong)"}
      />
    </section>
  );
}
