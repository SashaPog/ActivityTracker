import { drawn } from "../../site/color";
import { use, useState } from "react";
import type {
  CategoriesOverview,
  CategoriesPage,
  CategoryEntry,
} from "../../api";
import { formatDuration, percentShares } from "../../format";
import { RangeContext, type ShownRange } from "../../shell/RangeContext";
import { ShortList } from "../../shell/ShortList";
import { Tag } from "../../shell/Tag";
import { SiteTile } from "../../site/SiteTile";
import "../../shell/table.css";
import { tileOf } from "./entries";
import { atLevel } from "./productivity";
import { categoryName } from "./tree";
import { NoTime, PartLoading } from "./PartState";
import { useShownOverview } from "./useOverview";

type Row = ReturnType<typeof atLevel>[number];

function Cards(props: {
  page: CategoriesPage;
  overview: CategoriesOverview;
  chosen: number;
  onChoose: (level: number) => void;
}) {
  const { page, overview, chosen, onChoose } = props;
  const shares = percentShares(overview.levels);
  return (
    <div className="cats-cards cats-levels">
      {page.levels.map((name, level) => (
        <button
          key={level}
          type="button"
          className="cats-card framed"
          aria-pressed={level === chosen}
          onClick={() => {
            onChoose(level);
          }}
        >
          <span className="cats-row">
            <i
              className="cats-swatch"
              style={{ background: `var(--level-${String(level)})` }}
            />
            <span className="cats-name">{name}</span>
            <span className="settings-hint">{shares[level] ?? 0} %</span>
          </span>
          <b>{formatDuration(overview.levels[level] ?? 0)}</b>
        </button>
      ))}
    </div>
  );
}

function Category(props: { page: CategoriesPage; entry: CategoryEntry }) {
  const { page, entry } = props;
  const found = page.categories.find((c) => c.id === entry.category);
  return (
    <Tag color={found && drawn(found.color)}>
      {categoryName(page.categories, entry.category)}
    </Tag>
  );
}

function Rows({ page, rows }: { page: CategoriesPage; rows: Row[] }) {
  return (
    <table className="data-table">
      <thead>
        <tr>
          <th>App or site</th>
          <th>Category</th>
          <th>Time at this level</th>
        </tr>
      </thead>
      <tbody>
        {rows.map(({ entry, ms }) => (
          <tr key={`${entry.kind} ${entry.value} ${entry.name}`}>
            <td>
              <span className="cats-row">
                <SiteTile tile={tileOf(entry)} />
                {entry.name}
              </span>
            </td>
            <td>
              <Category page={page} entry={entry} />
            </td>
            <td>{formatDuration(ms)}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

function Shown({ page, shown }: { page: CategoriesPage; shown: ShownRange }) {
  const { value, error } = useShownOverview(shown.range, page);
  const [chosen, setChosen] = useState(0);
  if (value === null)
    return error === null ? <PartLoading /> : <p className="error">{error}</p>;
  if (value.entries.length === 0) return <NoTime />;
  const rows = atLevel(value.entries, chosen);
  const name = page.levels[chosen] ?? "";
  return (
    <>
      <Cards
        page={page}
        overview={value}
        chosen={chosen}
        onChoose={setChosen}
      />
      <section className="card settings-card" aria-label={name}>
        <h2>{name}</h2>
        {rows.length === 0 && (
          <p className="settings-note">Nothing in this period.</p>
        )}
        {rows.length > 0 && (
          <ShortList
            // A new level starts its own window and search.
            key={chosen}
            items={rows}
            words={(r) => [r.entry.name]}
            title={name}
          >
            {(found) => <Rows page={page} rows={found} />}
          </ShortList>
        )}
      </section>
    </>
  );
}

/** What was at each productivity level (SPEC §9.5). */
export function ProductivityPart({ page }: { page: CategoriesPage }) {
  const shown = use(RangeContext);
  return shown && <Shown page={page} shown={shown} />;
}
