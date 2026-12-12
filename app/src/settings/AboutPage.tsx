import { useEffect, useState } from "react";
import { dataInfo, toApiError } from "../api";

/**
 * Settings → About (SPEC §9.7, task R.0.8): the version, the app's license
 * and those of the software in it. The text is long, so it is a file of its
 * own, loaded on demand.
 */
export function AboutPage() {
  const [version, setVersion] = useState<string | null>(null);
  const [licenses, setLicenses] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    dataInfo().then(
      (d) => {
        if (!cancelled) setVersion(d.version);
      },
      (e: unknown) => {
        if (!cancelled) setError(toApiError(e).message);
      },
    );
    return () => {
      cancelled = true;
    };
  }, []);

  const show = () => {
    setError(null);
    import("../../THIRD-PARTY-NOTICES.txt?raw").then(
      (m) => {
        setLicenses(m.default);
      },
      () => {
        setError("The licenses could not be loaded.");
      },
    );
  };

  return (
    <section className="card settings-card" aria-label="About">
      <h2>About</h2>
      <dl className="settings-facts">
        <dt>Version</dt>
        <dd>{version ?? "…"}</dd>
        <dt>License</dt>
        <dd>MIT License, © 2026 Pohranychnyi Oleksandr</dd>
      </dl>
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
