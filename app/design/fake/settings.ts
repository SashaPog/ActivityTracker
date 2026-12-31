import type {
  AppInfo,
  Commands,
  ModuleInfo,
  Settings,
} from "../../src/api/generated";
import type { State } from "./state";

type Args<K extends keyof Commands> = Commands[K]["args"];

/** `?ledger`: the other layout, with its calm mode. */
const ledger = new URLSearchParams(location.search).has("ledger");

/** `?still`: animations off. */
const still = new URLSearchParams(location.search).has("still");

/** `?light`: the light theme (P.2). */
const light = new URLSearchParams(location.search).has("light");

/** What P.2 adds; not in the app's types until it is built. */
const PROPOSED = { "ui.theme": light ? "light" : "dark" };

const settings: Settings = {
  ...PROPOSED,
  day_start_hour: 4,
  "dashboard.show_seconds": false,
  "dashboard.one_row": [],
  "dashboard.hidden": [],
  "dashboard.order": [],
  "dashboard.block_number": "used",
  "dashboard.strip_span": "last",
  "dashboard.strip_height": "normal",
  "ui.layout": ledger ? "ledger" : "classic",
  "ui.calm": ledger,
  "ui.motion": still ? "off" : "on",
  "ui.time_format": "24h",
  "ui.open_kind": "day",
  "ui.block_levels": {},
  "afk.default_s": 180,
  "afk.browser_s": 300,
  "afk.game_s": 60,
  "afk.passive_cap_h": 3,
  "afk.trust_synthetic": false,
  "popup.show_seconds": true,
  "report.notify": true,
  "privacy.incognito": "time_only",
};

/** What a new install has. */
const DEFAULTS: Settings = {
  ...settings,
  ...{ "ui.theme": "dark" },
  "ui.layout": "classic",
  "ui.calm": false,
  "ui.motion": "on",
};

/** What was chosen stays while the tab is open, over the buttons' own keys. */
const KEPT = "design.settings";

function restore() {
  const kept = JSON.parse(sessionStorage.getItem(KEPT) ?? "{}") as object;
  const fixed = [
    ...(ledger ? ["ui.layout", "ui.calm"] : []),
    ...(still ? ["ui.motion"] : []),
    ...(light ? ["ui.theme"] : []),
  ];
  Object.assign(
    settings,
    Object.fromEntries(
      Object.entries(kept).filter(([k]) => !fixed.includes(k)),
    ),
  );
}
restore();

const MODULES: [string, string, string | null][] = [
  ["browser", "Browser", null],
  ["video", "Video", "browser"],
  ["sound", "Sound", null],
  ["microphone", "Microphone", null],
  ["fullscreen", "Fullscreen", null],
  ["gamepad", "Gamepad", null],
  ["background", "Background layers", "sound"],
  ["categories", "Categories", null],
  ["reports", "Reports", null],
];

const off = new Set<string>();

function modules(): ModuleInfo[] {
  return MODULES.map(([key, name, need]) => {
    const blocked = need !== null && off.has(need);
    return {
      key,
      name,
      chosen: !off.has(key),
      in_effect: !off.has(key) && !blocked,
      blocked_by: blocked
        ? (MODULES.find(([k]) => k === need)?.[1] ?? null)
        : null,
    };
  });
}

function apps(state: State): AppInfo[] {
  const none = { sound: false, video: false, fullscreen: false, mic: false };
  const usual = { sound: true, video: true, fullscreen: true, mic: true };
  return state.world.catalog.apps.map((a, i) => ({
    id: a.id,
    name: a.name,
    exe_name: a.exe,
    kind: a.kind,
    kind_manual: i % 17 === 3,
    auto_kind: a.kind,
    threshold_s: i % 11 === 2 ? 600 : null,
    signals: i % 13 === 4 ? none : null,
    default_threshold_s: a.kind === "game" ? 60 : 180,
    default_signals: usual,
  }));
}

const BROWSERS = [
  ["chrome", "Google Chrome", "connected", 2],
  ["edge", "Microsoft Edge", "no_messages", 1],
  ["brave", "Brave", "not_connected", 0],
] as const;

function browserStatus(state: State) {
  return {
    extension_id: "abcdefghijklmnopabcdefghijklmnop",
    app_version: "0.7.0",
    browsers: BROWSERS.map(([id, name, link, profiles]) => ({
      id,
      name,
      state: link,
      ext_version: profiles ? "0.7.0" : null,
      last_message_ms: profiles ? state.now - 5000 : null,
      profiles,
      incognito_allowed: profiles ? id === "chrome" : null,
      host_registered: true,
    })),
    register_error: null,
    extension_dir: "C:\\Users\\Sample\\AppData\\Local\\ActivityTracker\\ext",
  };
}

export const settingsCommands = {
  settings_get: () => ({ ...settings }),
  settings_defaults: () => DEFAULTS,
  windows_clock_24h: () => true,
  settings_set: (_: State, a: Args<"settings_set">) => {
    Object.assign(settings, a.changes);
    sessionStorage.setItem(KEPT, JSON.stringify(settings));
  },
  modules_get: modules,
  modules_set: (_: State, a: Args<"modules_set">) => {
    if (a.on) off.delete(a.key);
    else off.add(a.key);
    return modules();
  },
  apps_list: apps,
  app_set_kind: () => undefined,
  app_update: () => undefined,
  browser_status: browserStatus,
  browser_reregister: () => undefined,
  autostart_get: () => ({ available: true, enabled: true }),
  autostart_set: () => undefined,
  data_info: () => ({
    db_path: "C:\\Users\\Sample\\AppData\\Local\\ActivityTracker\\data.db",
    db_bytes: 48_500_000,
    version: "0.7.0",
  }),
};
