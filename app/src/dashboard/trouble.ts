import type { Trouble } from "../api";

/** What the dashboard says while nothing is recorded (task F.1.5). */
export interface TroubleText {
  title: string;
  text: string;
  /** Whether the app can do something about it ("Record again now"). */
  canRecordAgain: boolean;
}

export function troubleText(
  trouble: Trouble,
  moment: (ms: number) => string = (ms) => new Date(ms).toLocaleString(),
): TroubleText {
  switch (trouble.type) {
    case "write_failed":
      return {
        title: "Nothing is being saved",
        text: "The database can't be written, for example because the disk is full. Free some space: what is recorded meanwhile is saved then. Don't quit the app before that.",
        canRecordAgain: false,
      };
    case "clock_behind":
      return {
        title: "Nothing is being recorded",
        text: `The computer's clock is behind the time already saved, so recording waits until ${moment(trouble.until_ms)}. If the clock is wrong, set it right. If it is right now (it was ahead before), you can remove what is saved after this moment and record again.`,
        canRecordAgain: true,
      };
  }
}
