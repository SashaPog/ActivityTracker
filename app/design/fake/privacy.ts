import type { Commands, PinStatus, RuleInput } from "../../src/api/generated";
import type { State } from "./state";

type Args<K extends keyof Commands> = Commands[K]["args"];

let pin: string | null = null;
let unlocked = true;
let detailedNeedsPin = false;
let privateMode = false;

const status = (): PinStatus => ({
  has_pin: pin !== null,
  unlocked: pin === null || unlocked,
  locked_until_ms: null,
  detailed_requires_pin: detailedNeedsPin,
});

const withRule = (rule: RuleInput, id: number) => ({ id, ...rule });

function addRule(state: State, a: Args<"privacy_add">) {
  const id = Math.max(0, ...state.privacy.map((r) => r.id)) + 1;
  state.privacy = [...state.privacy, withRule(a.rule, id)];
  const name = a.rule.alias;
  if (name && !state.aliases.some((x) => x.name === name)) {
    state.aliases = [...state.aliases, { id: state.aliases.length + 1, name }];
  }
  return a.applyPast ? 42 : 0;
}

function covers(state: State, a: Args<"privacy_covers">) {
  return state.world.segments.filter(
    (s) => s.site?.domain === a.pattern || s.app?.exe === a.pattern,
  ).length;
}

function search(state: State, a: Args<"privacy_search">) {
  const text = a.text.toLowerCase();
  const { sites, apps } = state.world.catalog;
  return [
    ...sites
      .filter((s) => s.domain.includes(text))
      .map((s) => ({ match_type: "domain" as const, pattern: s.domain })),
    ...apps
      .filter((x) => x.exe.includes(text))
      .map((x) => ({ match_type: "app" as const, pattern: x.exe })),
  ].slice(0, 40);
}

export const privacyCommands = {
  privacy_get: (state: State) => ({
    locked: pin !== null && !unlocked,
    rules: pin !== null && !unlocked ? [] : state.privacy,
    aliases: state.aliases,
  }),
  privacy_add: addRule,
  privacy_update: (state: State, a: Args<"privacy_update">) => {
    state.privacy = state.privacy.map((r) =>
      r.id === a.id ? withRule(a.rule, a.id) : r,
    );
  },
  privacy_delete: (state: State, a: Args<"privacy_delete">) => {
    state.privacy = state.privacy.filter((r) => r.id !== a.id);
    return a.restore ? 12 : 0;
  },
  privacy_test: (state: State, a: Args<"privacy_test">) =>
    state.privacy.filter((r) => a.text.includes(r.pattern)),
  privacy_search: search,
  privacy_covers: covers,
  privacy_take_request: () => null,
  alias_rename: (state: State, a: Args<"alias_rename">) => {
    state.aliases = state.aliases.map((x) =>
      x.id === a.id ? { ...x, name: a.name } : x,
    );
  },
  alias_delete: (state: State, a: Args<"alias_delete">) => {
    state.aliases = state.aliases.filter((x) => x.id !== a.id);
  },
  private_mode_get: () => privateMode,
  private_mode_set: (_: State, a: Args<"private_mode_set">) => {
    privateMode = a.on;
  },
  pin_status: status,
  pin_set: (_: State, a: Args<"pin_set">) => {
    pin = a.pin;
    unlocked = true;
    return status();
  },
  pin_unlock: (_: State, a: Args<"pin_unlock">) => {
    unlocked = a.pin === pin;
    return status();
  },
  pin_lock: () => {
    unlocked = false;
  },
  pin_touch: () => undefined,
  pin_remove: () => {
    pin = null;
    return status();
  },
  pin_reset: () => {
    pin = null;
    return status();
  },
  pin_set_detailed: (_: State, a: Args<"pin_set_detailed">) => {
    detailedNeedsPin = a.on;
    return status();
  },
};
