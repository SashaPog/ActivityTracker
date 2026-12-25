/** The three hints of "How to read this page" (DS.2.2). */
const HINTS = [
  [
    "First: how long",
    "The big number is all your time at the PC. The table under it says how much of it you were active.",
  ],
  [
    "Then: when and where",
    "The strip is your day from left to right. Under it are sites, games and apps, each with the longest first.",
  ],
  [
    "Top: how much you see",
    "Compact is the short version. Detailed adds pages and window titles.",
  ],
] as const;

/** Shown on top of the dashboard until "Got it"; Settings shows it again. */
export function Guide({ onDone }: { onDone: () => void }) {
  return (
    <section className="card guide" aria-label="How to read this page">
      <div className="guide-head">
        <h2>How to read this page</h2>
        <button type="button" className="control primary" onClick={onDone}>
          Got it
        </button>
      </div>
      <div className="guide-parts">
        {HINTS.map(([title, text]) => (
          <div key={title}>
            <b>{title}</b>
            <p>{text}</p>
          </div>
        ))}
      </div>
    </section>
  );
}
