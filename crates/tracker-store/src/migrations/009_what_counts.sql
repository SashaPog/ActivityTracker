-- What counts (task 7.12.4).

-- Names read from an exe's version resource could carry what follows their
-- terminating NUL.
UPDATE apps
SET display_name = CAST(substr(CAST(display_name AS BLOB), 1,
                               instr(CAST(display_name AS BLOB), x'00') - 1) AS TEXT)
WHERE instr(CAST(display_name AS BLOB), x'00') > 1;

-- The signals an app's idle time may be passive for, as bits (1 sound,
-- 2 fullscreen, 4 microphone, 8 video); NULL = its kind's. Replaces
-- passive_policy, which is no longer read.
ALTER TABLE apps ADD COLUMN passive_signals INTEGER CHECK (passive_signals BETWEEN 0 AND 15);
UPDATE apps
SET passive_signals = CASE passive_policy WHEN 'all' THEN 15 WHEN 'mic_only' THEN 12 ELSE 0 END
WHERE passive_policy IS NOT NULL;

-- The block and the allow list of passive time and of the background.
CREATE TABLE count_lists (
  part    TEXT NOT NULL CHECK (part IN ('passive', 'background')),
  list    TEXT NOT NULL CHECK (list IN ('block', 'allow')),
  app_id  INTEGER REFERENCES apps(id) ON DELETE CASCADE,
  site_id INTEGER REFERENCES sites(id) ON DELETE CASCADE,
  CHECK ((app_id IS NULL) <> (site_id IS NULL))
);
CREATE UNIQUE INDEX count_lists_one
  ON count_lists (part, list, ifnull(app_id, 0), ifnull(site_id, 0));
