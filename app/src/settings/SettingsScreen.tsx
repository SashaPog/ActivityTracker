import { useState } from "react";
import { MANIFESTS } from "../modules";
import { SearchBox } from "../shell/ListTools";
import { useModules } from "../shell/ModulesContext";
import { settingsPages } from "../shell/modules";
import { PageBody } from "./PageBody";
import { ResetAll } from "./ResetAll";
import { SearchResults } from "./SearchResults";
import { SettingsProvider, useSettingsStore } from "./SettingsStore";
import "./settings.css";
import "./tracking.css";
import "./rows.css";
import "./search.css";

/** Why the settings did not load: said once, above every page. */
function LoadError() {
  const { error } = useSettingsStore();
  return error && <p className="error">{error}</p>;
}

/**
 * The Settings screen (SPEC §9.7): the pages of the modules' manifests in a
 * list on the left, one page each (task 3.12), or what a search finds in
 * all of them.
 */
export function SettingsScreen() {
  const { modules } = useModules();
  const pages = settingsPages(MANIFESTS, modules);
  const [chosen, setChosen] = useState("general");
  const [query, setQuery] = useState("");
  /** Goes up when all was reset: the pages read their own data again. */
  const [round, setRound] = useState(0);
  // A page whose module went off is gone: fall back to the first.
  const page = pages.find((p) => p.id === chosen) ?? pages[0];
  const searching = query.trim() !== "";
  const open = (id: string) => {
    setChosen(id);
    setQuery("");
  };
  return (
    <SettingsProvider>
      <header className="topbar">
        <div className="topbar-title">
          <h1>Settings</h1>
        </div>
        <div className="topbar-controls">
          <SearchBox
            label="Search settings"
            placeholder="Search settings"
            value={query}
            onChange={setQuery}
          />
          <ResetAll
            onDone={() => {
              setRound((n) => n + 1);
            }}
          />
        </div>
      </header>
      <LoadError />
      <div className="settings-layout">
        <nav aria-label="Settings sections">
          <ul className="settings-sections">
            {pages.map((p) => {
              const current = !searching && page.id === p.id;
              return (
                <li key={p.id}>
                  <button
                    type="button"
                    className={
                      current ? "settings-section current" : "settings-section"
                    }
                    aria-current={current ? "page" : undefined}
                    onClick={() => {
                      open(p.id);
                    }}
                  >
                    {p.label}
                  </button>
                </li>
              );
            })}
          </ul>
        </nav>
        {searching ? (
          <SearchResults
            key={round}
            pages={pages}
            query={query.trim()}
            onOpen={open}
          />
        ) : (
          <div className="settings-page" key={`${page.id}:${String(round)}`}>
            <PageBody page={page} />
          </div>
        )}
      </div>
    </SettingsProvider>
  );
}
