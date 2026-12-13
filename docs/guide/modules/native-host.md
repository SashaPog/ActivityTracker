# native-host: the messenger

```admonish abstract title="In short"
- A tiny program of its own, about 260 KB. The browser starts it, not you.
- It passes messages between browser and app, and doesn't read them.
- It stores nothing. If the app isn't there, messages are dropped.
- It ends when the browser closes the connection.
```

## Two directions, two threads

```mermaid
flowchart TD
  B["Browser"] -- "stdin" --> T1["main thread"] -- "pipe" --> A["App"]
  A -- "pipe" --> T2["second thread"] -- "stdout" --> B
```

A read waits until something comes. If one thread did both, it would be stuck waiting for the browser while the app has something to say.

`native-host/src/lib.rs`:

```rust
        while let Ok(Some(frame)) = read_frame(&mut stdin) {
            let conn = current
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone();
            if let Some(conn) = conn
                && write_frame(&mut &*conn, &frame).is_err()
            {
                // The pipe side sees the broken pipe too and reconnects.
                conn.cancel();
            }
        }
```

- `while let Ok(Some(frame))`: as long as there is a next message. When the browser closes, the loop ends, and with it the program.
- `current` is the connection to the app, if there is one. `lock()`, because the second thread replaces it.
- No connection: nothing happens, the message is gone.
- Writing fails: cancel. The second thread notices and connects anew, every 5 seconds.

```admonish question title="Why may messages be dropped?"
Each describes how it is *now*. When the app comes back it says `resync`, and the extension tells everything again.
```

## Who may start it?

The browser tells the program which extension is asking. Only two are known, prod and dev:

`native-host/src/main.rs`:

```rust
    let origin = std::env::args().nth(1).unwrap_or_default();
    let Some(flavour) = Flavour::from_origin(&origin) else {
        // stderr ends up in the browser's log at most; no origin text.
        eprintln!("native-host: unknown caller");
        return ExitCode::from(2);
    };
```

- `args().nth(1)` is the first argument, like `chrome-extension://<id>/`.
- `let … else`: if it fits, go on with `flavour`. Otherwise, do the block and leave.

So the dev extension gets the dev app's pipe, and never the one with your real data.

```admonish tip title="If you know Java"
`let … else` is a guard: `var f = find(origin); if (f == null) { …; return; }`, but the compiler checks that the block really leaves.
```

## Why so small?

One runs per connected browser profile, all day. So it uses only `tracker-browser`, not the engine, not the database, no window system. The list of what it may use is in its `Cargo.toml`, and it has one entry of ours.

```admonish warning title="Watch out"
`println!` would break it: standard output belongs to the browser, and each stray character destroys a message.
```

## Read next

- [How the extension connects](../features/extension.md)
- [The browser extension](extension.md)
- [API docs of native-host](../../api/native_host/index.html)
