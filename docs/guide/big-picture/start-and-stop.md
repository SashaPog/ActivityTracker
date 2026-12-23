# Start and stop

```admonish abstract title="In short"
- At start, the database is backed up and brought up to date **before** anything else uses it.
- If that fails, the app says so and doesn't start. It never goes on with half a database.
- At the end, the time that is still in memory is written.
```

## Start, in order

The flavour check and the single-instance check are in the function `run` in `app/src-tauri/src/lib.rs`. The rest is a list of named steps in `app/src-tauri/src/boot/steps.rs`; `boot.rs` runs them one after the other. If a step fails, the ones after it never run, and the log says which one failed.

1. **Which flavour am I?** Prod or dev. A debug build with the prod identity stops here.
2. **Am I the only one?** If the app already runs, that one shows its dashboard and this one ends.
3. **Log file.** From now on there is something to read if it goes wrong.
4. **Backup,** if this version is new to the database.
5. **Open the database** and run missing [migrations](what-is-stored.md#where-the-file-is).
6. **Start tracking:** collector, sampler, system events. From here on time is recorded.
7. **Browser:** register the helper program and wait for connections, if that [module](../features/modules.md) is on.
8. **Overlay, live updates, tray.**
9. **Dashboard,** unless Windows started the app at log-in. Then it stays in the tray.

```admonish question title="Why the backup so early?"
Step 5 can change the database. A backup made after that would be useless.
```

## When the database can't be opened

`app/src-tauri/src/boot/steps.rs`:

```rust
    let tracker =
        Tracker::start(&b.db_path()).map_err(|e| Failure::Database(startup::Step::Open, e))?;
```

- `Tracker::start` opens the file and starts the threads.
- `map_err(…)`: if that failed, the step returns a `Failure::Database`, and `?` ends the step there. The backup step before it does the same.
- `start` in the same file sees that failure and calls `startup::fail`. It shows a window that says what happened, that nothing was changed, and what to do. Then the app ends.

## Closing the dashboard is not the end

Closing the window destroys the page, and the app goes on in the tray. Only *Quit* in the tray menu ends it.

## Stop, in order

1. The system events stop, so that no new ones arrive.
2. The sampler stops, so there are no more heartbeats.
3. The collector handles what is still in the queue, writes everything, and ends.

The order matters: the one who writes has to be the last.

<details>
<summary>And when Windows shuts down?</summary>

Windows doesn't wait for long. The invisible window of the system events is told, sends "session ends" to the collector, and waits until everything is written, but at most 4 seconds. Only then does it let Windows go on.

If the power fails, nothing can be done. At most the last 10 seconds are missing.

</details>

## Read next

- [Privacy by design](privacy.md)
