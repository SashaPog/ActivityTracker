import type {
  CountEntry,
  CountHow,
  CountList,
  CountPart,
  CountSeen,
} from "../../api";
import { formatDuration } from "../../format";

/** The words of one part's page (SPEC §9.7). */
export interface PartText {
  title: string;
  intro: string;
  rules: [string, string][];
  /** What the time column of "Seen lately" is. */
  column: string;
  hints: Record<CountList, string>;
  /** The heading over a list's names: what being in it means. */
  means: Record<CountList, string>;
  /** What the allow list loses. */
  warning: string;
}

export const PARTS: Record<CountPart, PartText> = {
  passive: {
    title: "Passive",
    intro:
      "When you don't touch anything longer than “Idle after”, the time stays passive only if something below happens. Otherwise it is AFK.",
    rules: [
      ["Sound", "The app in front plays sound. Not for games."],
      [
        "Video",
        "A video plays in the window in front. A video elsewhere doesn't count.",
      ],
      ["Fullscreen", "The app covers the whole screen. Not for games."],
      ["Microphone", "For the app that holds the call, and for games."],
    ],
    column: "Passive time, last 7 days",
    hints: {
      block:
        "Everything can be passive except what is in this list. What is in it is AFK when you are idle.",
      allow: "Only what is in this list can be passive.",
    },
    means: { block: "Never passive", allow: "Can be passive" },
    warning:
      "Everything that is not in the allow list becomes AFK when you are idle, and AFK is not used time. Past time is not changed.",
  },
  background: {
    title: "Background",
    intro:
      "What plays beside the window in front is shown apart and is never part of used time.",
    rules: [
      [
        "On screen",
        "It can be heard, and its window can be seen beside the one in front.",
      ],
      [
        "Sound only",
        "It can be heard and can't be seen. Music is always here.",
      ],
      ["Never", "Games, and the window in front."],
    ],
    column: "Where it went, last 7 days",
    hints: {
      block: "Everything is recorded except what is in this list.",
      allow: "Only what is in this list is recorded.",
    },
    means: { block: "Not recorded", allow: "Recorded" },
    warning:
      "A new app or site is not recorded until you add it to the allow list. Its background time is lost and can't be restored.",
  },
};

export const LIST_NAMES: Record<CountList, string> = {
  block: "Block list",
  allow: "Allow list",
};

const HOW: Record<CountHow, string> = {
  mic: "Microphone",
  video: "Video",
  sound: "Sound",
  fullscreen: "Fullscreen",
  on_screen: "On screen",
  sound_only: "Sound only",
};

/** "Video · 5 h 10 min". */
export function seenText(seen: CountSeen): string {
  return `${HOW[seen.how]} · ${formatDuration(seen.ms)}`;
}

/** The blocks of "Seen lately", each with what is in it; empty ones left out. */
export function seenGroups(seen: CountSeen[]): [string, CountSeen[]][] {
  const groups: [string, CountSeen[]][] = [
    ["Apps", seen.filter((s) => s.entry.kind === "app")],
    ["Sites", seen.filter((s) => s.entry.kind === "site")],
    ["Games", seen.filter((s) => s.entry.kind === "game")],
  ];
  return groups.filter(([, rows]) => rows.length > 0);
}

export function sameEntry(a: CountEntry, b: CountEntry): boolean {
  return a.id === b.id && (a.kind === "site") === (b.kind === "site");
}
