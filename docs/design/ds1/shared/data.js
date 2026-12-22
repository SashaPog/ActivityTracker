/* DS.1 prototype: invented but realistic data, shared by all three versions.
   Plain script (file:// blocks ES modules); everything hangs on window.DS. */
(function () {
  const DS = (window.DS = window.DS || {});

  /* Apps. kind: app | browser | game. */
  DS.apps = {
    code: { name: "Visual Studio Code", exe: "code.exe", kind: "app" },
    chrome: { name: "Google Chrome", exe: "chrome.exe", kind: "browser" },
    term: { name: "Windows Terminal", exe: "WindowsTerminal.exe", kind: "app" },
    tg: { name: "Telegram", exe: "Telegram.exe", kind: "app" },
    discord: { name: "Discord", exe: "Discord.exe", kind: "app" },
    aion: { name: "Aion 2", exe: "aion2.exe", kind: "game" },
    obsidian: { name: "Obsidian", exe: "Obsidian.exe", kind: "app" },
    explorer: { name: "File Explorer", exe: "explorer.exe", kind: "app" },
    steam: { name: "Steam", exe: "steam.exe", kind: "app" },
    cs2: { name: "Counter-Strike 2", exe: "cs2.exe", kind: "game" },
  };

  /* Category tree: seed data of §5.3.8 plus the owner's own "Notes". */
  DS.categories = [
    { id: "work", name: "Work", parent: null, color: "--cat-1", level: 1 },
    { id: "prog", name: "Programming", parent: "work", color: "--cat-2", level: 0 },
    { id: "office", name: "Office", parent: "work", color: "--cat-3", level: 1 },
    { id: "comm", name: "Communication", parent: null, color: "--cat-4", level: 2 },
    { id: "learn", name: "Learning", parent: null, color: "--cat-5", level: 1 },
    { id: "ent", name: "Entertainment", parent: null, color: "--cat-6", level: 4 },
    { id: "video", name: "Video", parent: "ent", color: "--cat-7", level: 4 },
    { id: "social", name: "Social", parent: "ent", color: "--cat-8", level: 4 },
    { id: "music", name: "Music", parent: "ent", color: "--cat-9", level: 3 },
    { id: "games", name: "Games", parent: null, color: "--cat-10", level: 3 },
    { id: "system", name: "System", parent: null, color: "--cat-11", level: 2 },
  ];

  DS.levels = ["Focus work", "Other work", "Neutral", "Personal", "Distracting"];

  /* Category rules (§5.3.2). seed: true = from the migration. */
  DS.catRules = [
    { id: 1, cond: "app", pat: "code.exe", cat: "prog", seed: true },
    { id: 4, cond: "domain", pat: "youtube.com", cat: "video", seed: true },
    { id: 5, cond: "domain", pat: "twitch.tv", cat: "video", seed: true },
    { id: 6, cond: "domain", pat: "reddit.com", cat: "social", seed: true },
    { id: 8, cond: "app", pat: "Discord.exe", cat: "comm", seed: true },
    { id: 11, cond: "app", pat: "steam.exe", cat: "games", seed: true },
    { id: 12, cond: "app_kind", pat: "game", cat: "games", seed: true },
    { id: 13, cond: "genre", pat: "Music", cat: "music", seed: true },
    { id: 20, cond: "domain", pat: "github.com", cat: "prog" },
    { id: 21, cond: "domain", pat: "docs.rs", cat: "learn", level: 0 },
    { id: 22, cond: "app", pat: "WindowsTerminal.exe", cat: "prog" },
    { id: 23, cond: "url_prefix", pat: "youtube.com/@mitocw", cat: "learn", level: 0, rank: 1 },
    { id: 24, cond: "app", pat: "explorer.exe", cat: "system" },
    { id: 25, cond: "domain", pat: "mail.google.com", cat: "office" },
    { id: 26, cond: "app", pat: "chrome.exe", level: 4 },
  ];

  /* Privacy (§6). Alias and Ignore segments are stored already cleared;
     a Hidden rule is applied when shown. */
  DS.privacyRules = [
    { id: 1, type: "domain", pat: "*.reddit.com", level: "alias", alias: "Reading", rec: true },
    { id: 2, type: "app", pat: "Obsidian.exe", level: "hidden", alias: "Notes", rec: true },
    { id: 3, type: "domain", pat: "mybank.example", level: "ignore", rec: true },
    { id: 4, type: "app", pat: "KeePassXC.exe", level: "ignore", rec: false },
    { id: 5, type: "title", pat: "diagnosis", level: "ignore", rec: false },
  ];
  DS.aliases = [
    { name: "Reading", cat: "learn" },
    { name: "Notes", cat: "work" },
  ];

  /* Today: Saturday, Dec 19, 2026. Day starts at 04:00, now is 21:47.
     [start, end, state, app, site, title]; state a active, p passive,
     k AFK, w away, d desktop. "@Name" app = alias, "#" = Private time,
     "#incognito" = Private browsing. */
  DS.todayIso = "2026-12-19";
  DS.dayStartHour = 4;
  DS.nowClock = "21:47";
  DS.today = [
    ["08:02", "08:06", "d"],
    ["08:06", "08:41", "a", "code", "", "collector.rs — ActivityTracker"],
    ["08:41", "08:52", "a", "chrome", "github.com", "Pull request #212 · ActivityTracker"],
    ["08:52", "09:38", "a", "code", "", "journal.rs — ActivityTracker"],
    ["09:38", "09:47", "a", "term", "", "pnpm check:all"],
    ["09:47", "10:31", "a", "code", "", "journal.rs — ActivityTracker"],
    ["10:31", "10:44", "k", "code", "", "journal.rs — ActivityTracker"],
    ["10:44", "11:12", "a", "chrome", "docs.rs", "rusqlite::Transaction — Rust"],
    ["11:12", "11:20", "a", "chrome", "stackoverflow.com", "SQLite WAL checkpoint starvation"],
    ["11:20", "12:06", "a", "code", "", "store/mod.rs — ActivityTracker"],
    ["12:06", "12:14", "a", "obsidian", "", "Daily note 2026-12-19"],
    ["12:14", "12:22", "a", "#"],
    ["12:22", "12:30", "a", "chrome", "youtube.com", "How SQLite really works"],
    ["12:30", "13:18", "p", "chrome", "youtube.com", "How SQLite really works"],
    ["13:18", "13:52", "w"],
    ["13:52", "14:16", "a", "tg", "", "Telegram"],
    ["14:16", "15:02", "a", "code", "", "segments.rs — ActivityTracker"],
    ["15:02", "15:09", "a", "chrome", "github.com", "Issues · ActivityTracker"],
    ["15:09", "15:58", "a", "code", "", "segments.rs — ActivityTracker"],
    ["15:58", "16:08", "a", "chrome", "mail.google.com", "Inbox (3)"],
    ["16:08", "16:34", "a", "code", "", "segments_test.rs — ActivityTracker"],
    ["16:34", "17:12", "p", "discord", "", "#general | Friends"],
    ["17:12", "18:21", "w"],
    ["18:21", "18:34", "a", "@Reading", "", ""],
    ["18:34", "18:40", "a", "#incognito"],
    ["18:40", "19:01", "p", "chrome", "youtube.com", "Aion 2 — new class guide"],
    ["19:01", "19:05", "a", "steam", "", "Steam"],
    ["19:05", "20:11", "a", "aion", "", "AION2"],
    ["20:11", "20:23", "k", "aion", "", "AION2"],
    ["20:23", "21:02", "a", "aion", "", "AION2"],
    ["21:02", "21:06", "p", "aion", "", "AION2"],
    ["21:06", "21:47", "a", "aion", "", "AION2"],
  ];
  /* Background layers (§3.3): not counted in used time. */
  DS.todayBg = [
    ["08:52", "10:31", "audio", "Spotify", ""],
    ["14:16", "15:02", "audio", "music.youtube.com", "Deep focus mix"],
    ["15:20", "15:41", "watch", "youtube.com", "Rust in production — talk"],
    ["19:08", "21:47", "audio", "youtube.com", "lofi beats to code to"],
  ];

  /* Pages per site (for Detailed and the timeline tooltip). */
  DS.urls = {
    "github.com": "github.com/owner/ActivityTracker/pull/212",
    "docs.rs": "docs.rs/rusqlite/latest/rusqlite/struct.Transaction.html",
    "stackoverflow.com": "stackoverflow.com/questions/1711631",
    "youtube.com": "youtube.com/watch?v=Z0sW4b3k5vE",
    "mail.google.com": "mail.google.com/mail/u/0/#inbox",
  };
  /* Single pages, where the site has more than one. */
  DS.pageUrls = {
    "Issues · ActivityTracker": "github.com/owner/ActivityTracker/issues",
    "Pull requests · ActivityTracker": "github.com/owner/ActivityTracker/pulls",
    "tauri::Window — Rust": "docs.rs/tauri/latest/tauri/window/struct.Window.html",
    "Aion 2 — new class guide": "youtube.com/watch?v=a2ClassGuide",
    "Video essay": "youtube.com/watch?v=v1deoEssay0",
  };
  DS.urlOf = (site, title) => DS.pageUrls[title] || DS.urls[site] || site;
  DS.genres = { "youtube.com": "Science & Technology" };

  /* Browsers known to the app (Settings → Tracking). */
  DS.browsers = [
    { name: "Chrome", state: "Connected", age: "4 s", ver: "0.5.2", incognito: true },
    { name: "Edge", state: "Not connected", reg: true, incognito: false },
    { name: "Brave", state: "Not connected", reg: false },
    { name: "Vivaldi", state: "Not connected", reg: false },
    { name: "Opera", state: "Not connected", reg: false },
    { name: "Chromium", state: "Not connected", reg: false },
  ];
})();
