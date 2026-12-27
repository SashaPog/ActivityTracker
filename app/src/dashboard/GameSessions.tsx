import { statsGameSessions, type GameSession } from "../api";
import { formatDuration } from "../format";
import { rangeLabel } from "../range";
import { MoreList } from "../shell/MoreList";
import { DETAIL_PAGE } from "./detail";
import { CardError, useDashboardView } from "./DashboardView";
import { localTime } from "./strip";
import { useRangeQuery } from "./useRangeQuery";

/** When, how long it was open, and what of that was not played. */
function Row({ session, dated }: { session: GameSession; dated: boolean }) {
  const { run, active_ms, passive_ms, afk_ms } = session;
  const day = new Date(run.start_ms).toLocaleDateString("sv");
  const parts = [
    `played ${formatDuration(active_ms)}`,
    passive_ms > 0 ? `passive ${formatDuration(passive_ms)}` : null,
    afk_ms > 0 ? `AFK ${formatDuration(afk_ms)}` : null,
  ].filter(Boolean);
  return (
    <li>
      <div className="top-row">
        <span className="top-name">
          {dated && `${rangeLabel(day, "day")}, `}
          {localTime(run.start_ms)}–{localTime(run.end_ms)}
          <span className="detail-afk"> · {parts.join(" · ")}</span>
        </span>
        <span className="top-time">
          {formatDuration(run.end_ms - run.start_ms)}
        </span>
      </div>
    </li>
  );
}

/** Each sitting of one game, under its row in the Games block. */
export function GameSessions({
  name,
  all = false,
}: {
  name: string;
  /** Every session, in their window. */
  all?: boolean;
}) {
  const { kind } = useDashboardView();
  const { value, error } = useRangeQuery(statsGameSessions);
  if (value === null) return <CardError error={error} />;
  const sessions = value.sessions.filter((s) => s.run.name === name);
  const shown = all ? sessions : sessions.slice(0, DETAIL_PAGE);
  return (
    <div className="detail-children">
      <ul className="top-list" aria-label={`Sessions of ${name}`}>
        {shown.map((s) => (
          <Row key={s.run.start_ms} session={s} dated={kind !== "day"} />
        ))}
      </ul>
      {sessions.length > shown.length && (
        <MoreList
          label={`+ ${String(sessions.length - shown.length)} more sessions`}
          title={`Sessions of ${name}`}
        >
          <GameSessions name={name} all />
        </MoreList>
      )}
    </div>
  );
}
