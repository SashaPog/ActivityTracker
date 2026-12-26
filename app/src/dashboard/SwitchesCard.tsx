import { statsSwitches } from "../api";
import { CountBars } from "./CountBars";
import { CardError, useDashboardView } from "./DashboardView";
import { useRangeQuery } from "./useRangeQuery";
import "./habits.css";

/** How often the thing in front changed (SPEC §8). */
export function SwitchesCard() {
  const { kind } = useDashboardView();
  const { value, error } = useRangeQuery(statsSwitches);
  if (value === null) return <CardError error={error} />;
  return (
    <section className="card habit" aria-label="Switching between apps">
      <h2>Switching between apps</h2>
      <p className="label">
        Changes of app, or of site, where the new one stayed at least 5 s.
      </p>
      <p>
        {value.total} switches · {value.per_hour} per hour of use
      </p>
      <CountBars
        counts={value.by}
        name={kind === "day" ? "Switches per hour" : "Switches per day"}
      />
    </section>
  );
}
