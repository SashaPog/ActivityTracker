import type { ReactNode } from "react";
import { icons, Logo } from "./icons";
import { StatusBox } from "./StatusBox";

/** The left nav's screens (SPEC §9.1). */
export type Screen =
  "dashboard" | "timeline" | "reports" | "categories" | "privacy" | "settings";

const ITEMS: {
  screen: Screen;
  label: string;
  icon: ReactNode;
  ready: boolean;
}[] = [
  {
    screen: "dashboard",
    label: "Dashboard",
    icon: icons.dashboard,
    ready: true,
  },
  { screen: "timeline", label: "Timeline", icon: icons.timeline, ready: false },
  { screen: "reports", label: "Reports", icon: icons.reports, ready: false },
  {
    screen: "categories",
    label: "Categories",
    icon: icons.categories,
    ready: false,
  },
  { screen: "privacy", label: "Privacy", icon: icons.privacy, ready: false },
  { screen: "settings", label: "Settings", icon: icons.settings, ready: false },
];

export function Nav({
  current,
  onSelect,
}: {
  current: Screen;
  onSelect: (s: Screen) => void;
}) {
  return (
    <nav className="nav" aria-label="Main">
      <div className="nav-brand">
        <Logo />
        Activity Tracker
      </div>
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
              {item.icon}
              {item.label}
            </button>
          </li>
        ))}
      </ul>
      <StatusBox />
    </nav>
  );
}
