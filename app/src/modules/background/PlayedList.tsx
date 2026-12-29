import { useState } from "react";
import { statsPlayed, type Played, type PlayedRow } from "../../api";
import { useDashboardView } from "../../dashboard/DashboardView";
import { localTime } from "../../dashboard/strip";
import { useRangeQuery } from "../../dashboard/useRangeQuery";
import { formatDuration } from "../../format";
import { MoreList } from "../../shell/MoreList";
import type { Order } from "../../shell/order";
import { OrderChoice } from "../../shell/OrderChoice";
import { Segmented } from "../../shell/Segmented";
import { playedRows, playedViews, type PlayedView } from "./playedViews";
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
  // A stretch has its times; a sum by source has how many days it was on.
  const timed = row.start_ms > 0;
  return (
    <li>
      {timed && (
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
        {row.watching ? "On screen" : "Sound only"}
        {!day && ` · ${String(row.days)} days`}
      </span>
      <span className="played-time">{formatDuration(row.ms)}</span>
    </li>
  );
}

function Rows({ rows, day }: { rows: PlayedRow[]; day: boolean }) {
  return (
    <ul className="played" aria-label="What played">
      {rows.map((row) => (
        <Row
          key={`${row.name} ${String(row.start_ms)} ${String(row.watching)} ${row.title ?? ""}`}
          row={row}
          day={day}
        />
      ))}
    </ul>
  );
}

type Ordering = { order: Order; onOrder: (order: Order) => void };

/** The window: every stretch, by kind, or summed by source. */
function AllPlayed(props: Ordering & { played: Played; day: boolean }) {
  const { played, day, order, onOrder } = props;
  const [view, setView] = useState<PlayedView>(day ? "order" : "grouped");
  return (
    <>
      <div className="list-tools">
        <Segmented
          label="Show"
          options={playedViews(day)}
          value={view}
          onChange={setView}
        />
        <OrderChoice
          order={order}
          onOrder={onOrder}
          timed={day && view !== "grouped"}
        />
      </div>
      <Rows rows={playedRows(played, view, day, order)} day={day} />
    </>
  );
}

/** What played: the stretches of a day, or the sources of a longer range. */
export function PlayedList() {
  const { kind } = useDashboardView();
  const { value, error } = useRangeQuery(statsPlayed);
  const day = kind === "day";
  const [picked, setPicked] = useState<Order | null>(null);
  const order = picked ?? (day ? "newest" : "longest");
  if (value === null) return error && <p className="error">{error}</p>;
  const rows = playedRows(value, day ? "order" : "grouped", day, order);
  if (rows.length === 0) return null;
  const more = rows.length - SHOWN;
  return (
    <>
      <div className="list-filters played-order">
        <OrderChoice order={order} onOrder={setPicked} timed={day} />
      </div>
      <Rows rows={rows.slice(0, SHOWN)} day={day} />
      <MoreList
        label={more > 0 ? `+ ${String(more)} more` : "Split and group"}
        title="In the background"
      >
        <AllPlayed played={value} day={day} order={order} onOrder={setPicked} />
      </MoreList>
    </>
  );
}
