import type { CategoryDay } from "../../api";
import "../../dashboard/habits.css";
import { formatDuration } from "../../format";
import { rangeLabel } from "../../range";
import { cardMs, type CardKey } from "./overview";

/** The days named under the columns: all of a week, else ends and middle. */
function named(days: CategoryDay[]): CategoryDay[] {
  if (days.length <= 7) return days;
  const ends = [0, Math.floor((days.length - 1) / 2), days.length - 1];
  return days.filter((_, i) => ends.includes(i));
}

/** The card's time on each day of a longer range, as upright columns. */
export function PerDay(props: {
  days: CategoryDay[];
  of: CardKey;
  color: string;
}) {
  const { days, of, color } = props;
  if (days.length < 2) return null;
  const longest = Math.max(1, ...days.map((d) => cardMs(d, of)));
  return (
    <>
      <h3>Day by day</h3>
      <div>
        <ul className="columns" aria-label="Time per day">
          {days.map((d) => {
            const ms = cardMs(d, of);
            const said = `${rangeLabel(d.day, "day")}: ${formatDuration(ms)}`;
            return (
              <li key={d.day} title={said} aria-label={said}>
                <i
                  style={{
                    height: `${String((ms * 100) / longest)}%`,
                    background: color,
                  }}
                />
              </li>
            );
          })}
        </ul>
        <div
          className={
            days.length > 7 ? "columns-ends" : "columns-ends cats-each"
          }
          aria-hidden="true"
        >
          {named(days).map((d) => (
            <span key={d.day}>{rangeLabel(d.day, "day")}</span>
          ))}
        </div>
      </div>
    </>
  );
}
