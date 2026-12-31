import { emit } from "@tauri-apps/api/event";
import {
  OVERLAY_EVENT,
  type Commands,
  type OverlayPayload,
  type OverlaySettings,
  type WidgetPayload,
  type Widgets,
} from "../../src/api/generated";
import { dayOf, resolve } from "../data/time";
import { categoryTimes } from "./categories";
import type { State } from "./state";
import { cut, totals } from "./sum";

type Args<K extends keyof Commands> = Commands[K]["args"];

const WIDGETS = [
  ["pill", "A · Mini pill", "app|App,session|Session time,afk|AFK in session"],
  [
    "card",
    "B · Card",
    "state|App and state,session|Session time,bar|Today's state bar,today|Today used / AFK,app_today|App today",
  ],
  [
    "blocks",
    "C · Blocks",
    "app|App and session,browser|Browser,games|Games,apps|Apps,today|Today used",
  ],
  [
    "categories",
    "D · Categories",
    "app|App and session,top|Top categories,today|Today used",
  ],
] as const;

const items = (list: string) =>
  list.split(",").map((pair) => {
    const [key = "", label = ""] = pair.split("|");
    return { key, label };
  });

const widgets = (): Widgets => ({
  order: WIDGETS.map(([id]) => id),
  widgets: Object.fromEntries(
    WIDGETS.map(([id]) => [
      id,
      {
        on: true,
        items: {},
        position: { type: "corner", corner: "top_right" },
      },
    ]),
  ),
});

let settings: OverlaySettings = {
  enabled: true,
  visible: true,
  hotkey: "Ctrl+Shift+O",
  layout: "combined",
  position: { type: "corner", corner: "top_right" },
  widgets: widgets(),
  opacity: 90,
  auto_hide: "games",
  session_rule: "keep",
  session_keep_min: 5,
  show_seconds: true,
};
const defaults: OverlaySettings = {
  ...settings,
  opacity: 85,
  auto_hide: "off",
};
let moving = false;

const status = () => ({
  settings,
  defaults,
  widgets: WIDGETS.map(([id, name, list]) => ({
    id,
    name,
    hint: "",
    items: items(list),
    available: true,
  })),
  hotkey_error: null,
  move_mode: moving,
});

function today(state: State) {
  const cuts = cut(state, resolve({ kind: "day", day: dayOf(state.now) }));
  const front = [...cuts].reverse().find((c) => c.who);
  const block = (name: string) =>
    totals(cuts.filter((c) => c.who?.block === name)).used_ms;
  return {
    cuts,
    all: totals(cuts),
    name: front?.who?.name ?? "Desktop",
    blocks: [block("browser"), block("apps"), block("games")] as const,
  };
}

function topCategories(state: State, cuts: ReturnType<typeof cut>) {
  const times = categoryTimes(state, cuts).categories;
  const rows = state.categories
    .filter((c) => c.parent === null)
    .map((c) => ({
      name: c.name,
      color: c.color,
      ms: times.find((t) => t.id === c.id)?.total_ms ?? 0,
    }))
    .sort((a, b) => b.ms - a.ms);
  const sum = rows.reduce((ms, r) => ms + r.ms, 0) || 1;
  return rows
    .slice(0, 3)
    .map((r) => ({ ...r, share: Math.round((r.ms / sum) * 100) }));
}

const HEIGHTS: Record<string, number> = {
  pill: 34,
  card: 160,
  blocks: 140,
  categories: 130,
};

function payload(state: State): OverlayPayload {
  const t = today(state);
  const panel = (id: string, list: string): WidgetPayload => ({
    id,
    on: items(list).map((i) => i.key),
    height: HEIGHTS[id] ?? 100,
    categories: topCategories(state, t.cuts),
    label: { type: "app", name: t.name },
    site: null,
    state: "active",
    session_ms: 1_520_000,
    session_afk_ms: 95_000,
    bar: {
      active_ms: t.all.active_ms,
      passive_ms: t.all.passive_ms,
      afk_ms: t.all.afk_ms,
      pending_ms: 0,
    },
    used_ms: t.all.used_ms,
    afk_ms: t.all.afk_ms,
    app_line: {
      label: { type: "app", name: t.name },
      used_ms: 5_400_000,
      afk_ms: 300_000,
      site: { domain: "example.com", today_ms: 1_200_000 },
    },
    browser_ms: t.blocks[0],
    apps_ms: t.blocks[1],
    games_ms: t.blocks[2],
  });
  return {
    opacity: settings.opacity / 100,
    move_mode: moving,
    align_right: false,
    align_bottom: false,
    show_seconds: settings.show_seconds,
    panel_min: 190,
    panel_max: 260,
    stack_gap: 8,
    move_inset: 8,
    move_bar: 36,
    widgets: WIDGETS.map(([id, , list]) => panel(id, list)),
  };
}

export const overlayCommands = {
  overlay_get: status,
  overlay_set: (_: State, a: Args<"overlay_set">) => {
    settings = a.settings;
    return status();
  },
  overlay_move_start: () => {
    moving = true;
    return status();
  },
  overlay_move_end: () => {
    moving = false;
  },
  overlay_ready: (state: State) => {
    void emit(OVERLAY_EVENT, payload(state));
  },
  widget_today: (state: State) => {
    const t = today(state);
    return {
      used_ms: t.all.used_ms,
      state_ms: [t.all.active_ms, t.all.passive_ms, t.all.afk_ms],
      block_ms: [...t.blocks],
      now: t.name,
    };
  },
  widget_close: () => undefined,
};
