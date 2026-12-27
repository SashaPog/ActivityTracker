import { useState } from "react";
import { MANIFESTS } from "../modules";
import { useModules } from "../shell/ModulesContext";
import { settingsCards, settingsPages } from "../shell/modules";
import { SettingsProvider } from "./SettingsStore";
import "./settings.css";
import "./tracking.css";
import "./rows.css";

/**
 * The Settings screen (SPEC §9.7): the pages of the modules' manifests in a
 * list on the left, one page each (task 3.12). A page without a component is
 * made of the cards that name it.
 */
export function SettingsScreen() {
  const { modules } = useModules();
  const pages = settingsPages(MANIFESTS, modules);
  const [chosen, setChosen] = useState("general");
  // A page whose module went off is gone: fall back to the first.
  const page = pages.find((p) => p.id === chosen) ?? pages[0];
  const cards = settingsCards(MANIFESTS, modules, page.id);
  return (
    <SettingsProvider>
      <header className="topbar">
        <div className="topbar-title">
          <h1>Settings</h1>
        </div>
      </header>
      <div className="settings-layout">
        <nav aria-label="Settings sections">
          <ul className="settings-sections">
            {pages.map((p) => (
              <li key={p.id}>
                <button
                  type="button"
                  className={
                    page.id === p.id
                      ? "settings-section current"
                      : "settings-section"
                  }
                  aria-current={page.id === p.id ? "page" : undefined}
                  onClick={() => {
                    setChosen(p.id);
                  }}
                >
                  {p.label}
                </button>
              </li>
            ))}
          </ul>
        </nav>
        <div className="settings-page">
          {page.Page ? (
            <page.Page />
          ) : (
            cards.map(({ id, Card }) => <Card key={id} />)
          )}
        </div>
      </div>
    </SettingsProvider>
  );
}
