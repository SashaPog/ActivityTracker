import { last } from "../data/list";
import type {
  CategoriesOverview,
  CategoryChange,
  CategoryEntry,
  CategoryHit,
  CategoryRule,
  CategoryRuleDraft,
  CategoryTime,
  Commands,
} from "../../src/api/generated";
import { daysIn, resolve } from "../data/time";
import type { State } from "./state";
import { cut, grouped, used, type Cut } from "./sum";
import { sortedInto, type Thing } from "./who";

type Args<K extends keyof Commands> = Commands[K]["args"];

const thingOf = (c: Cut): Thing | null => {
  const { app, site, page } = c.segment;
  return app ? { app, site, page } : null;
};

const sortedCut = (state: State, c: Cut) => {
  const thing = thingOf(c);
  return thing ? sortedInto(state, thing) : null;
};

const under = (state: State, id: number): number[] => [
  id,
  ...state.categories
    .filter((c) => c.parent === id)
    .flatMap((c) => under(state, c.id)),
];

export function categoryTimes(state: State, cuts: Cut[]) {
  const own = new Map<number, number>();
  let uncategorized = 0;
  for (const c of cuts) {
    const sorted = sortedCut(state, c);
    const ms = used([c]);
    if (!sorted || c.who?.kind === "private") continue;
    if (sorted.category === null) uncategorized += ms;
    else own.set(sorted.category, (own.get(sorted.category) ?? 0) + ms);
  }
  const categories: CategoryTime[] = state.categories.map((c) => ({
    id: c.id,
    own_ms: own.get(c.id) ?? 0,
    total_ms: under(state, c.id).reduce((ms, id) => ms + (own.get(id) ?? 0), 0),
  }));
  return {
    categories,
    uncategorized_ms: uncategorized,
    private_ms: used(cuts.filter((c) => c.who?.kind === "private")),
  };
}

export function levelTimes(state: State, cuts: Cut[]): number[] {
  const levels = [0, 0, 0, 0, 0];
  for (const c of cuts) {
    const sorted = sortedCut(state, c);
    if (sorted) levels[sorted.level] = (levels[sorted.level] ?? 0) + used([c]);
  }
  return levels;
}

function pages(group: Cut[]) {
  const byTitle = grouped(group, (c) => c.segment.page?.title ?? null);
  return [...byTitle]
    .map(([title, cuts]) => ({
      title,
      url: cuts[0]?.segment.page?.url ?? null,
      ms: used(cuts),
    }))
    .sort((a, b) => b.ms - a.ms);
}

function entry(state: State, group: Cut[]): CategoryEntry {
  const first = group[0];
  const who = first.who as NonNullable<Cut["who"]>;
  const sorted = sortedCut(state, first);
  return {
    kind: who.kind,
    category: sorted?.category ?? null,
    name: who.name ?? "Private time",
    value: who.value,
    ms: used(group),
    level_ms:
      who.kind === "private" ? [0, 0, 0, 0, 0] : levelTimes(state, group),
    game: who.block === "games",
    rules: sorted?.rules ?? [],
    pages: who.kind === "site" ? pages(group) : [],
  };
}

function entries(state: State, cuts: Cut[]): CategoryEntry[] {
  const keyOf = (c: Cut) =>
    c.who ? `${c.who.id} ${String(sortedCut(state, c)?.category ?? "")}` : null;
  return [...grouped(cuts, keyOf).values()]
    .map((group) => entry(state, group))
    .filter((e) => e.ms > 0)
    .sort((a, b) => b.ms - a.ms);
}

function overview(
  state: State,
  a: Args<"categories_overview">,
): CategoriesOverview {
  const range = resolve(a.range);
  const cuts = cut(state, range);
  const days = daysIn(range).filter(
    (day) => resolve({ kind: "day", day }).from_ms <= state.now,
  );
  return {
    ...categoryTimes(state, cuts),
    levels: levelTimes(state, cuts),
    total_ms: used(cuts),
    entries: entries(state, cuts),
    days:
      days.length < 2
        ? []
        : days.map((day) => ({
            day,
            ...categoryTimes(state, cut(state, resolve({ kind: "day", day }))),
          })),
  };
}

const everything = (state: State) =>
  entries(state, cut(state, { from_ms: 0, to_ms: state.now }));

/** One title rule that loses to two others, so that the lines can be seen. */
function sample(state: State) {
  const loser = state.rules.find((r) => r.match_type === "title");
  if (!loser) return [];
  return state.rules
    .filter((r) => r.match_type === "app" && r.category !== loser.category)
    .slice(-2)
    .map((winner) => ({ rule: loser.id, loses_to: winner.id }));
}

function conflicts(state: State) {
  const same = state.rules.flatMap((r) => {
    const over = state.rules.find(
      (o) =>
        o.id !== r.id &&
        o.enabled &&
        r.enabled &&
        o.match_type === r.match_type &&
        o.pattern === r.pattern &&
        !o.title_contains &&
        !r.title_contains &&
        o.id > r.id,
    );
    return over ? [{ rule: r.id, loses_to: over.id }] : [];
  });
  return [...same, ...sample(state)];
}

function undoOf(state: State) {
  const step = last(state.undo);
  if (!step) return null;
  const before = new Map(step.rules.map((r) => [r.id, r]));
  const now = new Map(state.rules.map((r) => [r.id, r]));
  const changed = step.rules.filter((r) => {
    const current = now.get(r.id);
    return current && JSON.stringify(current) !== JSON.stringify(r);
  });
  return {
    made_ms: step.made_ms,
    removes: state.rules.filter((r) => !before.has(r.id)),
    restores: step.rules.filter((r) => !now.has(r.id)),
    reverts: changed,
  };
}

