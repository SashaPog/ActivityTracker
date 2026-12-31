import { backgroundQuery } from "../../dashboard/cardQueries";
import { useCard, useDashboardView } from "../../dashboard/DashboardView";
import { formatDuration } from "../../format";
import { noneWhen } from "../../dashboard/when";
import { Empty } from "../../shell/Empty";
import { Bone, LoadingCard } from "../../shell/Loading";
import { PlayedList } from "./PlayedList";
import "./background.css";

/**
 * What played beside the window in front (SPEC §3.3, task 5.7). Not part of
 * used time, so it stands apart. `off`: the module is off, so the card is
 * there only while the range holds old time.
 */
export function BackgroundCard({ off }: { off: boolean }) {
  const { kind, isCurrent, seconds, detailed } = useDashboardView();
  const { value, error } = useCard(backgroundQuery);
  if (value === null && off) return null;
  if (value === null)
    return (
      <LoadingCard
        title="In the background"
        className="background"
        error={error}
      >
        <Bone width="9em" />
      </LoadingCard>
    );
  const { watch_ms, audio_ms } = value;
  if (watch_ms === 0 && audio_ms === 0) {
    // On: it says so, so it is clear the module watches. Off: only old time.
    if (off) return null;
    return (
      <section className="card background" aria-label="Background">
        <h2>In the background</h2>
        <Empty title={`Nothing played ${noneWhen(kind, isCurrent)}.`} />
      </section>
    );
  }
  const fmt = (ms: number) => formatDuration(ms, { seconds });
  return (
    <section className="card background" aria-label="Background">
      <div className="background-head">
        <h2>In the background</h2>
        <div className="label">Not counted in used time</div>
      </div>
      <dl>
        <div title="A video you can see beside the window in front, also without sound.">
          <dt className="label">On screen</dt>
          <dd>{fmt(watch_ms)}</dd>
        </div>
        <div title="Sound without a visible video: music apps, background tabs, covered or minimized windows.">
          <dt className="label">Sound only</dt>
          <dd>{fmt(audio_ms)}</dd>
        </div>
      </dl>
      {detailed && <PlayedList />}
    </section>
  );
}
