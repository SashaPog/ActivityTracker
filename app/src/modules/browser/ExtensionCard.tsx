import { useState } from "react";
import {
  browserReregister,
  browserStatus,
  settingsSet,
  type BrowserStatus,
} from "../../api";
import { SwitchRow } from "../../settings/SwitchRow";
import { usePage, useSave } from "../../settings/pageState";
import { linkRows, outdatedExtensions } from "./browserLinks";
import "./browser.css";

/** How often the extension status refreshes while the page is open. */
const REFRESH_MS = 2_000;

function BrowserList({ status, now }: { status: BrowserStatus; now: number }) {
  const outdated = outdatedExtensions(status.browsers, status.app_version);
  return (
    <>
      <ul className="browser-links">
        {linkRows(status.browsers, now).map((r) => (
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
      {outdated.length > 0 && (
        <p className="settings-warning">
          The extension in {outdated.join(", ")} is from another version. Open
          the browser&apos;s extensions page and click reload (↻) on Activity
          Tracker.
        </p>
      )}
    </>
  );
}

/** The extension's id and the button that writes the native host's entries again. */
function NativeHost({ status }: { status: BrowserStatus }) {
  const { error, save } = useSave();
  const [busy, setBusy] = useState(false);
  const [done, setDone] = useState(false);
  const reregister = () => {
    setBusy(true);
    setDone(false);
    const task = browserReregister().finally(() => {
      setBusy(false);
    });
    save(task, () => {
      setDone(true);
    });
  };
  return (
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
        {error && <p className="error">{error}</p>}
      </dd>
    </dl>
  );
}

function InstallSteps({ dir }: { dir: string | null }) {
  return (
    <div className="settings-field">
      <span className="settings-label">Install the extension</span>
      <ol className="settings-steps">
        <li>
          Open chrome://extensions (in Edge: edge://extensions) and turn on
          Developer mode.
        </li>
        <li>
          Click Load unpacked and paste the path of this folder
          {dir && (
            <>
              : <span className="settings-path">{dir}</span>
            </>
          )}
        </li>
        <li>The status above turns Connected within a few seconds.</li>
      </ol>
      <span className="settings-hint">
        The browser lists access to all websites: it is used only to see whether
        a video is playing on a page.
      </span>
      <span className="settings-hint">
        Install it in each browser profile to see its sites. Turn on Allow in
        Incognito (in its Details) so private windows count as Private time.
      </span>
      <span className="settings-hint">
        After each update of this app, click reload (↻) on Activity Tracker on
        the extensions page.
      </span>
    </div>
  );
}

/** Settings → Tracking → Browser extension (task 4.7). */
export function BrowserExtensionCard() {
  const page = usePage(browserStatus, { refreshMs: REFRESH_MS });
  const { value: status, setValue } = page;
  const { error, save } = useSave();

  const setPopupSeconds = (on: boolean) => {
    setValue((s) => s && { ...s, popup_show_seconds: on });
    save(settingsSet({ "popup.show_seconds": on }));
  };

  return (
    <section className="card settings-card" aria-label="Browser extension">
      <div>
        <h2>Browser extension</h2>
        <p className="settings-note">
          Optional: shows which sites you use. Without it the browser counts as
          one app. It sends the active tab to this app only; nothing leaves your
          PC.
        </p>
      </div>
      {status && (
        <>
          <BrowserList status={status} now={page.loadedAt} />
          <NativeHost status={status} />
          <SwitchRow
            label="Show seconds in the popup"
            hint="The site and today's times tick every second while the popup is open. Off: whole minutes."
            checked={status.popup_show_seconds}
            onChange={setPopupSeconds}
          />
          <InstallSteps dir={status.extension_dir} />
        </>
      )}
      <p className="settings-note">
        Firefox is not supported yet (planned for later).
      </p>
      {(error ?? page.error) && <p className="error">{error ?? page.error}</p>}
    </section>
  );
}
