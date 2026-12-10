import { useEffect, useState } from "react";
import { dataInfo, toApiError, type DataInfo } from "../api";
import { formatBytes } from "../format";

/** Settings → Data: where the database is and how big (SPEC §9.7). */
export function DataPage() {
  const [info, setInfo] = useState<DataInfo | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    dataInfo().then(
      (d) => {
        if (!cancelled) setInfo(d);
      },
      (e: unknown) => {
        if (!cancelled) setError(toApiError(e).message);
      },
    );
    return () => {
      cancelled = true;
    };
  }, []);

  return (
    <section className="card settings-card" aria-label="Data">
      <h2>Data</h2>
      {info && (
        <dl className="settings-facts">
          <dt>Database</dt>
          <dd className="settings-path">{info.db_path}</dd>
          <dt>Size</dt>
          <dd>{formatBytes(info.db_bytes)}</dd>
          <dt>Version</dt>
          <dd>{info.version}</dd>
        </dl>
      )}
      <p className="settings-note">
        Everything stays on this PC. Nothing is sent anywhere.
      </p>
      {error && <p className="error">{error}</p>}
    </section>
  );
}
