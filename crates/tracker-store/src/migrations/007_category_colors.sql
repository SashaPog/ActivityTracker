-- The seeded category colors stay clear of the state colors (Active blue,
-- Passive teal, AFK amber, away grey): on the timeline they looked like states.
-- A color the user changed is kept.
UPDATE categories SET color = CASE id
  WHEN 1 THEN '#8b5cf6'
  WHEN 2 THEN '#a78bfa'
  WHEN 3 THEN '#c4b5fd'
  WHEN 4 THEN '#a3e635'
  WHEN 5 THEN '#16a34a'
  WHEN 10 THEN '#ef4444'
  WHEN 11 THEN '#b08968'
END
WHERE (id, color) IN (VALUES
  (1, '#6f7cf6'),
  (2, '#8f9bff'),
  (3, '#b4bcff'),
  (4, '#22d3ee'),
  (5, '#34d399'),
  (10, '#facc15'),
  (11, '#94a3b8'));
