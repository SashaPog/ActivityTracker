# Reports

Crate `tracker-reports` (it only reads), a module of its own. Part of the [specification](../SPEC.md).

### 9.4 Reports

- Weekly report for one Monday–Sunday week, in two versions. It opens on the previous week; ◀ ▶ go to older weeks (any week with data; never the running one). The week starts on Monday at `day_start_hour`, as the dashboard's week (§5.2), so both give the same numbers (owner, Dec 19).
  - **Short:** total used time, active/passive/AFK, top 3 categories with deltas vs the previous week, the productivity levels with deltas (§5.3), longest focus session, the most-used day.
  - **Detailed:** everything per block (top 10 per block, game sessions), the heatmap, context switches per day, all category trends and the productivity levels per day. Without the categories module both category and productivity parts are left out. **Game sessions** (owner, Dec 28) stand by game, the games in the order of the Games block: its time of the week and how many sessions, the 3 longest, and "All N sessions" in the window the dashboard has (by date or longest first, short ones hidden).
- Shown in-app. When the app starts, or its dashboard opens, for the first time after a week with used time ends, a Windows notification says "Weekly report ready" (local notification, no network). It can be switched off in Settings → General (`report.notify`, default on); the report stays in the app.
