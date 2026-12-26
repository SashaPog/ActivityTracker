-- YouTube's video category of a stored address (SPEC §7.6). It is kept with
-- the address only, so the privacy gate drops both together.
CREATE TABLE genres (
  id    INTEGER PRIMARY KEY,
  name  TEXT NOT NULL UNIQUE
);
ALTER TABLE urls ADD COLUMN genre_id INTEGER REFERENCES genres(id);

-- The seeded "Music" category, if the user still has it, takes the genre.
INSERT INTO category_rules (match_type, pattern, category_id)
SELECT 'genre', 'Music', id FROM categories
WHERE id = 9 AND name = 'Music'
  AND NOT EXISTS (SELECT 1 FROM category_rules WHERE match_type = 'genre' AND pattern = 'Music');
