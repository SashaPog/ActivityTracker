import type { AppKind, Category } from "../../src/api/generated";

/** An app of the made-up PC. */
export interface App {
  id: number;
  name: string;
  exe: string;
  kind: AppKind;
}

export interface Page {
  title: string;
  url: string | null;
}

export interface Site {
  domain: string;
  pages: Page[];
}

/** name, color, level, apps, games, sites, sub-categories. */
type Spec = [string, string, number, string, string, string, Spec[]?];

const TREE: Spec[] = [
  [
    "Work",
    "#6d7cf0",
    0,
    "Microsoft Excel|Microsoft Teams",
    "",
    "mail.example.com|calendar.example.com|jira.example.org",
    [
      [
        "Programming",
        "#8b6cf0",
        0,
        "Visual Studio Code|RustRover|IntelliJ IDEA|Windows Terminal|Git Extensions|Docker Desktop|Postman|DBeaver",
        "",
        "github.com|docs.rs|stackoverflow.com|developer.mozilla.org|crates.io|npmjs.com|react.dev|vite.dev|tauri.app|gitlab.com|learn.microsoft.com|doc.rust-lang.org",
      ],
      [
        "Documents",
        "#4f9cf0",
        1,
        "Microsoft Word|Notepad|Obsidian|Adobe Acrobat",
        "",
        "docs.google.com|notion.so|overleaf.com",
      ],
      [
        "Design",
        "#38bdf8",
        0,
        "Figma|Paint|Inkscape|GIMP",
        "",
        "figma.com|dribbble.com|fonts.example.org",
      ],
    ],
  ],
  [
    "Learning",
    "#34d399",
    0,
    "Anki",
    "",
    "coursera.org|udemy.com|khanacademy.org|en.wikipedia.org|habr.com|dou.ua",
    [
      [
        "Languages",
        "#10b981",
        0,
        "",
        "",
        "duolingo.com|deepl.com|translate.google.com|dictionary.cambridge.org",
      ],
    ],
  ],
  [
    "Communication",
    "#22d3ee",
    2,
    "Discord|Telegram Desktop|Zoom|Slack|Viber",
    "",
    "web.telegram.org|web.whatsapp.com|messenger.example.com",
  ],
  [
    "Games",
    "#f5c518",
    3,
    "Steam|Epic Games Launcher|GOG Galaxy",
    "",
    "store.steampowered.com|wiki.example.net",
    [
      [
        "Platformers",
        "#eab308",
        3,
        "",
        "Celeste|Hollow Knight|Super Meat Boy|Ori and the Blind Forest",
        "",
      ],
      [
        "Strategy",
        "#f59e0b",
        3,
        "",
        "Factorio|Civilization VI|Stellaris|Into the Breach|Slay the Spire",
        "",
      ],
      ["Action", "#fb923c", 3, "", "Hades|Doom Eternal|Cuphead|Dead Cells", ""],
      [
        "Sandbox",
        "#facc15",
        3,
        "",
        "Minecraft|Terraria|Stardew Valley|RimWorld|Satisfactory|Valheim",
        "",
      ],
    ],
  ],
  [
    "Entertainment",
    "#f472b6",
    4,
    "",
    "",
    "reddit.com|9gag.com|imgur.com",
    [
      [
        "Video",
        "#e879a9",
        4,
        "VLC media player|Media Player",
        "",
        "youtube.com|twitch.tv|netflix.com|vimeo.com",
      ],
      [
        "Music",
        "#c084fc",
        2,
        "Spotify|foobar2000|AIMP",
        "",
        "music.youtube.com|soundcloud.com|bandcamp.com",
      ],
      [
        "News",
        "#fb7185",
        3,
        "",
        "",
        "news.ycombinator.com|bbc.com|theverge.com|arstechnica.com",
      ],
    ],
  ],
  [
    "Home",
    "#a3a3a3",
    2,
    "Calculator|Photos",
    "",
    "",
    [
      [
        "Shopping",
        "#d6a36a",
        3,
        "",
        "",
        "amazon.com|rozetka.com.ua|olx.ua|ebay.com|aliexpress.com",
      ],
      ["Finance", "#84cc16", 2, "KeePass", "", "bank.example.com|wise.com"],
    ],
  ],
  [
    "A category with a very long name to see how it wraps in narrow places",
    "#14b8a6",
    2,
    "An Application With An Extremely Long Display Name That Never Seems To End (64-bit)",
    "",
    "a-very-long-subdomain-name-for-testing.documentation.example.org",
  ],
  ["Empty category", "#64748b", 2, "", "", ""],
];

