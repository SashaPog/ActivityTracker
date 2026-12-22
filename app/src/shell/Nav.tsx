import { MANIFESTS } from "../modules";
import { Logo } from "./icons";
import type { Screen } from "./manifest";
import { useModules } from "./ModulesContext";
import { navEntries } from "./modules";
import { StatusBox } from "./StatusBox";

export function Nav({
  current,
  onSelect,
}: {
  current: Screen;
  onSelect: (s: Screen) => void;
}) {
  const { modules } = useModules();
  return (
    <nav className="nav" aria-label="Main">
      <div className="nav-brand">
        <Logo />
        Activity Tracker
      </div>
      <ul>
        {navEntries(MANIFESTS, modules).map((item) => (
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
