import { dataInfo } from "../api";
import { formatBytes } from "../format";
import { usePage } from "./pageState";
import { SettingRow } from "./SettingRow";

/** Settings → Data: where the database is and how big (SPEC §9.7). */
export function DataPage() {
  const { value: info, error } = usePage(dataInfo);

  return (
    <section className="card settings-card" aria-label="Data">
      <h2>Data</h2>
      {info && (
        <>
          <SettingRow
            label="Database"
            hint={<span className="settings-path">{info.db_path}</span>}
          >
            {formatBytes(info.db_bytes)}
          </SettingRow>
          <SettingRow label="Version">{info.version}</SettingRow>
        </>
      )}
      <p className="settings-note">
        Everything stays on this PC. Nothing is sent anywhere.
      </p>
      {error && <p className="error">{error}</p>}
    </section>
  );
}