function page(state: State) {
  return {
    categories: state.categories,
    rules: state.rules,
    levels: state.levels,
    undo: undoOf(state),
    aliases: state.categoryAliases,
    conflicts: conflicts(state),
  };
}

function saveRule(state: State, draft: CategoryRuleDraft) {
  const id = draft.id ?? Math.max(0, ...state.rules.map((r) => r.id)) + 1;
  const rule: CategoryRule = { ...draft, id, rank: 0 };
  const at = state.rules.findIndex((r) => r.id === id);
  state.rules =
    at < 0
      ? [...state.rules, rule]
      : state.rules.map((r) => (r.id === id ? rule : r));
}

type Change<K> = Extract<CategoryChange, { kind: K }>;

function addCategory(state: State, c: Change<"add_category">) {
  const id = Math.max(...state.categories.map((x) => x.id)) + 1;
  const { parent, name, color, productivity } = c;
  state.categories = [
    ...state.categories,
    { id, parent, name, color, productivity },
  ];
}

function editCategory(state: State, c: Change<"edit_category">) {
  const { id, name, color, productivity } = c;
  state.categories = state.categories.map((x) =>
    x.id === id ? { ...x, name, color, productivity } : x,
  );
}

function moveCategory(state: State, c: Change<"move_category">) {
  const rest = state.categories.filter((x) => x.id !== c.id);
  const moved = state.categories
    .filter((x) => x.id === c.id)
    .map((x) => ({ ...x, parent: c.parent }));
  const siblings = rest.filter((x) => x.parent === c.parent);
  const at =
    c.index < siblings.length ? rest.indexOf(siblings[c.index]) : rest.length;
  rest.splice(at, 0, ...moved);
  state.categories = rest;
}

function deleteCategory(state: State, c: Change<"delete_category">) {
  const gone = under(state, c.id);
  state.categories = state.categories.filter((x) => !gone.includes(x.id));
  state.rules = state.rules.map((r) =>
    r.category !== null && gone.includes(r.category)
      ? { ...r, category: c.to }
      : r,
  );
  state.undo = [];
}

const CHANGES: {
  [K in CategoryChange["kind"]]: (s: State, c: Change<K>) => void;
} = {
  add_category: addCategory,
  edit_category: editCategory,
  move_category: moveCategory,
  delete_category: deleteCategory,
  save_rule: (s, c) => {
    saveRule(s, c.rule);
  },
  save_rules: (s, c) => {
    for (const rule of c.rules) saveRule(s, rule);
  },
  delete_rule: (s, c) => {
    s.rules = s.rules.filter((r) => r.id !== c.id);
  },
  move_rule_up: (s, c) => {
    const rule = s.rules.find((r) => r.id === c.id);
    if (rule) s.rules = [...s.rules.filter((r) => r.id !== c.id), rule];
  },
  reset_colors: () => undefined,
};

function apply(state: State, change: CategoryChange) {
  const step = { made_ms: Date.now(), rules: state.rules };
  const run = CHANGES[change.kind] as (s: State, c: CategoryChange) => void;
  run(state, change);
  if (state.rules !== step.rules && change.kind !== "delete_category") {
    state.undo.push(step);
  }
}

function preview(state: State, a: Args<"categories_preview">) {
  const after = { ...state, undo: [] };
  apply(after, a.change);
  const cuts = cut(state, {
    from_ms: state.now - 30 * 86_400_000,
    to_ms: state.now,
  });
  const side = (s: State, c: Cut) => {
    const sorted = sortedCut(s, c);
    return { category: sorted?.category ?? null, level: sorted?.level ?? 2 };
  };
  const moves = grouped(cuts, (c) => {
    const [from, to] = [side(state, c), side(after, c)];
    const same = JSON.stringify(from) === JSON.stringify(to);
    return !c.who || same ? null : JSON.stringify([from, to]);
  });
  const list = [...moves].map(([key, group]) => {
    const [from, to] = JSON.parse(key) as ReturnType<typeof side>[];
    return { ms: used(group), from, to };
  });
  return {
    moves: list.sort((x, y) => y.ms - x.ms),
    activities: [...moves.values()].flat().length,
    covers_ms: list.reduce((ms, m) => ms + m.ms, 0),
  };
}

export const categoryCommands = {
  categories_get: page,
  categories_overview: overview,
  categories_preview: preview,
  categories_uncategorized: (state: State) =>
    everything(state).filter(
      (e) => e.category === null && e.kind !== "private",
    ),
  categories_search: (state: State, a: Args<"categories_search">) => {
    const text = a.text.toLowerCase();
    const holds = (s: string) => s.toLowerCase().includes(text);
    const hits = everything(state).flatMap<CategoryHit>((entry) => {
      if (holds(`${entry.name} ${entry.value}`)) {
        return [{ entry, found_in: null }];
      }
      const page = entry.pages.find((p) => holds(p.title));
      return page ? [{ entry, found_in: page.title }] : [];
    });
    const byPage = (hit: CategoryHit) => Number(hit.found_in !== null);
    return hits.sort((a, b) => byPage(a) - byPage(b)).slice(0, 8);
  },
  categories_change: (state: State, a: Args<"categories_change">) => {
    apply(state, a.change);
  },
  categories_undo: (state: State) => {
    const step = state.undo.pop();
    if (step) state.rules = step.rules;
    return step !== undefined;
  },
  categories_levels: (state: State, a: Args<"categories_levels">) => {
    state.levels = a.names;
  },
  categories_alias: (state: State, a: Args<"categories_alias">) => {
    state.categoryAliases = state.categoryAliases.map((x) =>
      x.id === a.alias ? { ...x, category: a.category ?? null } : x,
    );
  },
};
