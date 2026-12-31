import "./weekly.css";
import { Bone, BoneBox, BoneRows } from "../../shell/Loading";

/** The panes of the short report, with plates for what they will say. */
export function ReportLoading() {
  return (
    <div className="weekly" aria-busy="true">
      <section className="week-hero" aria-label="Used">
        <div className="week-totals">
          <h2>Used this week</h2>
          <p className="week-big">
            <Bone width="4em" />
          </p>
        </div>
        <div className="week-days">
          {[64, 90, 78, 110, 96, 48, 40].map((height) => (
            <span key={height} className="week-bar">
              <BoneBox height={height} />
            </span>
          ))}
        </div>
      </section>
      {["Top categories", "Productivity"].map((title) => (
        <section key={title} className="card settings-card report-half">
          <h2>{title}</h2>
          <BoneRows />
        </section>
      ))}
    </div>
  );
}
