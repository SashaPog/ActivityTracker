import { statsHeatmap } from "../api";
import { formatDuration } from "../format";
import { CardError, useDashboardView } from "./DashboardView";
import { useRangeQuery } from "./useRangeQuery";
import "./habits.css";

const WEEKDAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const HOUR_MS = 3_600_000;

export function Grid({ days }: { days: number[][] }) {
  return (
    <table className="heatmap">
      <tbody>
        {days.map((hours, weekday) => (
          <tr key={WEEKDAYS[weekday]}>
            <th scope="row">{WEEKDAYS[weekday]}</th>
            {hours.map((ms, hour) => {
              const said = `${WEEKDAYS[weekday] ?? ""} ${String(hour)}:00: ${formatDuration(ms)}`;
              return (
                <td
                  key={hour}
                  title={said}
                  aria-label={said}
                  style={{
                    opacity: ms === 0 ? undefined : 0.2 + (0.8 * ms) / HOUR_MS,
                  }}
                  data-used={ms > 0 || undefined}
                />
              );
            })}
          </tr>
        ))}
      </tbody>
      <tfoot>
        <tr>
          <th />
          {[0, 6, 12, 18].map((hour) => (
            <th key={hour} colSpan={6} scope="colgroup">
              {hour}:00
            </th>
          ))}
        </tr>
      </tfoot>
    </table>
  );
}

function Heat() {
  const { value, error } = useRangeQuery(statsHeatmap);
  if (value === null) return <CardError error={error} />;
  return (
    <section className="card habit" aria-label="When you use the PC">
      <h2>When you use the PC</h2>
      <p className="label">
        The average of each hour of each weekday, over the days with data.
      </p>
      <Grid days={value.days} />
    </section>
  );
}

/** Not for one day: the day strip shows that (SPEC §9.2). */
export function HeatmapCard() {
  const { kind } = useDashboardView();
  return kind === "day" ? null : <Heat />;
}
