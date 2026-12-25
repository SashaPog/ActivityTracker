-- Privacy (SPEC §5, §6; task 6.1). `privacy_rules` has no rows in any release
-- before this, so it is rebuilt.
DROP TABLE privacy_rules;
CREATE TABLE privacy_rules (
  id              INTEGER PRIMARY KEY,
  match_type      TEXT NOT NULL CHECK (match_type IN ('app','domain','url','title')),
  pattern         TEXT NOT NULL,               -- plain text (SPEC §6.4); never logged
  level           TEXT NOT NULL CHECK (level IN ('alias','ignore','hidden')),
  alias_id        INTEGER REFERENCES aliases(id) ON DELETE RESTRICT,  -- hidden: optional cover name
  record_duration INTEGER NOT NULL DEFAULT 0,  -- ignore only: keep a 'Private time' segment
  created_ms      INTEGER NOT NULL,
  CHECK (level <> 'alias'  OR alias_id IS NOT NULL),
  CHECK (level <> 'ignore' OR alias_id IS NULL),
  CHECK (level = 'ignore'  OR record_duration = 0)
);

-- One row per distinct activity: only the key, like titles or urls. Hidden
-- (and later categories) are resolved per activity, each in its own table.
CREATE TABLE activities (
  id       INTEGER PRIMARY KEY,
  app_id   INTEGER REFERENCES apps(id),
  site_id  INTEGER REFERENCES sites(id),
  url_id   INTEGER REFERENCES urls(id),
  title_id INTEGER REFERENCES titles(id)
);
CREATE UNIQUE INDEX activity_key
  ON activities(ifnull(app_id,0), ifnull(site_id,0), ifnull(url_id,0), ifnull(title_id,0));

-- NULL for alias, private, desktop and away segments.
ALTER TABLE segments ADD COLUMN activity_id INTEGER REFERENCES activities(id);

INSERT INTO activities (app_id, site_id, url_id, title_id)
  SELECT DISTINCT app_id, site_id, url_id, title_id FROM segments
  WHERE app_id IS NOT NULL AND alias_id IS NULL AND NOT private;
UPDATE segments SET activity_id = (
    SELECT a.id FROM activities a
    WHERE ifnull(a.app_id,0) = ifnull(segments.app_id,0)
      AND ifnull(a.site_id,0) = ifnull(segments.site_id,0)
      AND ifnull(a.url_id,0) = ifnull(segments.url_id,0)
      AND ifnull(a.title_id,0) = ifnull(segments.title_id,0))
  WHERE app_id IS NOT NULL AND alias_id IS NULL AND NOT private;

CREATE INDEX seg_activity ON segments(activity_id, start_ms);

CREATE TABLE hidden_activities (              -- privacy's result: no row = not Hidden
  activity_id INTEGER PRIMARY KEY REFERENCES activities(id),
  rule_id     INTEGER NOT NULL REFERENCES privacy_rules(id) ON DELETE CASCADE
);
