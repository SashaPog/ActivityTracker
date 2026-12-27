import { statsSwitches } from "../api";
import { icons } from "../shell/icons";
import { ColumnBars } from "./ColumnBars";
import { Facts } from "./Facts";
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
      <div className="habit-head">
        <h2>
          {icons.switches}
          Switching between apps
        </h2>
        <span className="label">{kind === "day" ? "per hour" : "per day"}</span>
      </div>
      <p className="label">
        Changes of app, or of site, where the new one stayed at least 5 s.
      </p>
      <Facts
        list={[
          ["In total", value.total],
          ["Per hour of use", value.per_hour],
        ]}
      />
      <ColumnBars
        counts={value.by}
        name={kind === "day" ? "Switches per hour" : "Switches per day"}
      />
    </section>
  );
}
