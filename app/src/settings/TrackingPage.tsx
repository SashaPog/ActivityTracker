import { useEffect, useState } from "react";
import {
  browserReregister,
  browserSetPopupSeconds,
  browserStatus,
  settingsGet,
  settingsSetAfk,
  settingsSetPassiveCap,
  toApiError,
  type AfkThresholds,
  type BrowserStatus,
} from "../api";
import { AppRulesCard } from "./AppRulesCard";
import { MAX_AFK_S, MIN_AFK_S } from "./appRules";
import { linkRows } from "./browserLinks";
import { clampPassiveCap, MAX_PASSIVE_CAP_H } from "./passiveCap";
import { SecondsField } from "./SecondsField";

/** How often the extension status refreshes while the page is open. */
const REFRESH_MS = 2_000;

/**
 * Settings → Tracking (SPEC §9.7): the browser extension's status (task
 * 4.7), the AFK thresholds and the passive limit (tasks 5.4, 5.5) and the
 * per-app overrides.
 */
export function TrackingPage() {
  const [afk, setAfk] = useState<AfkThresholds | null>(null);
  return (
    <>
      <BrowserExtensionCard />
      <PassiveCard afk={afk} setAfk={setAfk} />
      <AppRulesCard afk={afk} />
    </>
  );
}

const THRESHOLDS: { key: keyof AfkThresholds; label: string }[] = [
  { key: "default_s", label: "Apps" },
  { key: "browser_s", label: "Browsers" },
  { key: "game_s", label: "Games" },
];

function PassiveCard(props: {
  afk: AfkThresholds | null;
  setAfk: (afk: AfkThresholds) => void;
}) {
  const { afk, setAfk } = props;
  const [hours, setHours] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    settingsGet().then(
      (s) => {
        if (cancelled) return;
        setHours(s.passive_cap_h);
        setAfk(s.afk);
      },
      (e: unknown) => {
        if (!cancelled) setError(toApiError(e).message);
      },
    );
    return () => {
      cancelled = true;
    };
  }, [setAfk]);

  const saveAfk = (next: AfkThresholds) => {
    setError(null);
    settingsSetAfk(next).then(
      () => {
        setAfk(next);
      },
      (e: unknown) => {
        setError(toApiError(e).message);
      },
    );
  };

  const save = (h: number) => {
    setError(null);
    settingsSetPassiveCap(h).then(
      () => {
        setHours(h);
      },
      (e: unknown) => {
        setError(toApiError(e).message);
      },
    );
  };

  return (
    <section className="card settings-card" aria-label="Tracking">
      <h2>Passive and AFK</h2>
      <p className="settings-note">
        Without input, time counts as Passive while a video plays in a visible
        browser tab, the app in front plays sound or is fullscreen, or the
        microphone is in use. In games only a video or the microphone counts.
        Otherwise it is AFK.
      </p>
      {afk !== null && (
        <div className="settings-field">
          <span className="settings-label">Idle after, in seconds</span>
          <div className="settings-inline">
            {THRESHOLDS.map(({ key, label }) => (
              <span key={key} className="settings-chip">
                {label}
                <SecondsField
                  label={`${label}: idle after, seconds`}
                  value={afk[key]}
                  onSave={(s) => {
                    if (s !== null) saveAfk({ ...afk, [key]: s });
                  }}
                />
              </span>
            ))}
          </div>
          <span className="settings-hint">
            Without input for this long ({MIN_AFK_S}–{MAX_AFK_S} s), the time
            since the last input becomes Passive or AFK.
          </span>
        </div>
      )}
      {hours !== null && (
        <label className="settings-field">
          <span className="settings-label">
            Passive limit{" "}
            <input
              type="number"
              className="control session-keep"
              min={1}
              max={MAX_PASSIVE_CAP_H}
              value={hours}
              onChange={(e) => {
                const h = clampPassiveCap(Number(e.target.value));
                if (h !== null) save(h);
              }}
            />{" "}
            h
          </span>
          <span className="settings-hint">
            Without input for longer than this, time counts as AFK even if a
            video is still playing.
          </span>
        </label>
      )}
      {error && <p className="error">{error}</p>}
    </section>
  );
}

