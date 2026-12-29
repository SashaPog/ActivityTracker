import type { FocusState } from "../../src/api/generated";
import { buildCatalog, type App, type Page, type Site } from "./catalog";
import { between, favoured, seeded, type Random } from "./random";
import { addDays, dayOf, dayStart, HOUR, MIN } from "./time";

/** One stretch of the main layer. */
export interface Segment {
  start: number;
  end: number;
  state: FocusState | "desktop";
  app: App | null;
  site: Site | null;
  page: Page | null;
}

/** Something that played beside the window in front. */
export interface Playing {
  start: number;
  end: number;
  watched: boolean;
  app: App;
  site: Site | null;
  page: Page | null;
}

export interface World {
  catalog: ReturnType<typeof buildCatalog>;
  segments: Segment[];
  playing: Playing[];
}

const DAYS_OF_HISTORY = 150;

/** The catalog in the order of use: the first are used far more. */
function order(catalog: World["catalog"]) {
  const r = seeded(7);
  const shuffled = <T>(list: T[]) =>
    list
      .map((item) => ({ item, at: r() }))
      .sort((a, b) => a.at - b.at)
      .map((x) => x.item);
  const named = (name: string) => catalog.apps.find((a) => a.name === name);
  const first = ["Visual Studio Code", "Discord", "Factorio", "Celeste"];
  const top = first.map(named).filter((a): a is App => a !== undefined);
  const rest = catalog.apps.filter(
    (a) => a.kind !== "browser" && !top.includes(a),
  );
  const sites = ["youtube.com", "github.com", "docs.rs", "reddit.com"];
  const known = catalog.sites.filter((s) => sites.includes(s.domain));
  const other = catalog.sites.filter((s) => !known.includes(s));
  return {
    apps: [...top, ...shuffled(rest)],
    sites: [...known, ...shuffled(other)],
  };
}

type Order = ReturnType<typeof order>;

function stateFor(r: Random, app: App): Segment["state"] {
  const roll = r();
  if (roll < 0.1) return "afk";
  if (roll < 0.13) return "desktop";
  if (roll < (app.kind === "browser" ? 0.34 : 0.17)) return "passive";
  return "active";
}

function inFront(r: Random, world: World, used: Order) {
  const browser = world.catalog.apps[r() < 0.85 ? 0 : 1];
  if (r() > 0.45) {
    return { app: favoured(r, used.apps), site: null, page: null };
  }
  const site = favoured(r, used.sites);
  return { app: browser, site, page: favoured(r, site.pages) };
}

function addPlaying(r: Random, world: World, under: Segment) {
  const music = world.catalog.apps.find((a) => a.name === "Spotify") as App;
  const video = world.catalog.sites.find(
    (s) => s.domain === "youtube.com",
  ) as Site;
  const watched = r() < 0.35;
  world.playing.push({
    start: under.start,
    end: under.end + between(r, 0, 20) * MIN,
    watched,
    app: watched ? world.catalog.apps[0] : music,
    site: watched ? video : null,
    page: watched ? favoured(r, video.pages) : null,
  });
}

function away(start: number, end: number): Segment {
  return { start, end, state: "away", app: null, site: null, page: null };
}

/** One sitting: windows one after another until `until`. */
function sitting(r: Random, world: World, used: Order, span: [number, number]) {
  let at = span[0];
  while (at < span[1]) {
    const front = inFront(r, world, used);
    const long = r() < 0.12 ? between(r, 25, 80) : between(r, 1, 14);
    const end = Math.min(span[1], at + long * MIN + between(r, 0, 59) * 1000);
    const segment: Segment = {
      start: at,
      end,
      ...front,
      state: stateFor(r, front.app),
    };
    world.segments.push(segment);
    if (r() < 0.08) addPlaying(r, world, segment);
    at = end;
  }
}

function oneDay(
  r: Random,
  world: World,
  used: Order,
  [from, now]: [number, number],
) {
  let at = from + 5 * HOUR + between(r, 0, 90) * MIN;
  const sittings = between(r, 2, 4);
  for (let i = 0; i < sittings && at < now; i++) {
    const end = Math.min(now, at + between(r, 90, 260) * MIN);
    sitting(r, world, used, [at, end]);
    const back = end + between(r, 15, 70) * MIN;
    if (i < sittings - 1 && back < now) world.segments.push(away(end, back));
    at = back;
  }
}

function buildWorld(now: number): World {
  const catalog = buildCatalog();
  const world: World = { catalog, segments: [], playing: [] };
  const used = order(catalog);
  const today = dayOf(now);
  for (let back = DAYS_OF_HISTORY; back >= 0; back--) {
    const r = seeded(1000 + back);
    // A day off now and then, so empty days show too.
    if (back > 0 && back % 23 === 0) continue;
    oneDay(r, world, used, [dayStart(addDays(today, -back)), now]);
  }
  world.playing = world.playing.map((p) => ({
    ...p,
    end: Math.min(p.end, now),
  }));
  return world;
}

/** A made-up PC with five months of history, or a new install. */
export function makeWorld(now: number, empty: boolean): World {
  const world = buildWorld(now);
  return empty ? { ...world, segments: [], playing: [] } : world;
}
