import { useState } from "react";
import {
  appSetKind,
  appsList,
  appUpdate,
  type AppInfo,
  type AppKind,
} from "../../api";
import { filterApps, isCustomized, KIND_LABELS } from "../appRules";
import { usePage } from "../pageState";
import { resetApp } from "./resetApp";
import { ResetApps } from "./ResetApps";
import { SecondsField } from "../SecondsField";
import { useSettingsStore } from "../SettingsStore";
import { SignalChecks } from "../SignalChecks";
import { EntryName } from "./EntryName";
import { LongTable } from "./LongTable";

const SHORT = 8;
/** "System" behaves as "App", so it is not offered. */
const KINDS: AppKind[] = ["app", "game", "browser"];
type Filter = "All" | "Changed by me" | "Games";
const FILTERS: Record<Filter, (a: AppInfo) => boolean> = {
  All: () => true,
  "Changed by me": isCustomized,
  Games: (a) => a.kind === "game",
};

/**
 * Settings → Passive → Apps and games (SPEC §4.2): each seen app's kind, AFK
 * threshold and passive signals. `afk` reloads the inherited values.
 */
export function AppsTab() {
  const { settings: afk } = useSettingsStore();
  const { value, error, save, reload } = usePage(appsList, { reloadOn: afk });
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState<Filter>("All");
  const saveRule = (change: Promise<void>) => {
    save(change, reload);
  };
  const found = filterApps(value ?? [], query).filter(FILTERS[filter]);
  return (
    <section className="card settings-card" aria-label="Apps and games">
      <h2>Apps and games</h2>
      <p className="settings-note">
        How long each may be idle, and what keeps it passive. Nothing ticked: it
        is never passive. A site goes by its browser. Kind is found
        automatically; change it only if it is wrong. It picks the dashboard
        block and the defaults, and games are never recorded in the background.
      </p>
      <div className="cnt-bar">
        <input
          type="search"
          className="control app-search"
          placeholder="Search apps and games"
          aria-label="Search apps and games"
          value={query}
          onChange={(e) => {
            setQuery(e.target.value);
          }}
        />
        <div className="segmented" role="group" aria-label="Show">
          {(Object.keys(FILTERS) as Filter[]).map((f) => (
            <button
              key={f}
              type="button"
              aria-pressed={filter === f}
              onClick={() => {
                setFilter(f);
              }}
            >
              {f}
            </button>
          ))}
        </div>
        <ResetApps apps={value ?? []} save={saveRule} />
      </div>
      {value !== null && found.length === 0 && (
        <p className="settings-note">Nothing matches.</p>
      )}
      {found.length > 0 && (
        <LongTable
          title="Apps and games"
          head={["Name", "Kind", "Idle after, s", "Passive when", ""]}
          short={SHORT}
          rows={found.map((a) => ({
            name: a.name,
            row: <Row key={a.id} app={a} save={saveRule} />,
          }))}
        />
      )}
      {error && <p className="error">{error}</p>}
    </section>
  );
}

function Row(props: { app: AppInfo; save: (change: Promise<void>) => void }) {
  const { app, save } = props;
  const manual = app.kind === "system" ? "app" : app.kind;
  return (
    <tr>
      <td className="cnt-name" title={app.exe_name}>
        <EntryName name={app.name} />
      </td>
      <td data-label="Kind">
        <select
          className="control"
          aria-label={`Kind of ${app.name}`}
          value={app.kind_manual ? manual : "auto"}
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
      <td data-label="Idle after, s">
        <SecondsField
          label={`${app.name}: idle after, seconds`}
          value={app.threshold_s}
          placeholder={app.default_threshold_s}
          onSave={(s) => {
            save(appUpdate(app.id, s, app.signals));
          }}
        />
      </td>
      <td data-label="Passive when">
        <SignalChecks
          app={app}
          onChange={(signals) => {
            save(appUpdate(app.id, app.threshold_s, signals));
          }}
        />
      </td>
      <td>
        {isCustomized(app) && (
          <button
            type="button"
            className="card-link"
            aria-label={`${app.name}: back to default`}
            onClick={() => {
              save(resetApp(app));
            }}
          >
            Default
          </button>
        )}
      </td>
    </tr>
  );
}
