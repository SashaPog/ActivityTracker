-- Categories (SPEC §5, §5.3; task 7.1.1). `categories` and `category_rules`
-- have no rows in any release before this, so both are rebuilt.
-- `aliases.category_id` keeps pointing at the new table (same name).
DROP TABLE category_rules;
DROP TABLE categories;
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
CREATE TABLE activity_categories (                        -- the categories' result; no row = not resolved yet
  activity_id  INTEGER PRIMARY KEY REFERENCES activities(id),
  category_id  INTEGER REFERENCES categories(id) ON DELETE SET NULL,   -- NULL = Uncategorized
  productivity INTEGER NOT NULL CHECK (productivity BETWEEN 0 AND 4),
  rule_id      INTEGER                                    -- the winning rule, for the test box
);

-- The seed data (§5.3.8). Productivity: 0 Focus work, 1 Other work, 2 Neutral,
-- 3 Personal, 4 Distracting.
INSERT INTO categories (id, parent_id, name, color, default_productivity, sort) VALUES
  (1,  NULL, 'Work',          '#6f7cf6', 1, 0),
  (2,  1,    'Programming',   '#8f9bff', 0, 0),
  (3,  1,    'Office',        '#b4bcff', 1, 1),
  (4,  NULL, 'Communication', '#22d3ee', 2, 1),
  (5,  NULL, 'Learning',      '#34d399', 1, 2),
  (6,  NULL, 'Entertainment', '#f472b6', 4, 3),
  (7,  6,    'Video',         '#fb7185', 4, 0),
  (8,  6,    'Social',        '#e879f9', 4, 1),
  (9,  6,    'Music',         '#f9a8d4', 3, 2),
  (10, NULL, 'Games',         '#facc15', 3, 4),
  (11, NULL, 'System',        '#94a3b8', 2, 5);
INSERT INTO category_rules (match_type, pattern, category_id) VALUES
  ('app', 'code.exe', 2),
  ('app', 'devenv.exe', 2),
  ('app', 'idea64.exe', 2),
  ('domain', 'youtube.com', 7),
  ('domain', 'twitch.tv', 7),
  ('domain', 'reddit.com', 8),
  ('domain', 'x.com', 8),
  ('app', 'discord.exe', 4),
  ('app', 'slack.exe', 4),
  ('app', 'teams.exe', 4),
  ('app', 'steam.exe', 10),
  ('app_kind', 'game', 10);
