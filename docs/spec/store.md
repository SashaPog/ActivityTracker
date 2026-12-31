# Store

Tables, settings keys and backups. Crate `tracker-store`. Part of the [specification](../SPEC.md).

## 5. Data model (SQLite)

Connection setup: `journal_mode=WAL`, `synchronous=NORMAL`, `foreign_keys=ON`, `busy_timeout=2000`.

Migrations: `PRAGMA user_version`, embedded SQL files run in order inside a transaction.

Times are UTC epoch **milliseconds** (`INTEGER`). The database file is `%LOCALAPPDATA%\com.hourprint.app\tracker.db` (Tauri `app_local_data_dir`; dev: `com.hourprint.app.dev`, §0). Backups: §5.4.

```sql
-- Dictionary tables (dedupe repeated strings)
CREATE TABLE apps (
  id            INTEGER PRIMARY KEY,
  exe_name      TEXT NOT NULL UNIQUE,          -- lowercase, e.g. 'chrome.exe'
  exe_path      TEXT,                          -- last seen full path
  display_name  TEXT,                          -- FileDescription, or user override
  kind          TEXT NOT NULL DEFAULT 'app' CHECK (kind IN ('app','browser','game','system')),
  kind_manual   INTEGER NOT NULL DEFAULT 0,
  afk_threshold_s INTEGER,                     -- NULL = inherit
  passive_policy  TEXT CHECK (passive_policy IN ('all','mic_only','none')),  -- not read since 009
  passive_signals INTEGER,                     -- bits: 1 sound, 2 fullscreen, 4 mic, 8 video; NULL = inherit
  first_seen_ms INTEGER NOT NULL
);
-- The block and allow lists of passive time and the background (§4.2).
CREATE TABLE count_lists (
  part    TEXT NOT NULL CHECK (part IN ('passive','background')),
  list    TEXT NOT NULL CHECK (list IN ('block','allow')),
  app_id  INTEGER REFERENCES apps(id) ON DELETE CASCADE,
  site_id INTEGER REFERENCES sites(id) ON DELETE CASCADE   -- exactly one of the two
);
CREATE TABLE titles (id INTEGER PRIMARY KEY, text TEXT NOT NULL UNIQUE);
CREATE TABLE sites  (id INTEGER PRIMARY KEY, domain TEXT NOT NULL UNIQUE);   -- registrable host, lowercase, no 'www.'
CREATE TABLE urls (
  id      INTEGER PRIMARY KEY,
  site_id INTEGER NOT NULL REFERENCES sites(id),
  url     TEXT NOT NULL UNIQUE                -- normalized, see 5.1
);

-- Categories
CREATE TABLE categories (
  id        INTEGER PRIMARY KEY,
  parent_id INTEGER REFERENCES categories(id) ON DELETE CASCADE,
  name      TEXT NOT NULL,
  color     TEXT NOT NULL,                     -- '#rrggbb'
  rating    TEXT NOT NULL DEFAULT 'neutral' CHECK (rating IN ('productive','neutral','wasting')),
  sort      INTEGER NOT NULL DEFAULT 0,
  UNIQUE (parent_id, name)
);
CREATE TABLE category_rules (
  id          INTEGER PRIMARY KEY,
  category_id INTEGER NOT NULL REFERENCES categories(id) ON DELETE CASCADE,
  match_type  TEXT NOT NULL CHECK (match_type IN ('app','domain','url_prefix','title')),
  pattern     TEXT NOT NULL,                   -- app: exe name; domain: 'youtube.com' or '*.reddit.com'; title: keyword (case-insensitive)
  priority    INTEGER NOT NULL DEFAULT 0,
  enabled     INTEGER NOT NULL DEFAULT 1
);

-- Privacy
CREATE TABLE aliases (
  id          INTEGER PRIMARY KEY,
  name        TEXT NOT NULL UNIQUE,            -- 'Reading', 'Project B'
  category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL
);
CREATE TABLE privacy_rules (
  id              INTEGER PRIMARY KEY,
  match_type      TEXT NOT NULL CHECK (match_type IN ('app','domain','url','title')),
  pattern_enc     BLOB NOT NULL,               -- unused: the privacy migration below replaces this table
  level           TEXT NOT NULL CHECK (level IN ('alias','ignore')),
  alias_id        INTEGER REFERENCES aliases(id) ON DELETE RESTRICT,
  record_duration INTEGER NOT NULL DEFAULT 0,  -- ignore only: keep a 'Private time' segment
  created_ms      INTEGER NOT NULL,
  CHECK ((level = 'alias') = (alias_id IS NOT NULL))
);

-- Segments
CREATE TABLE segments (
  id              INTEGER PRIMARY KEY,
  start_ms        INTEGER NOT NULL,
  end_ms          INTEGER NOT NULL CHECK (end_ms >= start_ms),
  layer           TEXT NOT NULL DEFAULT 'main' CHECK (layer IN ('main','bg_watch','bg_audio')),
  state           TEXT NOT NULL CHECK (state IN ('active','passive','afk','away')),
  app_id          INTEGER REFERENCES apps(id),
  title_id        INTEGER REFERENCES titles(id),
  url_id          INTEGER REFERENCES urls(id),
  site_id         INTEGER REFERENCES sites(id),      -- denormalized from url for fast "top sites"
  alias_id        INTEGER REFERENCES aliases(id),
  addr_hash       TEXT,                              -- hex salted SHA-256, alias segments only
  private         INTEGER NOT NULL DEFAULT 0,        -- 1 = 'Private time' (ignore + record_duration, or private mode)
  passive_reason  INTEGER NOT NULL DEFAULT 0,        -- bit flags: 1 audio, 2 fullscreen, 4 mic, 8 video
  away_reason     TEXT CHECK (away_reason IN ('lock','sleep','shutdown','disconnect','unknown')),
  category_id     INTEGER REFERENCES categories(id) ON DELETE SET NULL,
  category_manual INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX seg_start  ON segments(start_ms);
CREATE INDEX seg_layer_start ON segments(layer, start_ms);
CREATE INDEX seg_layer_end ON segments(layer, end_ms, start_ms);   -- migration 003: range queries, named with INDEXED BY
CREATE INDEX seg_app    ON segments(app_id, start_ms);
CREATE INDEX seg_site   ON segments(site_id, start_ms);

CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);   -- JSON values
```

