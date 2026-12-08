import { useEffect, useState } from "react";
import { statsCurrentDay, toApiError, type DayKey } from "./api";
import { Dashboard } from "./dashboard/Dashboard";
import { shiftDay, type RangeKind } from "./range";
import { Nav, type Screen } from "./shell/Nav";
import { TopBar, type DetailLevel } from "./shell/TopBar";
import "./App.css";

const TODAY_REFRESH_MS = 60_000;

function App() {
  const [screen, setScreen] = useState<Screen>("dashboard");
  const [kind, setKind] = useState<RangeKind>("day");
  const [level, setLevel] = useState<DetailLevel>("compact");
  const [today, setToday] = useState<DayKey | null>(null);
  /** The shown range is the one of `kind` containing `day`. */
  const [day, setDay] = useState<DayKey | null>(null);
  const [error, setError] = useState<string | null>(null);

  /** Today per Rust (it honours `day_start_hour`); `show` also moves there. */
  const loadToday = (show: boolean, isCancelled: () => boolean) =>
    statsCurrentDay().then(
      (d) => {
        if (isCancelled()) return;
        setToday(d);
        if (show) setDay(d);
        setError(null);
      },
      (e: unknown) => {
        if (!isCancelled()) setError(toApiError(e).message);
      },
    );

  // Start on today, and keep `today` current while the app stays open so
  // the ▶ / "Today" buttons are right after the day rolls over.
  useEffect(() => {
    let cancelled = false;
    const isCancelled = () => cancelled;
    void loadToday(true, isCancelled);
    const id = setInterval(
      () => void loadToday(false, isCancelled),
      TODAY_REFRESH_MS,
    );
    return () => {
      cancelled = true;
      clearInterval(id);
    };
  }, []);

  return (
    <div className="shell">
      <Nav current={screen} onSelect={setScreen} />
      <div className="main">
        {day && (
          <TopBar
            kind={kind}
            day={day}
            today={today}
            level={level}
            onKind={setKind}
            onStep={(delta) => {
              setDay(shiftDay(day, kind, delta));
            }}
            onToday={() => void loadToday(true, () => false)}
            onLevel={setLevel}
          />
        )}
        {error && <p className="error">{error}</p>}
        {screen === "dashboard" && <Dashboard kind={kind} day={day} />}
      </div>
    </div>
  );
}

export default App;
