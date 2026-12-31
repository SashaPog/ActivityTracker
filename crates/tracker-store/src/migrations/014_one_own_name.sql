-- A dev build that was in front before the installed app gave the app's own row
-- its name. A name set by hand stays.
UPDATE apps SET display_name = 'Hourprint'
WHERE exe_name = 'hourprint.exe'
  AND display_name IN ('Hourprint DEV', 'Hourprint MEASURE');
