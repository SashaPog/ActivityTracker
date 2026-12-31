-- YouTube's genres are gone for good (task P.6). A rule for one can't match any
-- more, and a rule set with one can't be read back by Undo. The CHECK of
-- category_rules still names 'genre': harmless, and not worth a rebuild.
DELETE FROM activity_categories                      -- resolved again when read
WHERE EXISTS (SELECT 1 FROM category_rules WHERE match_type = 'genre');
DELETE FROM category_rules WHERE match_type = 'genre';
DELETE FROM category_rule_undo WHERE rules_json LIKE '%"genre"%';

ALTER TABLE urls DROP COLUMN genre_id;
DROP TABLE genres;
