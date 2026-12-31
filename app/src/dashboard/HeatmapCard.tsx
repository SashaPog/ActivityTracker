import { statsHeatmap } from "../api";
import { formatDuration } from "../format";
import { icons } from "../shell/icons";
import { useDashboardView } from "./DashboardView";
import { BoneBox, LoadingCard } from "../shell/Loading";
import { Empty } from "../shell/Empty";
import { noneWhen } from "./when";
import { useRangeQuery } from "./useRangeQuery";
import "./habits.css";

const WEEKDAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const HOUR_MS = 3_600_000;

/** The shades of the key under the grid, from a few minutes to the hour. */
const KEY = [0.15, 0.4, 0.7, 1];

/** A cell's strength: the longer in that hour, the brighter. */
const shade = (ms: number) => 0.15 + 0.85 * Math.min(1, ms / HOUR_MS);

const twoDigits = (hour: number) => String(hour).padStart(2, "0");

/** Weekdays by hour, the hours from `start` as the tracker's day has them. */
export function Grid({ days, start }: { days: number[][]; start: number }) {
  const order = Array.from({ length: 24 }, (_, i) => (i + start) % 24);
  return (
    <>
      <table className="heatmap">
        <thead>
          <tr>
            <th />
            {order
              .filter((_, i) => i % 3 === 0)
              .map((hour) => (
                <th key={hour} colSpan={3} scope="colgroup">
                  {twoDigits(hour)}
                </th>
              ))}
          </tr>
        </thead>
        <tbody>
          {days.map((hours, weekday) => (
            <tr key={WEEKDAYS[weekday]}>
              <th scope="row">{WEEKDAYS[weekday]}</th>
              {order.map((hour) => {
                const ms = hours[hour] ?? 0;
                const said = `${WEEKDAYS[weekday] ?? ""} ${twoDigits(hour)}:00: ${formatDuration(ms)}`;
                return (
                  <td key={hour} title={said} aria-label={said}>
                    {ms > 0 && <i style={{ opacity: shade(ms) }} />}
                  </td>
                );
              })}
            </tr>
          ))}
        </tbody>
      </table>
      <p className="heatmap-key">
        a few minutes
        {KEY.map((opacity) => (
          <i key={opacity} style={{ opacity }} />
        ))}
        the whole hour
      </p>
    </>
  );
}

function Heat() {
  const { kind, isCurrent } = useDashboardView();
  const { value, error } = useRangeQuery(statsHeatmap);
  if (value === null)
    return (
      <LoadingCard
        title="When you use the PC"
        icon={icons.calendar}
        className="habit"
        error={error}
      >
        <BoneBox height={160} />
      </LoadingCard>
    );
  const days = value.days_with_data;
  return (
    <section className="card habit" aria-label="When you use the PC">
      <div className="habit-head">
        <h2>
          {icons.calendar}
          When you use the PC
        </h2>
        <span className="label">
          {days > 0 &&
            `average of ${String(days)} ${days === 1 ? "day" : "days"}`}
        </span>
      </div>
      <p className="label">
        The brighter a square, the more you used the PC in that hour. Averages
        over the days with data.
      </p>
      {days === 0 ? (
        <Empty title={`No days with data ${noneWhen(kind, isCurrent)}.`} />
      ) : (
        <Grid days={value.days} start={value.day_start_hour} />
      )}
    </section>
  );
}

/** Not for one day: the day strip shows that (SPEC §9.2). */
export function HeatmapCard() {
  const { kind } = useDashboardView();
  return kind === "day" ? null : <Heat />;
}
