import { BlocksCard } from "./BlocksCard";
import { SettingChoice, SettingSwitch } from "./SettingRows";
import { useSetting } from "./useSetting";

const NUMBERS = [
  ["used", "All used time"],
  ["active", "Active only"],
] as const;

const SPANS = [
  ["last", "As I left it"],
  ["day", "Whole day"],
  ["active", "Active hours"],
] as const;

const HEIGHTS = [
  ["normal", "Normal"],
  ["tall", "Tall"],
] as const;

/** The day timeline, which only Classic has. */
function TimelineSettings() {
  const layout = useSetting("ui.layout");
  return (
    <section className="card settings-card" aria-label="Day timeline">
      <h2>Day timeline</h2>
      {layout.value === "ledger" && (
        <p className="settings-note">
          Ledger has your day on the left instead, so this shows once you choose
          Classic.
        </p>
      )}
      <SettingChoice
        of="dashboard.strip_span"
        options={SPANS}
        hint="Active hours run from the first to the last tracked minute. The buttons beside the timeline still change it."
      />
      <SettingChoice
        of="dashboard.strip_height"
        options={HEIGHTS}
        hint="A tall one is easier to hit with the mouse."
      />
    </section>
  );
}

/** Settings → Dashboard (P.3): its blocks, their numbers and the timeline. */
export function DashboardPage() {
  return (
    <>
      <BlocksCard />
      <section className="card settings-card" aria-label="Numbers">
        <h2>Numbers</h2>
        <SettingChoice
          of="dashboard.block_number"
          options={NUMBERS}
          hint="Of Browser, Games and Apps. Used time is active, passive and AFK together. The lists below it always show used time."
        />
        <SettingSwitch
          of="dashboard.show_seconds"
          hint="Every time on the dashboard shows seconds, e.g. “14 min 15 s”. The overlay and the popup have their own switch."
        />
      </section>
      <TimelineSettings />
    </>
  );
}
