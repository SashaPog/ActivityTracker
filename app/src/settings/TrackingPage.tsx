/** Settings → Tracking: filled by later tasks (SPEC §9.7). */
export function TrackingPage() {
  return (
    <section className="card settings-card" aria-label="Tracking">
      <h2>Tracking</h2>
      <p className="settings-note">
        AFK thresholds (global, browser, games) and per-app overrides arrive
        here with task 5.5; the browser extension status with phase 4.
      </p>
    </section>
  );
}
