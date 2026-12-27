import type { ReportRow, ReportSession } from "../../api";
import { AllSessions, SessionRows } from "../../dashboard/GameSessions";
import { pickSessions } from "../../dashboard/sessions";
import { useShortest } from "../../dashboard/useShortest";
import { formatDuration } from "../../format";
import { icons } from "../../shell/icons";
import { MoreList } from "../../shell/MoreList";
import { SiteTile } from "../../site/SiteTile";
import { letterTile } from "../../site/badge";
import { byGame, type PlayedGame } from "./playedGames";

/** How many of a game's sessions the page shows; the rest are in a window. */
const LONGEST = 3;

const counted = (n: number) => `${String(n)} session${n === 1 ? "" : "s"}`;

function Game({ game }: { game: PlayedGame }) {
  const { name, ms, sessions } = game;
  const [minutes] = useShortest();
  const longest = pickSessions(sessions, minutes, "length").shown;
  return (
    <li className="framed">
      <div className="report-game-head">
        <SiteTile tile={letterTile(name)} />
        <span className="report-name">{name}</span>
        <span className="report-faint">{counted(sessions.length)}</span>
        {ms !== null && <b>{formatDuration(ms)}</b>}
      </div>
      <SessionRows name={name} sessions={longest.slice(0, LONGEST)} dated />
      <MoreList
        label={`All ${counted(sessions.length)}`}
        title={`Sessions of ${name}`}
      >
        <AllSessions name={name} sessions={sessions} dated />
      </MoreList>
    </li>
  );
}

/** The week's game sessions, a part for each game (SPEC §9.4). */
export function Sessions(props: {
  sessions: ReportSession[];
  games: ReportRow[];
}) {
  return (
    <section className="report-wide" aria-label="Sessions">
      <h2>
        {icons.games}
        Game sessions <span className="report-faint">longest first</span>
      </h2>
      {props.sessions.length === 0 && (
        <p className="label">No games this week.</p>
      )}
      <ul className="report-games">
        {byGame(props.sessions, props.games).map((g) => (
          <Game key={g.name} game={g} />
        ))}
      </ul>
    </section>
  );
}
