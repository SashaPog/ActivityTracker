import { windowsClock24h, type Settings } from "./api";

type TimeFormat = Settings["ui.time_format"];

let twelve = false;

/** Applies the setting `ui.time_format` to every time of day shown. */
export async function setTimeFormat(format: TimeFormat): Promise<void> {
  if (format !== "system") twelve = format === "12h";
  else twelve = !(await windowsClock24h().catch(() => true));
}

/** "04:05" or "4:05 AM", in the local zone (the one Rust resolves days in). */
export function localTime(ms: number, second?: "2-digit"): string {
  return new Intl.DateTimeFormat(twelve ? "en-US" : undefined, {
    hour: twelve ? "numeric" : "2-digit",
    minute: "2-digit",
    second,
    hourCycle: twelve ? "h12" : "h23",
  }).format(ms);
}

/** A time for a narrow label: "4 AM" on the hour, else as `localTime`. */
export const tickTime = (ms: number) =>
  twelve ? localTime(ms).replace(":00", "") : localTime(ms);

/** An hour of the day by its number: "18:00" or "6 PM". */
export function hourText(hour: number): string {
  if (!twelve) return `${shortHour(hour)}:00`;
  return `${String(hour % 12 || 12)} ${hour < 12 ? "AM" : "PM"}`;
}

/** The same without minutes: "18" or "6 PM". */
export const shortHour = (hour: number): string =>
  twelve ? hourText(hour) : String(hour).padStart(2, "0");
