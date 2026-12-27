import { useState } from "react";
import { statsPlayed, type PlayedRow } from "../../api";
import { useDashboardView } from "../../dashboard/DashboardView";
import { localTime } from "../../dashboard/strip";
import { useRangeQuery } from "../../dashboard/useRangeQuery";
import { formatDuration } from "../../format";
import { icons } from "../../shell/icons";
import { siteTile, type Tile } from "../../site/badge";
import { SiteTile } from "../../site/SiteTile";

/** Rows shown before "+ N more". */
const SHOWN = 6;

/** A domain gets its site's colored letter, anything else a grey one. */
function tileOf(name: string): Tile {
  if (/^[\w-]+(\.[\w-]+)+$/.test(name)) return siteTile(name);
  return { kind: "letter", letter: name.slice(0, 1).toUpperCase() };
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
export function PlayedList() {
  const { kind } = useDashboardView();
  const { value, error } = useRangeQuery(statsPlayed);
  const [all, setAll] = useState(false);
  if (value === null) return error && <p className="error">{error}</p>;
  const day = kind === "day";
  const rows = day ? value.stretches : value.sources;
  return (
    <>
      <ul className="played" aria-label="What played">
        {rows.slice(0, all ? rows.length : SHOWN).map((row) => (
          <Row
            key={`${row.name} ${String(row.start_ms)} ${String(row.watching)} ${row.title ?? ""}`}
            row={row}
            day={day}
          />
        ))}
      </ul>
      {!all && rows.length > SHOWN && (
        <button
          type="button"
          className="control"
          onClick={() => {
            setAll(true);
          }}
        >
          + {rows.length - SHOWN} more
        </button>
      )}
    </>
  );
}
