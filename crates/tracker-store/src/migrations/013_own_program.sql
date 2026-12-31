-- The program of the app itself is hourprint.exe now (task P.4.3), so its time
-- of before and after stays one app, and a rule for it still matches.
UPDATE OR IGNORE apps SET exe_name = 'hourprint.exe'
WHERE exe_name = 'activity-tracker.exe';
-- Again after 012: a dev build could have filled the old name in since.
UPDATE apps SET display_name = NULL
WHERE exe_name = 'hourprint.exe'
  AND display_name IN ('Activity Tracker', 'Activity Tracker DEV');
UPDATE category_rules SET pattern = 'hourprint.exe'
WHERE match_type = 'app' AND pattern = 'activity-tracker.exe';
UPDATE privacy_rules SET pattern = 'hourprint.exe'
WHERE match_type = 'app' AND pattern = 'activity-tracker.exe';
