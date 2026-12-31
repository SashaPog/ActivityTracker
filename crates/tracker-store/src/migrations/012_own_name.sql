-- The app is called Hourprint now (task P.4.3). Its own row takes the name from
-- the program again when it is next in front; a name set by hand stays.
UPDATE apps SET display_name = NULL
WHERE exe_name = 'activity-tracker.exe'
  AND display_name IN ('Activity Tracker', 'Activity Tracker DEV');
