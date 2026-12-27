import type { CSSProperties } from "react";
import type { CategoriesOverview, CategoriesPage } from "../../api";
import { formatDuration } from "../../format";
import { icons } from "../../shell/icons";
import type { Open } from "./CategoryDialogs";
import { byKind, cards, groups, type CardKey, type Group } from "./overview";
import { OverviewEntry } from "./OverviewEntry";
import { PerDay } from "./PerDay";
import { NEW_RULE } from "./rules";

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
        <span className="cats-name">{group.name}</span>
        <b className="cats-time">{formatDuration(group.ms)}</b>
      </summary>
      {group.entries.length === 0 && (
        <p className="settings-note">Nothing in this period.</p>
      )}
      {byKind(group).map(([title, entries]) => (
        <div key={title}>
          {title && <h3>{title}</h3>}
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
        </div>
      ))}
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
      {groups(page, overview, of).map((group) => (
        <GroupBox key={group.id} group={group} page={page} show={show} />
      ))}
      <PerDay
        days={overview.days}
        of={of}
        color={card.color ?? "var(--track-strong)"}
      />
    </section>
  );
}