Migration 011 (P.6): drops the table `genres` and the column `urls.genre_id` of migration 006, and every rule and undo step that names a genre (§7.6). The CHECK of `category_rules` below still allows `genre`; no rule uses it. Migration 008 had already deleted the seeded genre rule.

Migration 012 (P.4.3): the row of the app itself forgets the name "Activity Tracker", so that it takes "Hourprint" from the program; a name set by hand stays. Migration 013: the same row, and rules for it, go from `activity-tracker.exe` to `hourprint.exe`. Migration 014 (P.4.10): the same row gets the name "Hourprint" where a dev build had given it "Hourprint DEV".

Migration 007 (category colors): the seeded categories take colors clear of the state colors (Active, Passive, AFK, away); a color the user changed is kept.

Migration 004 (privacy, §6; task 6.1). `privacy_rules` had no rows before it, so it is simply rebuilt. A segment that stores names gets its `activity_id` when it is inserted:

```sql
DROP TABLE privacy_rules;
CREATE TABLE privacy_rules (
  id              INTEGER PRIMARY KEY,
  match_type      TEXT NOT NULL CHECK (match_type IN ('app','domain','url','title')),
  pattern         TEXT NOT NULL,               -- plain text (§6.4); never logged
  level           TEXT NOT NULL CHECK (level IN ('alias','ignore','hidden')),
  alias_id        INTEGER REFERENCES aliases(id) ON DELETE RESTRICT,  -- hidden: optional cover name
  record_duration INTEGER NOT NULL DEFAULT 0,  -- ignore only: keep a 'Private time' segment
  created_ms      INTEGER NOT NULL,
  CHECK (level <> 'alias'  OR alias_id IS NOT NULL),
  CHECK (level <> 'ignore' OR alias_id IS NULL),
  CHECK (level = 'ignore'  OR record_duration = 0)
);
-- One row per distinct activity (decided in 7.0, §5.3.1): only the key, like titles or urls.
-- Hidden (§6.3) and categories (§5.3) are resolved per activity, each into a table of its own.
CREATE TABLE activities (
  id       INTEGER PRIMARY KEY,
  app_id   INTEGER REFERENCES apps(id),
  site_id  INTEGER REFERENCES sites(id),
  url_id   INTEGER REFERENCES urls(id),
  title_id INTEGER REFERENCES titles(id)
);
CREATE UNIQUE INDEX activity_key ON activities(ifnull(app_id,0), ifnull(site_id,0), ifnull(url_id,0), ifnull(title_id,0));
ALTER TABLE segments ADD COLUMN activity_id INTEGER REFERENCES activities(id);  -- NULL for alias, private, desktop and away segments
-- Existing segments get their activity_id in the same migration.
CREATE INDEX seg_activity ON segments(activity_id, start_ms);
CREATE TABLE hidden_activities (                          -- privacy's result: no row = not Hidden
  activity_id INTEGER PRIMARY KEY REFERENCES activities(id),
  rule_id     INTEGER NOT NULL REFERENCES privacy_rules(id) ON DELETE CASCADE
);
```

