import { statsSwitches } from "../api";
import { icons } from "../shell/icons";
import { ColumnBars } from "./ColumnBars";
import { CardError, useDashboardView } from "./DashboardView";
import { useRangeQuery } from "./useRangeQuery";
import "./habits.css";

/** How often the thing in front changed (SPEC §8). */
export function SwitchesCard() {
  const { kind } = useDashboardView();
  const { value, error } = useRangeQuery(statsSwitches);
  if (value === null) return <CardError error={error} />;
  return (
    <section className="card habit pair" aria-label="Switching between apps">
      <h2>
        {icons.switches}
        Switching between apps
      </h2>
      <p className="label">
        Changes of app, or of site, where the new one stayed at least 5 s.
      </p>
      <dl className="habit-stats">
        <div>
          <dt className="label">In total</dt>
          <dd>{value.total}</dd>
        </div>
        <div>
          <dt className="label">Per hour of use</dt>
          <dd>{value.per_hour}</dd>
        </div>
      </dl>
      <ColumnBars
        counts={value.by}
        name={kind === "day" ? "Switches per hour" : "Switches per day"}
      />
    </section>
  );
}
