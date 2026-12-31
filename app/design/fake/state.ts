import type {
  Alias,
  CategoriesPage,
  CategoryRule,
  PrivacyRule,
} from "../../src/api/generated";
import type { World } from "../data/world";

/** What the pages can change; it lives until the page is loaded again. */
export interface State {
  world: World;
  now: number;
  categories: CategoriesPage["categories"];
  rules: CategoryRule[];
  levels: string[];
  categoryAliases: CategoriesPage["aliases"];
  undo: { made_ms: number; rules: CategoryRule[] }[];
  privacy: PrivacyRule[];
  aliases: Alias[];
}

function startRules(world: World): CategoryRule[] {
  return world.catalog.homes.map((home, i) => ({
    id: i + 1,
    rank: 0,
    match_type: home.domain ? "domain" : "app",
    pattern: home.pattern,
    title_contains: null,
    category: home.category,
    productivity: null,
    enabled: true,
  }));
}

function extraRules(first: number): CategoryRule[] {
  const make = (i: number, more: Partial<CategoryRule>): CategoryRule => ({
    id: first + i,
    rank: 0,
    match_type: "title",
    pattern: "Release notes",
    title_contains: null,
    category: 2,
    productivity: null,
    enabled: true,
    ...more,
  });
  return [
    make(0, {}),
    make(1, { match_type: "url_prefix", pattern: "youtube.com/page-2" }),
    make(2, {
      match_type: "domain",
      pattern: "music.youtube.com",
      category: 16,
    }),
    make(3, { match_type: "app_kind", pattern: "game", category: 7 }),
    make(4, { pattern: "Invoice", enabled: false, category: 3 }),
    make(5, {
      match_type: "domain",
      pattern: "youtube.com",
      title_contains: "Reference",
      productivity: 1,
    }),
  ];
}

const PRIVATE: [PrivacyRule["match_type"], string, PrivacyRule["level"]][] = [
  ["domain", "bank.example.com", "alias"],
  ["domain", "wise.com", "alias"],
  ["app", "keepass.exe", "ignore"],
  ["title", "Diary", "hidden"],
  ["url", "example.com/private", "ignore"],
  ["domain", "reddit.com", "alias"],
];

const aliasFor = (pattern: string) =>
  pattern === "reddit.com" ? "Reading" : "Banking";

function privacyRules(): PrivacyRule[] {
  const known = PRIVATE.map(([match_type, pattern, level], i) => ({
    id: i + 1,
    match_type,
    pattern,
    level,
    alias: level === "alias" ? aliasFor(pattern) : null,
    record_duration: i !== 4,
    // Every other alias rule kept the real names, to show both ways.
    keep_name: level === "alias" ? i % 2 === 0 : null,
  }));
  const more = Array.from({ length: 34 }, (_, i) => ({
    id: PRIVATE.length + i + 1,
    match_type: "domain" as const,
    pattern: `hidden${String(i + 1)}.example.net`,
    level: "hidden" as const,
    alias: null,
    record_duration: true,
    keep_name: null,
  }));
  const ignored = Array.from({ length: 18 }, (_, i) => ({
    id: PRIVATE.length + more.length + i + 1,
    match_type: "app" as const,
    pattern: `vault${String(i + 1)}.exe`,
    level: "ignore" as const,
    alias: null,
    record_duration: i % 3 !== 0,
    keep_name: null,
  }));
  return [...known, ...more, ...ignored];
}

export function startState(world: World, now: number): State {
  const rules = startRules(world);
  const aliasNames = [
    ...["Banking", "Reading", "Health", "Family", "Side job"],
    ...Array.from({ length: 27 }, (_, i) => `Project ${String(i + 1)}`),
  ];
  return {
    world,
    now,
    categories: world.catalog.categories,
    rules: [...rules, ...extraRules(rules.length + 1)],
    levels: ["Focus work", "Other work", "Neutral", "Personal", "Distracting"],
    categoryAliases: aliasNames.map((name, i) => ({
      id: i + 1,
      name,
      category: i === 1 ? 7 : null,
    })),
    undo: [{ made_ms: now - 3 * 86_400_000, rules: rules.slice(0, -2) }],
    privacy: privacyRules(),
    aliases: aliasNames.map((name, i) => ({ id: i + 1, name })),
  };
}
