import { useState } from "react";
import { dataInfo } from "../api";
import { usePage } from "./pageState";

/**
 * Settings → About (SPEC §9.7, task R.0.8): the version, the app's license
 * and those of the software in it. The text is long, so it is a file of its
 * own, loaded on demand.
 */
export function AboutPage() {
  const { value: info, error, save } = usePage(dataInfo);
  const [licenses, setLicenses] = useState<string | null>(null);

  const show = () => {
    const loaded = import("../../THIRD-PARTY-NOTICES.txt?raw").catch(() => {
      throw new Error("The licenses could not be loaded.");
    });
    save(loaded, (m) => {
      setLicenses(m.default);
    });
  };

  return (
    <section className="card settings-card settings-about" aria-label="About">
      <h2>Activity Tracker</h2>
      <p className="settings-note">
        Version {info?.version ?? "…"} · MIT License, © 2026 Pohranychnyi
        Oleksandr
      </p>
      <p>Tracks focused attention on this PC. All data stays local.</p>
      <p className="settings-note">
        Activity Tracker contains open source software and fonts by others,
        under their own licenses.
      </p>
      {licenses === null ? (
        <div>
          <button type="button" className="control" onClick={show}>
            Show licenses
          </button>
        </div>
      ) : (
        <pre className="license-text" tabIndex={0} aria-label="Licenses">
          {licenses}
        </pre>
      )}
      {error && <p className="error">{error}</p>}
    </section>
  );
}
