import { useState } from "react";
import { statsGameSessions, type GameSession } from "../api";
import { formatDuration } from "../format";
import { rangeLabel } from "../range";
import { MoreList } from "../shell/MoreList";
import { Segmented } from "../shell/Segmented";
import { pickSessions, SHORTEST, type SessionOrder } from "./sessions";
import { useShortest } from "./useShortest";
import { DETAIL_PAGE } from "./detail";
import { CardError, useDashboardView } from "./DashboardView";
import { localTime } from "../clock";
import { useRangeQuery } from "./useRangeQuery";
import "../shell/table.css";

/** A state's time; a dash where there was none. */
const part = (ms: number) => (ms > 0 ? formatDuration(ms) : "—");

/** When, what of it was played or not, and how long it was open. */
function Row({ session, dated }: { session: GameSession; dated: boolean }) {
  const { run, active_ms, passive_ms, afk_ms } = session;
  const day = new Date(run.start_ms).toLocaleDateString("sv");
  return (
    <tr>
      {dated && <td>{rangeLabel(day, "day")}</td>}
      <td>
        {localTime(run.start_ms)}–{localTime(run.end_ms)}
      </td>
      <td>{part(active_ms)}</td>
      <td>{part(passive_ms)}</td>
      <td>{part(afk_ms)}</td>
      <td>{formatDuration(run.end_ms - run.start_ms)}</td>
    </tr>
  );
}

const ORDERS = [
  ["date", "By date"],
  ["length", "Longest first"],
] as const;

export function SessionRows(props: {
  name: string;
  sessions: GameSession[];
  dated: boolean;
}) {
  const { name, sessions, dated } = props;
  return (
    <table className="data-table sessions" aria-label={`Sessions of ${name}`}>
      <thead>
        <tr>
          {dated && <th>Day</th>}
          <th>Time</th>
          <th>Played</th>
          <th>Passive</th>
          <th>AFK</th>
          <th>Open</th>
        </tr>
      </thead>
      <tbody>
        {sessions.map((s) => (
          <Row key={s.run.start_ms} session={s} dated={dated} />
        ))}
      </tbody>
    </table>
  );
}

function Hidden({ count, minutes }: { count: number; minutes: number }) {
  if (count === 0) return null;
  return (
    <p className="label">
      {count} shorter than {minutes} min hidden.
    </p>
  );
}

/** Every session, in the window: by date or by length, short ones hidden. */
export function AllSessions(props: {
  name: string;
  sessions: GameSession[];
  dated: boolean;
}) {
  const [order, setOrder] = useState<SessionOrder>("date");
  const [minutes, setMinutes] = useShortest();
  const { shown, hidden } = pickSessions(props.sessions, minutes, order);
  return (
    <>
      <div className="list-tools">
        <Segmented
          label="Order"
          options={ORDERS}
          value={order}
          onChange={setOrder}
        />
        <label className="label">
          Hide shorter than{" "}
          <select
            className="control"
            value={minutes}
            onChange={(e) => {
              setMinutes(Number(e.target.value));
            }}
          >
            {SHORTEST.map((m) => (
              <option key={m} value={m}>
                {m === 0 ? "nothing" : `${String(m)} min`}
              </option>
            ))}
          </select>
        </label>
      </div>
      <SessionRows name={props.name} sessions={shown} dated={props.dated} />
      <Hidden count={hidden} minutes={minutes} />
    </>
  );
}

/** Each sitting of one game, under its row in the Games block. */
export function GameSessions({ name }: { name: string }) {
  const { kind } = useDashboardView();
  const [minutes] = useShortest();
  const { value, error } = useRangeQuery(statsGameSessions);
  if (value === null) return <CardError error={error} />;
  const sessions = value.sessions.filter((s) => s.run.name === name);
  const listed = pickSessions(sessions, minutes, "date");
  const shown = listed.shown.slice(0, DETAIL_PAGE);
  const more = listed.shown.length - shown.length;
  const dated = kind !== "day";
  return (
    <div className="detail-children">
      <SessionRows name={name} sessions={shown} dated={dated} />
      <Hidden count={listed.hidden} minutes={minutes} />
      <MoreList
        label={more > 0 ? `+ ${String(more)} more sessions` : "Sort and filter"}
        title={`Sessions of ${name}`}
      >
        <AllSessions name={name} sessions={sessions} dated={dated} />
      </MoreList>
    </div>
  );
}
