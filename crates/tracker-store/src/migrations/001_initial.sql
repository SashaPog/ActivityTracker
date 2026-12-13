-- Migration 001: initial schema (SPEC §5).
-- Applied migrations are never edited; add a new numbered file instead.

-- Dictionary tables (dedupe repeated strings)
CREATE TABLE apps (
  id            INTEGER PRIMARY KEY,
  exe_name      TEXT NOT NULL UNIQUE,          -- lowercase, e.g. 'chrome.exe'
  exe_path      TEXT,                          -- last seen full path
  display_name  TEXT,                          -- FileDescription, or user override
  kind          TEXT NOT NULL DEFAULT 'app' CHECK (kind IN ('app','browser','game','system')),
  kind_manual   INTEGER NOT NULL DEFAULT 0,
  afk_threshold_s INTEGER,                     -- NULL = inherit
  passive_policy  TEXT CHECK (passive_policy IN ('all','mic_only','none')),
  first_seen_ms INTEGER NOT NULL
);
CREATE TABLE titles (id INTEGER PRIMARY KEY, text TEXT NOT NULL UNIQUE);
CREATE TABLE sites  (id INTEGER PRIMARY KEY, domain TEXT NOT NULL UNIQUE);   -- registrable host, lowercase, no 'www.'
CREATE TABLE urls (
  id      INTEGER PRIMARY KEY,
  site_id INTEGER NOT NULL REFERENCES sites(id),
  url     TEXT NOT NULL UNIQUE                -- normalized, see SPEC §5.1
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
  pattern_enc     BLOB NOT NULL,               -- DPAPI-encrypted UTF-8 pattern (see SPEC §6.4)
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
  passive_reason  INTEGER NOT NULL DEFAULT 0,        -- bit flags: 1 audio, 2 fullscreen, 4 mic
  away_reason     TEXT CHECK (away_reason IN ('lock','sleep','shutdown','disconnect','unknown')),
  category_id     INTEGER REFERENCES categories(id) ON DELETE SET NULL,
  category_manual INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX seg_start  ON segments(start_ms);
CREATE INDEX seg_layer_start ON segments(layer, start_ms);
CREATE INDEX seg_app    ON segments(app_id, start_ms);
CREATE INDEX seg_site   ON segments(site_id, start_ms);

CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);   -- JSON values
