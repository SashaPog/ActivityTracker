-- Task 3.3: apps recorded before app kinds existed are all 'app'. Mark the
-- built-in browsers (SPEC §4.2, `model::BROWSER_EXES`) unless the user set
-- the kind.
UPDATE apps SET kind = 'browser'
WHERE kind_manual = 0
  AND kind = 'app'
  AND exe_name IN ('chrome.exe', 'msedge.exe', 'brave.exe', 'vivaldi.exe', 'opera.exe', 'chromium.exe');
