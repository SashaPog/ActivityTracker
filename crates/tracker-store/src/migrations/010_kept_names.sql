-- An Alias rule can keep the real names (SPEC §6.3, task 7.12.11).
-- NULL: a rule made before there was a choice.
ALTER TABLE privacy_rules ADD COLUMN keep_name INTEGER;

-- The names behind aliased time, apart from every other table, so that no
-- screen can show them: only deleting their rule reads them. '' is none.
-- No foreign key on rule_id: the rule is deleted before its time is given back.
CREATE TABLE kept_names (
  id          INTEGER PRIMARY KEY,
  rule_id     INTEGER NOT NULL,
  exe_name    TEXT NOT NULL,
  exe_path    TEXT NOT NULL DEFAULT '',
  description TEXT NOT NULL DEFAULT '',
  title       TEXT NOT NULL DEFAULT '',
  site        TEXT NOT NULL DEFAULT '',
  url         TEXT NOT NULL DEFAULT '',
  private     INTEGER NOT NULL DEFAULT 0      -- it was 'Private time' (incognito)
);
CREATE UNIQUE INDEX kept_key
  ON kept_names(rule_id, exe_name, title, site, url, private);

ALTER TABLE segments ADD COLUMN kept_id INTEGER REFERENCES kept_names(id);
CREATE INDEX seg_kept ON segments(kept_id) WHERE kept_id IS NOT NULL;
