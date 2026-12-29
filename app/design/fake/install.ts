import { emit } from "@tauri-apps/api/event";
import { LIVE_EVENT } from "../../src/api/generated";
import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import type { Commands, Live } from "../../src/api/generated";
import { makeWorld } from "../data/world";
import { categoryCommands } from "./categories";
import { countCommands } from "./counts";
import { overlayCommands } from "./overlay";
import { pageCommands } from "./pages";
import { privacyCommands } from "./privacy";
import { reportCommands } from "./report";
import { settingsCommands } from "./settings";
import { startState, type State } from "./state";
import { statsCommands } from "./stats";

let paused = false;

const live = (state: State): Live => ({
  settled_ms: state.now,
  now_ms: Date.now(),
  days: [],
  now: {
    label: { type: "app", name: "Visual Studio Code" },
    site: null,
    state: "active",
    since_ms: state.now - 1_520_000,
    pending_since_ms: null,
    row: null,
    page: null,
    playing: [
      { watched: false, label: { type: "app", name: "Spotify" }, site: null },
    ],
  },
  trouble: null,
});

const coreCommands = {
  live_now: live,
  live_set_detail: () => undefined,
  record_again: () => undefined,
  tracking_status: () => ({ paused, paused_until_ms: null }),
  tracking_pause: () => {
    paused = true;
  },
  tracking_resume: () => {
    paused = false;
  },
};

/** Every command of the app; the type says none is left out. */
const commands: {
  [K in keyof Commands]: (
    state: State,
    args: Commands[K]["args"],
  ) => Commands[K]["result"];
} = {
  ...coreCommands,
  ...statsCommands,
  ...pageCommands,
  ...reportCommands,
  ...categoryCommands,
  ...privacyCommands,
  ...settingsCommands,
  ...countCommands,
  ...overlayCommands,
};

type AnyCommand = (state: State, args: unknown) => unknown;

/** Puts made-up answers where the app's Rust side would be. */
export function installFake(window_: string, empty: boolean) {
  const now = Date.now();
  const state = startState(makeWorld(now, empty), now);
  mockWindows(window_);
  mockIPC(
    (command, args) => {
      const run = (commands as Record<string, AnyCommand>)[command];
      if (command in commands) return structuredClone(run(state, args));
      console.warn(`No made-up answer for ${command}`);
      return null;
    },
    { shouldMockEvents: true },
  );
  // As the app does: without new events "Now" would be forgotten in seconds.
  setInterval(() => void emit(LIVE_EVENT, live(state)), 2000);
}
