import { useMemo, useState, type ReactNode } from "react";
import {
  statsBlockDetail,
  type Block,
  type Detail,
  type TopEntry,
} from "../api";
import { formatDuration } from "../format";
import { icons } from "../shell/icons";
import {
  DETAIL_PAGE,
  detailRows,
  searchedDetail,
  expandable,
  foldShort,
  type DetailRow,
} from "./detail";
import { CardError, useCard, useDashboardView } from "./DashboardView";
import { detailWithLive } from "./live";
import { NowPill, nowClass } from "./NowPill";
import { MoreList } from "../shell/MoreList";
import { Searched } from "../shell/Searched";
import { Nothing } from "./Nothing";
import { GameSessions } from "./GameSessions";
import { FILTER_LIMIT, inState } from "./stateFilter";
import type { CardQuery } from "./useCardStats";

/** A duration, with seconds when the dashboard setting is on (4.10.1). */
const fmt = (ms: number, seconds: boolean) => formatDuration(ms, { seconds });

/** What the top entry holds, `limit` rows: a site's pages or an app's titles. */
function childrenQuery(
  block: Block,
  { id, key }: Pick<TopEntry, "id" | "key">,
  limit: number,
): CardQuery<Detail, Detail> {
  return {
    fetch: (range, until) =>
      statsBlockDetail({
        range,
        until_ms: until,
        block,
        key,
        limit,
      }),
    rangeTo: (d) => d.range.to_ms,
    combine: (d, live) => detailWithLive(d, live, { block, parent: id }),
  };
}

/** One top entry; expandable ones open to their children. */
export function DetailedRow(props: {
  block: Block;
  entry: TopEntry;
  label: string;
  tile: ReactNode;
  pct: number;
  /**
   * Set when this row is the one in front: the page in front below it (or
   * `null`); `undefined` for other rows.
   */
  nowPage: string | null | undefined;
  /** Its titles or pages are not listed (task F.1.14). */
  oneRow: boolean;
  onOneRow: (on: boolean) => void;
}) {
  const { block, entry, label, tile, pct, nowPage, oneRow, onOneRow } = props;
  const [open, setOpen] = useState(false);
  const isNow = nowPage !== undefined;
  const games = block === "games";
  const canOpen = games || expandable(entry.key);
  const parts = entry.key.type === "site" ? "pages" : "window titles";
  const noun = games ? "sessions" : parts;
  return (
    <li>
      <div className={isNow ? "row-box now" : "row-box"}>
        <div className="top-row">
          <Leading
            canOpen={canOpen}
            open={open}
            oneRow={oneRow}
            label={label}
            noun={noun}
            onToggle={() => {
              setOpen((o) => !o);
            }}
            onSplit={() => {
              onOneRow(false);
              setOpen(true);
            }}
          />
          {tile}
          <span className="top-name" title={label}>
            {label}
          </span>
          {isNow && <NowPill />}
          <RowTime block={block} entry={entry} />
        </div>
        <div className="top-bar">
          <span style={{ width: `${String(pct)}%` }} />
        </div>
      </div>
      {open && (
        <Opened
          block={block}
          entry={entry}
          label={label}
          oneRow={oneRow}
          nowPage={nowPage ?? null}
          onOneRow={onOneRow}
        />
      )}
    </li>
  );
}

/** A row's time: the used time, and for a game how much of it was played. */
function RowTime({ block, entry }: { block: Block; entry: TopEntry }) {
  const { seconds, only } = useDashboardView();
  return (
    <span className="top-time">
      {fmt(entry.used_ms, seconds)}
      {block === "games" && !only && (
        <span className="detail-afk detail-played">
          played {fmt(entry.active_ms, seconds)}
        </span>
      )}
    </span>
  );
}

/** Under an opened row: a game's sessions, else its pages or titles. */
function Opened(props: {
  block: Block;
  entry: TopEntry;
  label: string;
  oneRow: boolean;
  nowPage: string | null;
  onOneRow: (on: boolean) => void;
}) {
  const { block, entry, label, oneRow, nowPage, onOneRow } = props;
  if (block === "games") return <GameSessions name={label} />;
  if (oneRow) return null;
  return (
    <Children
      block={block}
      entry={entry}
      label={label}
      nowPage={nowPage}
      onJoin={() => {
        onOneRow(true);
      }}
    />
  );
}

/**
 * In front of a row: the arrow that opens it, the button that lists its
 * parts again when it is kept as one row, or nothing.
 */
