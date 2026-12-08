/** The left nav's screens (SPEC §9.1). */
export type Screen =
  "dashboard" | "timeline" | "reports" | "categories" | "privacy" | "settings";

const ITEMS: { screen: Screen; label: string; ready: boolean }[] = [
  { screen: "dashboard", label: "Dashboard", ready: true },
  { screen: "timeline", label: "Timeline", ready: false },
  { screen: "reports", label: "Reports", ready: false },
  { screen: "categories", label: "Categories", ready: false },
  { screen: "privacy", label: "Privacy", ready: false },
  { screen: "settings", label: "Settings", ready: false },
];

export function Nav({
  current,
  onSelect,
}: {
  current: Screen;
  onSelect: (s: Screen) => void;
}) {
  return (
    <nav className="nav" aria-label="Screens">
      <div className="nav-title">Activity Tracker</div>
      <ul>
        {ITEMS.map((item) => (
          <li key={item.screen}>
            <button
              type="button"
              className={
                item.screen === current ? "nav-item current" : "nav-item"
              }
              aria-current={item.screen === current ? "page" : undefined}
              disabled={!item.ready}
              title={item.ready ? undefined : "Coming in a later phase"}
              onClick={() => {
                onSelect(item.screen);
              }}
            >
              {item.label}
            </button>
          </li>
        ))}
      </ul>
    </nav>
  );
}
