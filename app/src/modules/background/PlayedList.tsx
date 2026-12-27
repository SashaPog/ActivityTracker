import { statsPlayed, type PlayedRow } from "../../api";
import { useDashboardView } from "../../dashboard/DashboardView";
import { localTime } from "../../dashboard/strip";
import { useRangeQuery } from "../../dashboard/useRangeQuery";
import { formatDuration } from "../../format";
import { MoreList } from "../../shell/MoreList";
import { icons } from "../../shell/icons";
import { letterTile, siteTile, type Tile } from "../../site/badge";
import { SiteTile } from "../../site/SiteTile";

/** Rows shown before "+ N more". */
const SHOWN = 6;

/** A domain gets its site's colored letter, anything else a grey one. */
function tileOf(name: string): Tile {
  if (/^[\w-]+(\.[\w-]+)+$/.test(name)) return siteTile(name);
  return letterTile(name);
}

function Row({ row, day }: { row: PlayedRow; day: boolean }) {
  return (
    <li>
      {day && (
        <span className="played-when">
          {localTime(row.start_ms)} –{" "}
          {row.playing ? "now" : localTime(row.end_ms)}
        </span>
      )}
      <SiteTile tile={tileOf(row.name)} />
      <span className="played-name">
        {row.name}
        {row.title && <span className="label">{row.title}</span>}
      </span>
      <span className="played-kind label">
        {row.watching ? icons.watch : icons.listen}
        {row.watching ? "Watching" : "Listening"}
        {!day && ` · ${String(row.days)} days`}
      </span>
      <span className="played-time">{formatDuration(row.ms)}</span>
    </li>
  );
}

/** What played: the stretches of a day, or the sources of a longer range. */
export function PlayedList({ all = false }: { all?: boolean }) {
  const { kind } = useDashboardView();
  const { value, error } = useRangeQuery(statsPlayed);
  if (value === null) return error && <p className="error">{error}</p>;
  const day = kind === "day";
  const rows = day ? value.stretches : value.sources;
  const shown = all ? rows : rows.slice(0, SHOWN);
  return (
    <>
      <ul className="played" aria-label="What played">
        {shown.map((row) => (
          <Row
            key={`${row.name} ${String(row.start_ms)} ${String(row.watching)} ${row.title ?? ""}`}
            row={row}
            day={day}
          />
        ))}
      </ul>
      {rows.length > shown.length && (
        <MoreList
          label={`+ ${String(rows.length - shown.length)} more`}
          title="In the background"
        >
          <PlayedList all />
        </MoreList>
      )}
    </>
  );
}
