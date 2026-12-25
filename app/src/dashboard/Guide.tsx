import type { Layout } from "./useDashboardSettings";

/** The three hints of "How to read this page" (DS.2.2), by design. */
const HOW_LONG = [
  "First: how long",
  "The big number is all your time at the PC. The table under it says how much of it you were active.",
] as const;
const LEVELS = [
  "Top: how much you see",
  "Compact is the short version. Detailed adds pages and window titles.",
] as const;
const HINTS: Record<Layout, readonly (readonly [string, string])[]> = {
  classic: [
    HOW_LONG,
    [
      "Then: when and where",
      "The strip is your day from left to right. Under it are sites, games and apps, each with the longest first.",
    ],
    LEVELS,
  ],
  ledger: [
    [
      "Left: your day",
      "It runs from morning to night. Click a part to see what was in it.",
    ],
    [
      "Right: where the time went",
      "The big number is all your time. Below it are sites, apps and games, each with the longest first.",
    ],
    LEVELS,
  ],
};

/** Shown on top of the dashboard until "Got it"; Settings shows it again. */
export function Guide({
  layout,
  onDone,
}: {
  layout: Layout;
  onDone: () => void;
}) {
  return (
    <section className="card guide" aria-label="How to read this page">
      <div className="guide-head">
        <h2>How to read this page</h2>
        <button type="button" className="control primary" onClick={onDone}>
          Got it
        </button>
      </div>
      <div className="guide-parts">
        {HINTS[layout].map(([title, text]) => (
          <div key={title}>
            <b>{title}</b>
            <p>{text}</p>
          </div>
        ))}
      </div>
    </section>
  );
}
