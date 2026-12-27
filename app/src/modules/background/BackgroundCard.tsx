import { backgroundQuery } from "../../dashboard/cardQueries";
import {
  CardError,
  useCard,
  useDashboardView,
} from "../../dashboard/DashboardView";
import { formatDuration } from "../../format";
import { PlayedList } from "./PlayedList";
import "./background.css";

/**
 * What played beside the window in front (SPEC §3.3, task 5.7). Not part of
 * used time, so it stands apart. `off`: the module is off, so the card is
 * there only while the range holds old time.
 */
export function BackgroundCard({ off }: { off: boolean }) {
  const { seconds, detailed } = useDashboardView();
  const { value, error } = useCard(backgroundQuery);
  if (value === null) return <CardError error={error} />;
  const { watch_ms, audio_ms } = value;
  // On: shown even with 0, so it is clear the module watches. Off: only old time.
  if (off && watch_ms === 0 && audio_ms === 0) return null;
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
