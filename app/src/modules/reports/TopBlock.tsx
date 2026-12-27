import type { ReportBlock, ReportRow } from "../../api";
import { formatDuration } from "../../format";
import { icons } from "../../shell/icons";
import { SiteTile } from "../../site/SiteTile";
import { letterTile, siteTile, type Tile } from "../../site/badge";
import { Change } from "./Change";

const BLOCKS = {
  browser: { title: "Browser", icon: icons.browser },
  apps: { title: "Apps", icon: icons.apps },
  games: { title: "Games", icon: icons.games },
};

/** A site's color and initial, a lock for Private time, else a letter. */
function tileOf({ kind, name }: ReportRow): Tile {
  if (kind === "private") return { kind: "private" };
  return kind === "site" ? siteTile(name) : letterTile(name);
}

function TopRow({ row, most }: { row: ReportRow; most: number }) {
  // The browsers' own pages come under a name of their own.
  const label = row.name === "(browser)" ? "Browser pages" : row.name;
  return (
    <li>
      <SiteTile tile={tileOf(row)} />
      <span className="report-name" title={label}>
        {label}
      </span>
      <span>{formatDuration(row.ms)}</span>
      <Change ms={row.ms} before={row.before_ms} />
      <span className="report-under">
        <i style={{ width: `${String((row.ms * 100) / most)}%` }} />
      </span>
    </li>
  );
}

/** A block's ten most used of the week, as on the dashboard. */
export function TopBlock({ block }: { block: ReportBlock }) {
  const { title, icon } = BLOCKS[block.block as keyof typeof BLOCKS];
  const most = Math.max(1, ...block.entries.map((r) => r.ms));
  return (
    <section className="report-third" aria-label={`${title} · top 10`}>
      <h2>
        {icon}
        {title} <span className="report-faint">top 10</span>
      </h2>
      {block.entries.length === 0 && (
        <p className="label">Nothing this week.</p>
      )}
      <ul className="report-top">
        {block.entries.map((r) => (
          <TopRow key={r.name} row={r} most={most} />
        ))}
      </ul>
    </section>
  );
}
