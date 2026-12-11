/**
 * The pulsing "NOW" pill after the name of the row in front (task 4.10.4,
 * mockup `design-now-highlight.html`); the pulse stops with reduced motion.
 */
export function NowPill() {
  return (
    <span className="now-pill" aria-label="Now">
      <span className="now-pulse" aria-hidden="true" />
      NOW
    </span>
  );
}

/** The class of a row: `now` for the one in front. */
export const nowClass = (isNow: boolean) => (isNow ? "now" : undefined);
