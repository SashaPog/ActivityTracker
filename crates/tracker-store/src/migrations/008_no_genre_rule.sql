-- Genres are switched off until they are looked into (task P.6): the seeded
-- rule that waits for one would never match. The tables stay.
DELETE FROM category_rules WHERE match_type = 'genre' AND pattern = 'Music';