Migration 005 (categories, §5.3, decided in 7.0; task 7.1.1). `categories` and `category_rules` have no rows in any release before it, so both are rebuilt:

```sql
DROP TABLE category_rules;
DROP TABLE categories;      -- aliases.category_id keeps pointing at the new table (same name)
CREATE TABLE categories (
  id                   INTEGER PRIMARY KEY,
  parent_id            INTEGER REFERENCES categories(id) ON DELETE RESTRICT,  -- deleting asks first (§5.3.5)
  name                 TEXT NOT NULL,
  color                TEXT NOT NULL,                     -- '#rrggbb'
  default_productivity INTEGER NOT NULL DEFAULT 2 CHECK (default_productivity BETWEEN 0 AND 4),
  sort                 INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE category_rules (
  id             INTEGER PRIMARY KEY,
  match_type     TEXT NOT NULL CHECK (match_type IN ('app','app_kind','domain','url_prefix','genre','title')),
  pattern        TEXT NOT NULL,
  title_contains TEXT,                                    -- optional narrowing, case-insensitive
  category_id    INTEGER REFERENCES categories(id) ON DELETE RESTRICT,
  productivity   INTEGER CHECK (productivity BETWEEN 0 AND 4),
  rank           INTEGER NOT NULL DEFAULT 0,              -- "Move this rule up" (§5.3.2)
  enabled        INTEGER NOT NULL DEFAULT 1,
  CHECK (category_id IS NOT NULL OR productivity IS NOT NULL)
);
CREATE TABLE category_rule_undo (                         -- the last 20 rule sets (§5.3.3)
  id         INTEGER PRIMARY KEY,
  created_ms INTEGER NOT NULL,
  rules_json TEXT NOT NULL
);
CREATE TABLE activity_categories (                        -- the categories' result; no row = not resolved yet (module off)
  activity_id  INTEGER PRIMARY KEY REFERENCES activities(id),
  category_id  INTEGER REFERENCES categories(id) ON DELETE SET NULL,   -- NULL = Uncategorized
  productivity INTEGER NOT NULL CHECK (productivity BETWEEN 0 AND 4),
  rule_id      INTEGER                                    -- the winning rule
);
-- segments.category_id and segments.category_manual stay unused (NULL / 0): there are no manual fixes (§5.3.4).
-- They are kept, not dropped: SQLite cannot drop a column with a foreign key without rebuilding segments.
-- Then the seed categories and rules of §5.3.8.
```

