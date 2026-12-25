import { useCallback, useState } from "react";
import { recordAgain, toApiError, type Trouble } from "../api";
import { troubleText } from "./trouble";
import { useLiveSelect } from "./useLive";

/**
 * Says that nothing is being recorded, and why (task F.1.5). It shows and
 * goes with the live snapshot.
 */
export function TroubleBanner() {
  const trouble = useLiveSelect(
    useCallback((s) => s.live?.trouble ?? null, []),
  );
  return trouble === null ? null : <Banner trouble={trouble} />;
}

function Banner({ trouble }: { trouble: Trouble }) {
  const { title, text, canRecordAgain } = troubleText(trouble);
  return (
    <section className="trouble" role="alert" aria-label={title}>
      <strong>{title}</strong>
      <p>{text}</p>
      {canRecordAgain && <RecordAgain />}
    </section>
  );
}

/** Removing stored time is asked twice. */
function RecordAgain() {
  const [asked, setAsked] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const run = () => {
    setAsked(false);
    setError(null);
    recordAgain().catch((e: unknown) => {
      setError(toApiError(e).message);
    });
  };
  return (
    <div className="trouble-actions">
      {asked ? (
        <>
          <span>
            Everything saved after now is removed. A backup is made first.
          </span>
          <button type="button" onClick={run}>
            Remove and record
          </button>
          <button
            type="button"
            onClick={() => {
              setAsked(false);
            }}
          >
            Cancel
          </button>
        </>
      ) : (
        <button
          type="button"
          onClick={() => {
            setAsked(true);
          }}
        >
          Record again now…
        </button>
      )}
      {error !== null && <span className="trouble-error">{error}</span>}
    </div>
  );
}