/** Things no rule names: they are Uncategorized. */
const LOOSE_APPS = [
  "Google Chrome",
  "Microsoft Edge",
  "Explorer",
  "Task Manager",
  "Snipping Tool",
  "7-Zip",
  "qBittorrent",
  "OBS Studio",
  "Audacity",
  "HandBrake",
  "PowerToys",
  "Everything",
  "WinDirStat",
  "Rufus",
  "PuTTY",
];
const BROWSERS = ["Google Chrome", "Microsoft Edge", "Firefox"];

export interface Catalog {
  apps: App[];
  sites: Site[];
  categories: Category[];
  /** Which category each exe or domain starts in. */
  homes: { pattern: string; domain: boolean; category: number }[];
}

const PAGE_WORDS = [
  "Getting started",
  "Reference",
  "Home",
  "Search results",
  "Inbox (12)",
  "Release notes",
  "How to fix a slow query in a large table",
  "Discussion",
  "Watch later",
  "Settings",
];

function pagesOf(domain: string, count: number): Page[] {
  return Array.from({ length: count }, (_, i) => {
    const word = PAGE_WORDS[i % PAGE_WORDS.length] ?? "Page";
    const part = i < PAGE_WORDS.length ? "" : `, part ${String(i)}`;
    return {
      title: `${word}${part} - ${domain}`,
      url: `https://${domain}/page-${String(i + 1)}`,
    };
  });
}

const names = (list: string) => (list === "" ? [] : list.split("|"));
const exeOf = (name: string) =>
  `${name.toLowerCase().replace(/[^a-z0-9]+/g, "")}.exe`;

function addApp(c: Catalog, name: string, kind: App["kind"]): App {
  const app = { id: c.apps.length + 1, name, exe: exeOf(name), kind };
  c.apps.push(app);
  return app;
}

function addSite(c: Catalog, domain: string) {
  const pages = c.sites.length % 7 === 0 ? 34 : 3 + (c.sites.length % 9);
  c.sites.push({ domain, pages: pagesOf(domain, pages) });
}

function addThings(c: Catalog, spec: Spec, category: number) {
  const [, , , apps, games, sites] = spec;
  const home = (pattern: string, domain: boolean) => {
    c.homes.push({ pattern, domain, category });
  };
  for (const name of names(apps)) home(addApp(c, name, "app").exe, false);
  for (const name of names(games)) home(addApp(c, name, "game").exe, false);
  for (const domain of names(sites)) {
    addSite(c, domain);
    home(domain, true);
  }
}

function addCategory(c: Catalog, spec: Spec, parent: number | null) {
  const [name, color, productivity, , , , subs = []] = spec;
  const id = c.categories.length + 1;
  c.categories.push({ id, parent, name, color, productivity });
  addThings(c, spec, id);
  for (const sub of subs) addCategory(c, sub, id);
}

export function buildCatalog(): Catalog {
  const c: Catalog = { apps: [], sites: [], categories: [], homes: [] };
  for (const name of BROWSERS) addApp(c, name, "browser");
  for (const spec of TREE) addCategory(c, spec, null);
  for (const name of LOOSE_APPS.slice(2)) addApp(c, name, "app");
  for (let i = 1; i <= 40; i++) addApp(c, `Utility ${String(i)}`, "app");
  for (let i = 1; i <= 90; i++) addSite(c, `site${String(i)}.example.com`);
  return c;
}
