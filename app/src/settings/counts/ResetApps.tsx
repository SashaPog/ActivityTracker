import { useState } from "react";
import { appSetKind, appUpdate, type AppInfo } from "../../api";
import { Dialog, DialogActions } from "../../shell/Dialog";
import { isCustomized } from "../appRules";

/** Kind, threshold and signals of an app as they were found. */
async function reset(app: AppInfo): Promise<void> {
  if (app.kind_manual) await appSetKind(app.id, null);
  if (app.threshold_s !== null || app.signals !== null)
    await appUpdate(app.id, null, null);
}

/** Takes back everything changed by hand in "Apps and games". */
export function ResetApps(props: {
  apps: AppInfo[];
  save: (change: Promise<void>) => void;
}) {
  const { apps, save } = props;
  const [asking, setAsking] = useState(false);
  const changed = apps.filter(isCustomized);
  const close = () => {
    setAsking(false);
  };
  return (
    <>
      <button
        type="button"
        className="control"
        disabled={changed.length === 0}
        onClick={() => {
          setAsking(true);
        }}
      >
        Back to defaults
      </button>
      {asking && (
        <Dialog title="Back to defaults?" onClose={close}>
          <form
            onSubmit={(e) => {
              e.preventDefault();
              save(Promise.all(changed.map(reset)).then(() => undefined));
              close();
            }}
          >
            <p>
              {changed.length} changed by hand:{" "}
              {changed
                .map((a) => a.name)
                .slice(0, 5)
                .join(", ")}
              {changed.length > 5 && ` and ${String(changed.length - 5)} more`}.
              Kind, idle time and signals go back to automatic.
            </p>
            <DialogActions action="Reset" onClose={close} careful />
          </form>
        </Dialog>
      )}
    </>
  );
}
