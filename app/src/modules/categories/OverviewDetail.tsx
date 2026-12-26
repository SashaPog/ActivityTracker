import type { CategoriesOverview, CategoriesPage } from "../../api";
import { formatDuration } from "../../format";
import type { Open } from "./CategoryDialogs";
import { cards, groups, type CardKey } from "./overview";
import { OverviewEntry } from "./OverviewEntry";
import { PerDay } from "./PerDay";
import { NEW_RULE } from "./rules";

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
  return (
    <section className="card settings-card" aria-label={card.name}>
      <div className="cats-head">
        <h2>
          {card.name} · {formatDuration(card.ms)}
        </h2>
        {typeof of === "number" && (
          <button
            type="button"
            className="control"
            onClick={() => {
              show({ box: "rule", start: { ...NEW_RULE, category: of } });
            }}
          >
            Add an app or site
          </button>
        )}
      </div>
      {found.length === 0 && (
        <p className="settings-note">Nothing in this period.</p>
      )}
      {found.map((group) => (
        <div key={group.id}>
          {found.length > 1 && <h3>{group.name}</h3>}
          <ul className="cats-list">
            {group.entries.map((entry) => (
              <OverviewEntry
                key={`${entry.kind} ${entry.name}`}
                entry={entry}
                page={page}
                show={show}
              />
            ))}
          </ul>
        </div>
      ))}
      <PerDay days={overview.days} of={of} />
    </section>
  );
}
