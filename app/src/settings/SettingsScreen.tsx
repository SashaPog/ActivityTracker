import { useEffect, useState } from "react";
import { modulesGet, type ModuleInfo } from "../api";
import { AboutPage } from "./AboutPage";
import { DataPage } from "./DataPage";
import { GeneralPage } from "./GeneralPage";
import { ModulesPage } from "./ModulesPage";
import { OverlayPage } from "./OverlayPage";
import { TrackingPage } from "./TrackingPage";

type Section =
  "general" | "overlay" | "tracking" | "modules" | "data" | "about";

const SECTIONS: { id: Section; label: string }[] = [
  { id: "general", label: "General" },
  { id: "overlay", label: "Overlay" },
  { id: "tracking", label: "Tracking" },
  { id: "modules", label: "Modules" },
  { id: "data", label: "Data" },
  { id: "about", label: "About" },
];

/**
 * The Settings screen (SPEC §9.7): sub-sections in a list on the left, one
 * page each (task 3.12). Modules is there once some module has a switch
 * (task R.15.2).
 */
export function SettingsScreen() {
  const [section, setSection] = useState<Section>("general");
  const [modules, setModules] = useState<ModuleInfo[]>([]);
  useEffect(() => {
    // A page that fails to load stays hidden; the others work without it.
    modulesGet().then(setModules, () => undefined);
  }, []);
  const sections = SECTIONS.filter(
    (s) => s.id !== "modules" || modules.length > 0,
  );
  return (
    <>
      <header className="topbar">
        <div className="topbar-title">
          <h1>Settings</h1>
        </div>
      </header>
      <div className="settings-layout">
        <nav aria-label="Settings sections">
          <ul className="settings-sections">
            {sections.map((s) => (
              <li key={s.id}>
                <button
                  type="button"
                  className={
                    section === s.id
                      ? "settings-section current"
                      : "settings-section"
                  }
                  aria-current={section === s.id ? "page" : undefined}
                  onClick={() => {
                    setSection(s.id);
                  }}
                >
                  {s.label}
                </button>
              </li>
            ))}
          </ul>
        </nav>
        <div className="settings-page">
          {section === "general" && <GeneralPage />}
          {section === "overlay" && <OverlayPage />}
          {section === "tracking" && <TrackingPage />}
          {section === "modules" && (
            <ModulesPage modules={modules} onChange={setModules} />
          )}
          {section === "data" && <DataPage />}
          {section === "about" && <AboutPage />}
        </div>
      </div>
    </>
  );
}
