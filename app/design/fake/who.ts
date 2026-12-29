import type { Block, CategoryRule, TopKey } from "../../src/api/generated";
import type { App, Page, Site } from "../data/catalog";
import type { State } from "./state";

export interface Thing {
  app: App;
  site: Site | null;
  page: Page | null;
}

/** How the app names a stretch: after privacy. */
export interface Who {
  block: Block;
  kind: "app" | "site" | "alias" | "private";
  id: string;
  key: TopKey;
  name: string | null;
  exe: string | null;
  /** The exe or the domain. */
  value: string;
}

function hiddenBy(state: State, t: Thing) {
  return state.privacy.find((p) =>
    p.match_type === "domain"
      ? t.site?.domain === p.pattern
      : p.match_type === "app" && t.app.exe === p.pattern,
  );
}

function aliasWho(state: State, block: Block, name: string): Who {
  const id = state.aliases.find((a) => a.name === name)?.id ?? 0;
  return {
    block,
    kind: "alias",
    id: `alias:${String(id)}`,
    key: { type: "alias", id },
    name,
    exe: null,
    value: "",
  };
}

function privateWho(block: Block): Who {
  return {
    block,
    kind: "private",
    id: "private",
    key: { type: "private" },
    name: null,
    exe: null,
    value: "",
  };
}

function blockOf(t: Thing): Block {
  if (t.site !== null || t.app.kind === "browser") return "browser";
  return t.app.kind === "game" ? "games" : "apps";
}

function siteWho(site: Site): Who {
  return {
    block: "browser",
    kind: "site",
    id: `site:${site.domain}`,
    key: { type: "site", domain: site.domain },
    name: site.domain,
    exe: null,
    value: site.domain,
  };
}

export function whoIs(state: State, t: Thing): Who {
  const block = blockOf(t);
  const rule = hiddenBy(state, t);
  if (rule?.alias) return aliasWho(state, block, rule.alias);
  if (rule) return privateWho(block);
  if (t.site) return siteWho(t.site);
  return {
    block,
    kind: "app",
    id: `app:${String(t.app.id)}`,
    key: { type: "app", id: t.app.id },
    name: t.app.name,
    exe: t.app.exe,
    value: t.app.exe,
  };
}

const MATCHES: Record<
  CategoryRule["match_type"],
  (pattern: string, t: Thing) => boolean
> = {
  url_prefix: (p, t) => t.page?.url?.includes(p) ?? false,
  genre: () => false,
  title: (p, t) => t.page?.title.includes(p) ?? false,
  domain: (p, t) => t.site?.domain === p,
  app: (p, t) => t.site === null && t.app.exe === p,
  app_kind: (p, t) => t.site === null && t.app.kind === p,
};

/** The most specific first. */
const ORDER: CategoryRule["match_type"][] = [
  "url_prefix",
  "genre",
  "title",
  "domain",
  "app",
  "app_kind",
];

export function matching(state: State, t: Thing): CategoryRule[] {
  return ORDER.flatMap((type) =>
    state.rules.filter(
      (r) =>
        r.enabled &&
        r.match_type === type &&
        MATCHES[type](r.pattern, t) &&
        (!r.title_contains || MATCHES.title(r.title_contains, t)),
    ),
  );
}

export interface Sorted {
  category: number | null;
  level: number;
  rules: number[];
}

const NEUTRAL = 2;

export function sortedInto(state: State, t: Thing): Sorted {
  const rules = matching(state, t);
  const winner = rules.length > 0 ? rules[0] : undefined;
  const category = state.categories.find((c) => c.id === winner?.category);
  return {
    category: category?.id ?? null,
    level: winner?.productivity ?? category?.productivity ?? NEUTRAL,
    rules: rules.map((r) => r.id),
  };
}