function BrowserExtensionCard() {
  const [status, setStatus] = useState<BrowserStatus | null>(null);
  const [now, setNow] = useState(() => Date.now());
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [done, setDone] = useState(false);

  useEffect(() => {
    let cancelled = false;
    const load = () => {
      browserStatus().then(
        (s) => {
          if (cancelled) return;
          setStatus(s);
          setNow(Date.now());
          setError(null);
        },
        (e: unknown) => {
          if (!cancelled) setError(toApiError(e).message);
        },
      );
    };
    load();
    const id = setInterval(load, REFRESH_MS);
    return () => {
      cancelled = true;
      clearInterval(id);
    };
  }, []);

  const reregister = () => {
    setBusy(true);
    setDone(false);
    browserReregister().then(
      () => {
        setBusy(false);
        setDone(true);
        setError(null);
      },
      (e: unknown) => {
        setBusy(false);
        setError(toApiError(e).message);
      },
    );
  };

  const setPopupSeconds = (on: boolean) => {
    if (status) setStatus({ ...status, popup_show_seconds: on });
    browserSetPopupSeconds(on).catch((e: unknown) => {
      setError(toApiError(e).message);
    });
  };

  const rows = status ? linkRows(status.browsers, now) : [];
  return (
    <section className="card settings-card" aria-label="Browser extension">
      <div>
        <h2>Browser extension</h2>
        <p className="settings-note">
          Sends the active tab&apos;s site to this app over a local pipe.
          Nothing leaves your PC.
        </p>
      </div>
      {status && (
        <>
          <ul className="browser-links">
            {rows.map((r) => (
              <li key={r.id}>
                <span className="browser-name">{r.name}</span>
                <span className={`browser-state ${r.state}`}>
                  <span className="browser-dot" />
                  {r.stateLabel}
                </span>
                <span className="browser-detail">{r.detail}</span>
              </li>
            ))}
          </ul>
          <dl className="settings-facts">
            <dt>Extension ID</dt>
            <dd className="settings-path">{status.extension_id}</dd>
            <dt>Native host</dt>
            <dd>
              <button
                type="button"
                className="control"
                disabled={busy}
                onClick={reregister}
              >
                Re-register native host
              </button>
              {done && <span className="settings-hint inline"> Done.</span>}
              {status.register_error && (
                <p className="settings-warning">
                  Last registration failed: {status.register_error}
                </p>
              )}
            </dd>
          </dl>
          <label className="settings-row">
            <input
              type="checkbox"
              checked={status.popup_show_seconds}
              onChange={(e) => {
                setPopupSeconds(e.target.checked);
              }}
            />
            <span>
              <span className="settings-label">Show seconds in the popup</span>
              <span className="settings-hint">
                The site and today&apos;s times tick every second while the
                popup is open. Off: whole minutes.
              </span>
            </span>
          </label>
          <div className="settings-field">
            <span className="settings-label">Install in Chrome</span>
            <ol className="settings-steps">
              <li>Open chrome://extensions and turn on Developer mode.</li>
              <li>
                Load unpacked → the browser-extension folder
                {status.extension_dir && (
                  <>
                    :{" "}
                    <span className="settings-path">
                      {status.extension_dir}
                    </span>
                  </>
                )}
                .
              </li>
              <li>The status above turns Connected within a few seconds.</li>
            </ol>
            <span className="settings-hint">
              Install the extension in each Chrome profile to see its sites;
              turn on Allow in Incognito so private windows count as Private
              time.
            </span>
          </div>
        </>
      )}
      <p className="settings-note">
        Firefox is not supported yet (planned for later).
      </p>
      {error && <p className="error">{error}</p>}
    </section>
  );
}
