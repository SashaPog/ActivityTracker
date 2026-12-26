import type { CategoryDay } from "../../api";
import { formatDuration } from "../../format";
import { rangeLabel } from "../../range";
import { cardMs, type CardKey } from "./overview";

/** The card's time on each day of a longer range. */
export function PerDay({ days, of }: { days: CategoryDay[]; of: CardKey }) {
  if (days.length < 2) return null;
  const longest = Math.max(1, ...days.map((d) => cardMs(d, of)));
  return (
    <>
      <h3>Day by day</h3>
      <ul className="cats-list" aria-label="Time per day">
        {days.map((d) => {
          const ms = cardMs(d, of);
          return (
            <li key={d.day} className="cats-row">
              <span className="cats-day">{rangeLabel(d.day, "day")}</span>
              <span className="cats-name">
                <i
                  className="cats-bar"
                  style={{ width: `${String((ms * 100) / longest)}%` }}
                />
              </span>
              <span className="cats-time">{formatDuration(ms)}</span>
            </li>
          );
        })}
      </ul>
    </>
  );
}
