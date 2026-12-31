import { statsSwitches } from "../api";
import { icons } from "../shell/icons";
import { ColumnBars } from "./ColumnBars";
import { rangeCounts } from "./counts";
import { Facts } from "./Facts";
import { useDashboardView } from "./DashboardView";
import { BoneBox, LoadingCard } from "../shell/Loading";
import { Empty } from "../shell/Empty";
import { noneWhen } from "./when";
import { useRangeQuery } from "./useRangeQuery";
import "./habits.css";

/** How often the thing in front changed (SPEC §8). */
export function SwitchesCard() {
  const { kind, day, isCurrent } = useDashboardView();
  const { value, error } = useRangeQuery(statsSwitches);
  if (value === null)
    return (
      <LoadingCard
        title="Switching between apps"
        icon={icons.switches}
        className="habit pair"
        error={error}
      >
        <BoneBox height={160} />
      </LoadingCard>
    );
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
      {value.total === 0 ? (
        <Empty title={`No switches ${noneWhen(kind, isCurrent)}.`} />
      ) : (
        <>
          <Facts
            list={[
              ["In total", value.total],
              ["Per hour of use", value.per_hour],
            ]}
          />
          <ColumnBars
            counts={rangeCounts(value.by, kind, day)}
            name={kind === "day" ? "Switches per hour" : "Switches per day"}
          />
        </>
      )}
    </section>
  );
}
