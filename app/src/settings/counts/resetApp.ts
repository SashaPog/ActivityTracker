import { appSetKind, appUpdate, type AppInfo } from "../../api";

/** Kind, threshold and signals of an app as they were found. */
export async function resetApp(app: AppInfo): Promise<void> {
  if (app.kind_manual) await appSetKind(app.id, null);
  if (app.threshold_s !== null || app.signals !== null)
    await appUpdate(app.id, null, null);
}
