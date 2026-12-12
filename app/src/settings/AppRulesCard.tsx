import { useEffect, useState } from "react";
import {
  appSetKind,
  appsList,
  appUpdate,
  toApiError,
  type AfkThresholds,
  type AppInfo,
  type AppKind,
  type PassivePolicy,
} from "../api";
import {
  filterApps,
  isCustomized,
  KIND_LABELS,
  POLICY_LABELS,
} from "./appRules";
import { SecondsField } from "./SecondsField";

const PAGE = 20;
const KINDS: AppKind[] = ["app", "browser", "game", "system"];
const POLICIES: PassivePolicy[] = ["all", "mic_only", "none"];

/**
 * Settings → Tracking → Apps (task 5.5, SPEC §4.2): each seen app's kind,
 * AFK threshold and passive policy. `afk` reloads the inherited values.
 */
export function AppRulesCard({ afk }: { afk: AfkThresholds | null }) {
  const [apps, setApps] = useState<AppInfo[] | null>(null);
  const [query, setQuery] = useState("");
  const [shown, setShown] = useState(PAGE);
  const [edits, setEdits] = useState(0);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    appsList().then(
      (list) => {
        if (!cancelled) setApps(list);
      },
      (e: unknown) => {
        if (!cancelled) setError(toApiError(e).message);
      },
    );
    return () => {
      cancelled = true;
    };
  }, [afk, edits]);

  const save = (change: Promise<void>) => {
    setError(null);
    change
      .catch((e: unknown) => {
        setError(toApiError(e).message);
      })
      .finally(() => {
        setEdits((n) => n + 1);
      });
  };

  const found = filterApps(apps ?? [], query);
  const left = found.length - shown;
  return (
    <section className="card settings-card" aria-label="Apps">
      <div>
        <h2>Apps</h2>
        <p className="settings-note">
          The kind picks the dashboard block and the defaults. An empty AFK
          field uses the default. Changes take effect within 10 seconds and do
          not rewrite past Active, Passive or AFK time.
        </p>
      </div>
      <input
        type="search"
        className="control app-search"
        placeholder="Search apps"
        aria-label="Search apps"
        value={query}
        onChange={(e) => {
          setQuery(e.target.value);
          setShown(PAGE);
        }}
      />
      {apps !== null && found.length === 0 && (
        <p className="settings-note">
          {apps.length === 0 ? "No apps seen yet." : "No app matches."}
        </p>
      )}
      {found.length > 0 && (
        <table className="app-rules">
          <thead>
            <tr>
              <th scope="col">App</th>
              <th scope="col">Kind</th>
              <th scope="col">AFK after, s</th>
              <th scope="col">Passive</th>
              <th scope="col" aria-label="Reset" />
            </tr>
          </thead>
          <tbody>
            {found.slice(0, shown).map((a) => (
              <AppRow key={a.id} app={a} save={save} />
            ))}
          </tbody>
        </table>
      )}
      {left > 0 && (
        <button
          type="button"
          className="show-more"
          onClick={() => {
            setShown(shown + PAGE);
          }}
        >
          Show {Math.min(PAGE, left)} more{" "}
          <span className="show-more-left">({left} left)</span>
        </button>
      )}
      {error && <p className="error">{error}</p>}
    </section>
  );
}

function AppRow(props: {
  app: AppInfo;
  save: (change: Promise<void>) => void;
}) {
  const { app, save } = props;
  return (
    <tr>
      <td className="app-rules-name" title={app.exe_name}>
        {app.name}
      </td>
      <td>
        <select
          className="control"
          aria-label={`Kind of ${app.name}`}
          value={app.kind_manual ? app.kind : "auto"}
          onChange={(e) => {
            const kind = KINDS.find((k) => k === e.target.value) ?? null;
            save(appSetKind(app.id, kind));
          }}
        >
          <option value="auto">Automatic ({KIND_LABELS[app.auto_kind]})</option>
          {KINDS.map((k) => (
            <option key={k} value={k}>
              {KIND_LABELS[k]}
            </option>
          ))}
        </select>
      </td>
      <td>
        <SecondsField
          label={`AFK threshold of ${app.name}, seconds`}
          value={app.threshold_s}
          placeholder={app.default_threshold_s}
          onSave={(s) => {
            save(appUpdate(app.id, s, app.policy));
          }}
        />
      </td>
      <td>
        <select
          className="control"
          aria-label={`Passive policy of ${app.name}`}
          value={app.policy ?? "default"}
          onChange={(e) => {
            const policy = POLICIES.find((p) => p === e.target.value) ?? null;
            save(appUpdate(app.id, app.threshold_s, policy));
          }}
        >
          <option value="default">
            Default ({POLICY_LABELS[app.default_policy]})
          </option>
          {POLICIES.map((p) => (
            <option key={p} value={p}>
              {POLICY_LABELS[p]}
            </option>
          ))}
        </select>
      </td>
      <td>
        {isCustomized(app) && (
          <button
            type="button"
            className="show-more"
            aria-label={`Reset ${app.name}`}
            onClick={() => {
              save(
                appSetKind(app.id, null).then(() =>
                  appUpdate(app.id, null, null),
                ),
              );
            }}
          >
            Reset
          </button>
        )}
      </td>
    </tr>
  );
}
