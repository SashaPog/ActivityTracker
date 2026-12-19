# Change the database tables

```admonish abstract title="In short"
- Every change is a new file with a number. It runs once on each PC.
- A file that was released is never edited again.
- Example: a column for a note on each app.
- Before it runs, the app makes a backup by itself.
```

## How it works

The database knows its version, `user_version`. The app has a list of steps:

`crates/tracker-store/src/schema.rs`:

```rust
const MIGRATIONS: &[&str] = &[
    include_str!("migrations/001_initial.sql"),
    include_str!("migrations/002_browser_kinds.sql"),
    include_str!("migrations/003_segment_end_index.sql"),
];
```

`include_str!` puts the text of the file into the program. The length of the list is the version that this program wants: 3.

| Database is at | Steps that run |
| --- | --- |
| 0 (new) | 1, 2, 3 |
| 1 (from 0.3.0) | 2, 3 |
| 3 | none |
| 4 | none: "made by a newer version", the app stops |

## The recipe

1. A new file `crates/tracker-store/src/migrations/004_app_notes.sql`:

   ```sql
   -- A note the user can write to an app.
   ALTER TABLE apps ADD COLUMN note TEXT;
   ```

   Old rows have `NULL` there: "no note".

2. Add it to the list, at the end:

   ```rust
       include_str!("migrations/004_app_notes.sql"),
   ```

3. Test: `cargo test -p tracker-store`. The tests migrate an empty database to the newest version. (Tried out, they pass with these two lines.)

4. If the step changes **data** and not only columns, write a test with old rows. `migration_002_marks_known_browsers_unless_set_by_the_user` is a good model.

5. Try it on a copy of real data, never on the real one:

   ```text
   pnpm db:copy-prod
   pnpm tauri dev
   ```

   The dev database is now at version 4. If you then drop the step (it was only a try), no code knows version 4 any more, and dev refuses to start: "schema version 4 is newer than supported version 3". **Put dev back** by quitting the dev app and running `pnpm db:copy-prod` again: it replaces the dev database with a fresh copy of the real one (the old dev file is kept in `backups\`).

6. Update the tables in `docs/spec/store.md`, and write into `CHANGELOG.md` that the way back is the backup.

## If it is for speed

An index makes questions faster and writing slower. Measure first, without changing anything in the code:

```text
pnpm db:measure --sql "CREATE INDEX test ON segments(app_id)"
```

This works on a copy and prints how long each query takes, now and with a year of data. Step 3 came about this way: "today" had read the whole history.

## What you can't do

| Wish | Why not |
| --- | --- |
| Correct a typo in step 2 | PCs that already ran it won't run it again. Two kinds of databases would exist |
| Delete a column that "nobody needs" | It could be somebody's data. Old backups don't matter, but the live file does |
| Go back a version | There are only steps forward. [The backup](../features/backups.md) is the way back |

```admonish tip title="If you know Java"
This is Flyway in 30 lines: numbered SQL files, applied once, in order.
```

```admonish warning title="Watch out"
Not every change needs a step. A new [signal](add-signal.md) is just another number in an existing column. A new [setting](add-setting.md) is just another row.
```

## Read next

- [tracker-store](../modules/store.md)
- [Cut a release](release.md): old versions must be able to upgrade