Settings keys. No row means the default; a value that is damaged or outside its limits reads as the default too, and is never written:

| Key | Value |
| --- | --- |
| `day_start_hour` | 0–23, default 4 (§5.2) |
| `afk.default_s`, `afk.browser_s`, `afk.game_s` | Seconds without input, 30–1800 (§4.2) |
| `afk.passive_cap_h` | 1–24, default 3 (§4.2) |
| `dashboard.show_seconds` | Default true (§9.1) |
| `popup.show_seconds` | Default true (§7.5) |
| `tracking.paused_until_ms` | UTC epoch ms, or `null` until resumed; no row = not paused (§4.5) |
| `url.query_allowlist` | JSON map domain → keys (§5.1) |
| `app.last_version` | The last version that opened the database (§5.4) |
| `overlay.enabled`, `.visible`, `.hotkey`, `.layout`, `.position`, `.widgets`, `.opacity`, `.auto_hide` | §9.10 |
| `overlay.session_rule`, `overlay.session_keep_min` | `keep` (default) or `restart`; 1–30, default 5 (§9.10) |
| `overlay.show_seconds` | Default true (§9.10) |
| `overlay.items` | Old; read once to move it to `overlay.widgets` (§9.10) |
| `ui.layout`, `ui.calm` | `classic` (default) or `ledger`; calm mode, default false (§9.1) |
| `ui.time_format` | `24h` (default), `12h` or `system` (as in Windows, §9.1) |
| `ui.open_kind` | `day` (default), `week` or `month`: what the dashboard opens on (§9.1) |
| `dashboard.hidden`, `dashboard.order` | JSON arrays of card ids: left out, and the user's order (§9.2) |
| `dashboard.block_number` | `used` (default) or `active` (§9.2) |
| `dashboard.strip_span`, `dashboard.strip_height` | `last` (default), `day` or `active`; `normal` (default) or `tall` (§9.7) |
| `ui.theme` | `dark` (default), `light` or `system` (as in Windows, §9.1) |
| `ui.motion` | `on` (default), `off` or `system` (as in Windows, §9.1) |
| Planned: `ui.default_level`, `ui.block_levels` | Detail level (JSON map for the blocks, §9.2) |
| Planned: `pin.hash`, `pin.detailed_requires_pin`, `pin.failures`, `pin.locked_until_ms` | §6.5; the hash is an Argon2id PHC string |
| Planned: `tracking.private_mode` | §6.6 |
| `report.notify` | Default true: the "Weekly report ready" notification (§9.4) |
| `report.announced_week` | The Monday of the week that was last announced; written by the app |
| Planned: `privacy.incognito` | `time_only` (default) or `not_tracked` (§6.6) |
| `categories.productivity_labels` | JSON array of the five level names, in their fixed order (§5.3); no row = the defaults |

### 5.4 Backups

- **DB backup before upgrade:** on start, before migrating, the app compares its version and latest migration with the DB's (`settings` key `app.last_version`, the migrations table). If either differs (or the DB has no recorded version), it copies the DB with `VACUUM INTO` (a consistent copy) to `<data dir>\backups\tracker-<old version>-<UTC date>.db` and keeps the last 5 (an old one that can't be deleted is logged and tried again next time). If the backup fails, the app stops with an error (log and message box) instead of migrating without one. The same goes for a database that can't be opened (`startup.rs`): the box says whether it is damaged (and how to go back to a backup), from a newer version (no backup is made then) or otherwise not available, and the app exits without changing it. Migrations stay forward-only; going back means reinstalling the old version and restoring a backup by hand (steps: `docs/RELEASE.md`).
- **Copy prod → dev:** `pnpm db:copy-prod` copies the prod DB into the dev data dir with SQLite's online backup (consistent while prod runs; prod is opened read-only). It refuses while the dev app runs (its single-instance mutex `<identifier>-sim` exists) and backs up the existing dev DB into the dev `backups\` first. A `devtools` binary, not shipped.
