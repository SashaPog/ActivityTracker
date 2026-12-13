# Backups and upgrades

```admonish abstract title="In short"
- Before a new version touches your data, it makes a copy.
- The five newest copies are kept.
- If the copy fails, the app doesn't start, and nothing is changed.
- A newer version can always read old data. The reverse isn't true.
```

## When a copy is made

At each start the app compares two things with the database: its own version, and the version of the tables (the *schema*).

`crates/tracker-store/src/backup.rs`:

```rust
pub fn needs_backup(db: &DbVersion, app_version: &str, schema: i64) -> bool {
    db.schema != schema || db.app_version.as_deref() != Some(app_version)
}
```

In words: make a copy if the tables are different **or** (`||`) another version of the app was here last.

## Example: from 0.5.0 to 0.5.1

You install 0.5.1 and start it.

1. The database says: last used by 0.5.0. So a copy is due.
2. The copy is written:

   ```text
   %LOCALAPPDATA%\com.activitytracker.app\
   ├─ tracker.db
   └─ backups\
      ├─ tracker-0.4.1-20261130-071502.db
      └─ tracker-0.5.0-20261213-184833.db      ← new
   ```

   The name holds the old version and the time, in UTC.
3. If there are more than five now, the oldest is deleted.
4. Only now the missing [migrations](../big-picture/what-is-stored.md#where-the-file-is) run. 0.5.1 adds an index to the tables.
5. The database is marked as "last used by 0.5.1". At the next start no copy is due.

```admonish question title="Why not just copy the file?"
While the app works, the newest data may still be in a second file beside it (`tracker.db-wal`). A plain copy could miss that. SQLite has a command of its own for a complete copy, `VACUUM INTO`.
```

## When something goes wrong

A window says what happened and what you can do. The app then ends and changes nothing.

| Case | The window says |
| --- | --- |
| The copy failed, for example because the disk is full | Not started, nothing was changed |
| The data comes from a **newer** version | Install the newest version |
| The file is damaged | How to go back to a copy |

```admonish warning title="Watch out"
Going back to an old version needs the matching copy from `backups\`. What was recorded after it isn't in there. The steps are in `docs/RELEASE.md`, "Restore a backup".
```

```admonish question title="Why no way back for the tables?"
Each migration would need a second one that undoes it. Those would hardly ever run, so nobody would notice if they were broken. A complete copy is simpler and safer.
```

## What these copies are not

They are made at an upgrade, not daily, and they are on the same disk. If the disk dies, they are gone, too. For real safety, copy the folder somewhere else from time to time.

## Read next

- [What is stored](../big-picture/what-is-stored.md)
- [Start and stop](../big-picture/start-and-stop.md)
