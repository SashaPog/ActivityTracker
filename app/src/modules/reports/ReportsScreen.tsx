import { useCallback, useState } from "react";
import "../../settings/settings.css";
import "./reports.css";
import { reportGet, type DayKey, type Report } from "../../api";
import { rangeLabel, shiftDay } from "../../range";
import { usePage } from "../../settings/pageState";
import { icons } from "../../shell/icons";
import { EmptyScreen } from "../../shell/Empty";
import { LoadingScreen } from "../../shell/Loading";
import { DetailedReport } from "./DetailedReport";
import { ReportLoading } from "./ReportLoading";
import { ShortReport } from "./ShortReport";

/** `week` is `null` for the last finished week. */
function useReport(week: DayKey | null, detailed: boolean) {
  const load = useCallback(() => reportGet(week, detailed), [week, detailed]);
  return usePage<Report>(load);
}

function Controls(props: {
  report: Report;
  detailed: boolean;
  onWeek: (week: DayKey) => void;
  onDetailed: (detailed: boolean) => void;
}) {
  const { report, detailed } = props;
  const step = (by: number) => {
    props.onWeek(shiftDay(report.week, "week", by));
  };
  return (
    <div className="topbar-controls">
      <button
        type="button"
        className="control"
        aria-label="Older week"
        disabled={!report.older}
        onClick={() => {
          step(-1);
        }}
      >
        {icons.prev}
      </button>
      <button
        type="button"
        className="control"
        aria-label="Newer week"
        disabled={!report.newer}
        onClick={() => {
          step(1);
        }}
      >
        {icons.next}
      </button>
      <div className="segmented" role="group" aria-label="Version">
        {[false, true].map((full) => (
          <button
            key={String(full)}
            type="button"
            aria-pressed={full === detailed}
            onClick={() => {
              props.onDetailed(full);
            }}
          >
            {full ? "Detailed" : "Short"}
          </button>
        ))}
      </div>
    </div>
  );
}

/** A finished week against the week before (SPEC §9.4). */
export function ReportsScreen() {
  const [week, setWeek] = useState<DayKey | null>(null);
  const [detailed, setDetailed] = useState(false);
  const { value: report, error } = useReport(week, detailed);
  if (report === null)
    return (
      <LoadingScreen title="Weekly report" error={error}>
        <ReportLoading />
      </LoadingScreen>
    );
  return (
    <div className="report">
      <header className="topbar">
        <div className="topbar-title">
          <h1>Weekly report</h1>
          <div className="topbar-sub">{rangeLabel(report.week, "week")}</div>
        </div>
        <Controls
          report={report}
          detailed={detailed}
          onWeek={setWeek}
          onDetailed={setDetailed}
        />
      </header>
      {error && <p className="error">{error}</p>}
      {report.totals.used_ms === 0 ? (
        <EmptyScreen
          icon={icons.reports}
          title="No report for this week"
          hint="A report sums up a finished week. The first one is here on the Monday after your first days with the tracker."
        />
      ) : (
        <>
          <ShortReport report={report} />
          {detailed && <DetailedReport report={report} />}
        </>
      )}
    </div>
  );
}
