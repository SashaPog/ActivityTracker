# tracker-store: the database

```admonish abstract title="In short"
- Everything that writes to the SQLite file, and all tables.
- The engine sees only six functions of it, the trait `SegmentStore`.
- It also holds the settings, the backups, and the steps from one version of the tables to the next.
- Questions like "how long today?" are not here but in `tracker-stats`.
```

## What is in it

| File or folder | Job |
| --- | --- |
| `schema.rs`, `migrations/` | Opens the file and brings old tables up to date |
| `segment_store.rs` | The promise to the engine |
| `repo/segments.rs` | Inserts, extends and corrects segments |
| `repo/names.rs`, `repo/apps.rs` | Titles, sites, apps: each text once, then only its number |
| `repo/activities.rs`, `repo/privacy/` | Activities, [privacy rules](../features/privacy-rules.md), aliases, converting the past |
| `pin.rs`, `salt.rs`, `cover.rs` | The PIN's fingerprint, the salt, what covers Hidden names |
| `settings.rs`, `settings/table.rs` | One description per setting |
| `backup.rs` | A copy before each upgrade |

## What the engine may ask

`crates/tracker-store/src/segment_store.rs`:

```rust
pub trait SegmentStore {
    // …
    fn title_id(&mut self, text: &str) -> Result<TitleId>;
    // …
    fn write_segments(&mut self, segs: &[Segment]) -> Result<Vec<SegmentId>>;
    // …
    fn replace_segments(&mut self, segs: &[Segment]) -> Result<Vec<SegmentId>>;
}
```

- `title_id`: the number of this text. If it is new, it gets a row first.
- `write_segments`: a segment without an id becomes a new row. One with an id only gets a new end.
- `replace_segments`: cut out what is stored for this time, and put this in its place.
- `Result<…>`: either the value or an error. The caller has to deal with both.

In the app, a SQLite connection keeps this promise. Tests also have a version whose writing fails on purpose, to see that nothing gets lost.

## Example: replacing three minutes

Stored is one row. The AFK limit was reached at 10:03:00, the last input was at 10:00:00.

| id | start | end | state |
| --- | --- | --- | --- |
| 41 | 09:50:00 | 10:03:00 | active |

`replace_segments` gets "10:00:00–10:03:00, afk":

1. Row 41 is cut: its end becomes 10:00:00.
2. A new row 42 is inserted.

| id | start | end | state |
| --- | --- | --- | --- |
| 41 | 09:50:00 | **10:00:00** | active |
| **42** | 10:00:00 | 10:03:00 | **afk** |

Both happen in one *transaction*: either both are in the file, or neither.

```admonish tip title="If you know Java"
`SegmentStore` is the DAO interface. There is no ORM here: plain SQL with `rusqlite`, which is close to JDBC with prepared statements.
```

## Tables change, data stays

The file has a number, `user_version`. Today it is 4. At the start, every step that is missing runs, each in its own transaction. An old step is never edited, because somebody's file has already taken it. See [Change the tables](../how-to/change-tables.md).

```admonish warning title="Watch out"
An older app can't open a newer file. It says so and stops. The way back is the backup: [Backups and upgrades](../features/backups.md).
```

## Who uses it

The engine writes through it. The shell writes settings and rules for apps. `tracker-stats` and `tracker-overlay` use its connection and settings.

## Read next

- [tracker-stats](stats.md): asking the database
- [What is stored](../big-picture/what-is-stored.md): all tables with examples
- [API docs of tracker-store](../../api/tracker_store/index.html)
