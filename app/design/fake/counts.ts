import type {
  Commands,
  CountEntry,
  CountPart,
  CountSeen,
  Counts,
} from "../../src/api/generated";
import type { State } from "./state";

type Args<K extends keyof Commands> = Commands[K]["args"];

interface Lists {
  working: Counts["working"];
  hides_past: Counts["hides_past"];
  block: CountEntry[];
  allow: CountEntry[];
}

const empty = (): Lists => ({
  working: null,
  hides_past: [],
  block: [],
  allow: [],
});

const lists: Record<CountPart, Lists> = {
  passive: empty(),
  background: { ...empty(), working: "block" },
};

const HOW = {
  passive: ["video", "sound", "fullscreen", "mic"],
  background: ["on_screen", "sound_only"],
} as const;

function seen(state: State, part: CountPart): CountSeen[] {
  const { apps, sites } = state.world.catalog;
  const things: CountEntry[] = [
    ...apps.slice(0, 40).map((a) => ({
      kind: a.kind === "game" ? ("game" as const) : ("app" as const),
      id: a.id,
      name: a.name,
    })),
    ...sites
      .slice(0, 45)
      .map((s, i) => ({ kind: "site" as const, id: i + 1, name: s.domain })),
  ];
  const how = HOW[part];
  return things.map((entry, i) => ({
    entry,
    how: how[i % how.length] ?? how[0],
    ms: Math.round(36_000_000 / (i + 1)) + 60_000,
  }));
}

export const countCommands = {
  counts_get: (state: State, a: Args<"counts_get">): Counts => ({
    ...lists[a.part],
    seen: seen(state, a.part),
    apps: state.world.catalog.apps.map((x) => x.name),
  }),
  counts_turn: (_: State, a: Args<"counts_turn">) => {
    lists[a.part].working = a.list ?? null;
  },
  counts_hide_past: (_: State, a: Args<"counts_hide_past">) => {
    const past = lists.background.hides_past.filter((l) => l !== a.list);
    lists.background.hides_past = a.on ? [...past, a.list] : past;
  },
  counts_change: (state: State, { changeOf }: Args<"counts_change">) => {
    const { part, list, site, id, listed } = changeOf;
    const found = seen(state, part).find(
      (s) => s.entry.id === id && (s.entry.kind === "site") === site,
    );
    const rest = lists[part][list].filter(
      (e) => !(e.id === id && (e.kind === "site") === site),
    );
    lists[part][list] = listed && found ? [...rest, found.entry] : rest;
  },
  counts_add: (state: State, a: Args<"counts_add">) => {
    const app = state.world.catalog.apps.find((x) => x.name === a.name);
    const entry: CountEntry = {
      kind: app ? "app" : "site",
      id: app?.id ?? 1000 + lists[a.part][a.list].length,
      name: a.name,
    };
    lists[a.part][a.list] = [...lists[a.part][a.list], entry];
  },
};
