import "./styles/base.css";
import "./styles/opening.css";
import "./shell/shell.css";
import "./styles/motion.css";
import { useCallback, useEffect, useState } from "react";
import { statsCurrentDay, toApiError, type DayKey } from "./api";
import { Dashboard } from "./dashboard/Dashboard";
import { SettingsScreen } from "./settings/SettingsScreen";
import { containsDay, stepDay } from "./range";
import { MANIFESTS } from "./modules";
import type { Screen } from "./shell/manifest";
import { NavigateContext } from "./shell/NavigateContext";
import { ModulesProvider } from "./shell/ModulesContext";
import { useLook } from "./shell/look";
import { useStart } from "./shell/start";
import { Nav } from "./shell/Nav";
import { RangeContext, type ShownRange } from "./shell/RangeContext";
import { TopBar } from "./shell/TopBar";
import { LoadingScreen } from "./shell/Loading";
import { useDetailLevel, useKeepUnlocked } from "./shell/usePin";
import { RuleRequestContext, useRuleRequest } from "./shell/useRuleRequest";

const TODAY_REFRESH_MS = 60_000;

/** A screen that a module's nav entry brings. */
function ModuleScreen({ screen }: { screen: Screen }) {
  const entry = MANIFESTS.flatMap((m) => m.nav ?? []).find(
    (n) => n.screen === screen,
  );
  return entry?.Page ? <entry.Page /> : null;
}

function App() {
  const [screen, setScreen] = useState<Screen>("dashboard");
  const showPrivacy = useCallback(() => {
    setScreen("privacy");
  }, []);
  const { kind, setKind, isReady } = useStart();
  const { level, choose, prompt } = useDetailLevel();
  useKeepUnlocked();
  useLook();
  const waiting = useRuleRequest(showPrivacy);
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

  const shown: ShownRange | null =
    day === null || !isReady
      ? null
      : {
          range: { kind, day, today },
          onKind: setKind,
          onStep: (delta) => {
            setDay(stepDay(day, kind, delta, today));
          },
          onToday: () => void loadToday(true, () => false),
          onDay: setDay,
        };

  return (
    <ModulesProvider>
      <NavigateContext value={setScreen}>
        <div className="shell">
          <Nav current={screen} onSelect={setScreen} />
          <div className="main">
            {error && <p className="error">{error}</p>}
            {screen === "dashboard" && (
              <Dashboard
                kind={kind}
                day={isReady ? day : null}
                today={today}
                isCurrent={
                  day !== null &&
                  today !== null &&
                  containsDay(day, kind, today)
                }
                level={level}
                header={(now) =>
                  shown === null ? (
                    <LoadingScreen title="Today" error={null} />
                  ) : (
                    <TopBar
                      {...shown}
                      level={level}
                      now={now}
                      onLevel={choose}
                    />
                  )
                }
                onOpenDay={(d) => {
                  setKind("day");
                  setDay(d);
                }}
              />
            )}
            {screen === "settings" && <SettingsScreen />}
            <RuleRequestContext value={waiting}>
              <RangeContext value={shown}>
                <ModuleScreen screen={screen} />
              </RangeContext>
            </RuleRequestContext>
            {prompt}
          </div>
        </div>
      </NavigateContext>
    </ModulesProvider>
  );
}

export default App;
