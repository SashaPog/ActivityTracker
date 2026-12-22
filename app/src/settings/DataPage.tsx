import { dataInfo } from "../api";
import { formatBytes } from "../format";
import { usePage } from "./pageState";

/** Settings → Data: where the database is and how big (SPEC §9.7). */
export function DataPage() {
  const { value: info, error } = usePage(dataInfo);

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