function Leading(props: {
  canOpen: boolean;
  open: boolean;
  oneRow: boolean;
  label: string;
  noun: string;
  onToggle: () => void;
  onSplit: () => void;
}) {
  const { canOpen, open, oneRow, label, noun } = props;
  if (!canOpen) return <span className="expand-space" />;
  if (oneRow) {
    const text = `List the ${noun} of ${label} again`;
    return (
      <button
        type="button"
        className="expand"
        aria-label={text}
        title={text}
        onClick={props.onSplit}
      >
        ＋
      </button>
    );
  }
  return (
    <button
      type="button"
      className="expand"
      aria-expanded={open}
      aria-label={`${open ? "Hide" : "Show"} ${noun} of ${label}`}
      onClick={props.onToggle}
    >
      {icons.next}
    </button>
  );
}

/** A site's pages/videos or an app's window titles. */
function Children(props: {
  block: Block;
  entry: TopEntry;
  label: string;
  /** The page in front, when the parent is the row in front. */
  nowPage: string | null;
  /** Keeps the entry as one row. */
  onJoin: () => void;
  /** All of them, in their window. */
  all?: boolean;
  /** What is typed in that window. */
  search?: string;
}) {
  const { block, entry, label, nowPage, onJoin, all = false } = props;
  const { search = "" } = props;
  const { only } = useDashboardView();
  const limit = all ? FILTER_LIMIT : DETAIL_PAGE;
  const asked = only ? FILTER_LIMIT : limit;
  const { id, key } = entry;
  const query = useMemo(
    () => childrenQuery(block, { id, key }, asked),
    [block, id, key, asked],
  );
  const { value, error } = useCard(query, {
    extra: `${entry.id}:${String(asked)}`,
  });
  if (value === null) return <CardError error={error} />;
  const filtered = searchedDetail(inState(value, only), search);
  const data = { ...filtered, entries: filtered.entries.slice(0, limit) };
  const rows = detailRows(data);
  if (rows.length === 0) {
    return (
      <Nothing
        search={search}
        empty="Nothing stored below this."
        className="label detail-children"
      />
    );
  }
  return (
    <div className="detail-children">
      <ChildRows
        rows={rows}
        data={data}
        nowPage={nowPage}
        whole={search !== ""}
      />
      {!all && data.total > rows.length && (
        <MoreList
          label={`+ ${String(data.total - rows.length)} more`}
          title={label}
        >
          <Searched>
            {(text) => <Children {...props} all search={text} />}
          </Searched>
        </MoreList>
      )}
      {!all && (
        <button type="button" className="detail-join" onClick={onJoin}>
          Show as one row
        </button>
      )}
    </div>
  );
}

/** The pages or titles, the short ones folded into "Other". */
function ChildRows(props: {
  rows: DetailRow[];
  data: Detail;
  nowPage: string | null;
  /** Nothing is folded away: a search found these. */
  whole: boolean;
}) {
  const { rows, data, nowPage, whole } = props;
  const { seconds } = useDashboardView();
  const [all, setAll] = useState(false);
  const front = (i: number) =>
    nowPage !== null && data.entries[i]?.url === nowPage;
  const { shown, folded } = foldShort(rows, (_, i) => whole || front(i));
  const listed = all ? rows : shown;
  const otherMs = folded.reduce((sum, r) => sum + r.usedMs, 0);
  return (
    <ul className="top-list">
      {listed.map((r) => {
        const isNow = front(rows.indexOf(r));
        return (
          <li key={r.id} className={nowClass(isNow)}>
            <div className="top-row">
              <span
                className={r.untitled ? "top-name untitled" : "top-name"}
                title={r.hint}
              >
                {r.label}
              </span>
              {isNow && <NowPill />}
              <span className="top-time">{fmt(r.usedMs, seconds)}</span>
            </div>
            <div className="top-bar">
              <span style={{ width: `${String(r.pct)}%` }} />
            </div>
          </li>
        );
      })}
      {folded.length > 0 && (
        <li>
          <div className="top-row">
            <button
              type="button"
              className="detail-other"
              aria-expanded={all}
              onClick={() => {
                setAll((a) => !a);
              }}
            >
              {all ? "Fold the short ones" : `Other (${String(folded.length)})`}
            </button>
            {!all && <span className="top-time">{fmt(otherMs, seconds)}</span>}
          </div>
        </li>
      )}
    </ul>
  );
}
