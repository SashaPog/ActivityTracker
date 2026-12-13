# Pause

```admonish abstract title="In short"
- You can switch tracking off for 15, 30 or 60 minutes, or until you resume.
- While paused the app doesn't even look. Nothing is stored.
- A pause survives a restart of the app.
- Paused time shows as "No data".
```

## How to use it

Right-click the tray icon: *Pause ▸ 15 min*. The icon turns grey, and its tooltip says "paused, 12 min left". The dashboard and the extension's popup show it, too. *Resume* ends it early.

## Step by step

1. A shared switch is set that the sampler reads each second.
2. The collector gets a message and ends the open segment.
3. It also writes the end of the pause to the settings, as `tracking.paused_until_ms`.
4. Each second the sampler sees the switch and does nothing.
5. When the time has come, the **sampler** ends the pause and tells the collector.

`crates/tracker-engine/src/runtime/sampler.rs`:

```rust
        if self.pause.get().is_some() {
            // Paused: no samples at all (SPEC §6.6).
            if !self.pause.expire(clock.now_ms()) {
                return true;
            }
```

- `get().is_some()`: is there a pause?
- `expire(…)` ends it if its time has come, and answers whether it did.
- If not, the function returns before it has asked Windows anything. `true` means "keep ticking".

```admonish tip title="If you know Java"
The switch is an `AtomicLong` with two special values for "not paused" and "until resumed". `expire` uses `compareAndSet`, so that a pause you change in the same moment isn't ended by mistake.
```

## Example: 15 minutes

You work in the editor from 14:50:00 and pause at 15:00:00.

| start | end | state | app |
| --- | --- | --- | --- |
| 14:50:00 | 15:00:00 | active | code.exe |
| 15:15:00 | 15:16:00 | active | code.exe |

For the 15 minutes there is **no row at all**, not even "paused". Resuming counts as input, so the first minute after it is active.

```admonish question title="Why no 'paused' row?"
A pause is for things that are nobody's business. Even "here I paused" would be a piece of information you didn't ask for.
```

## Lock and sleep during a pause

The app still remembers *whether* the PC is locked, but stores nothing. So if a pause runs out while the PC is locked, recording starts with "away" and not with "active".

## After a restart

At start the app reads `tracking.paused_until_ms`:

| Found | Then |
| --- | --- |
| no row | not paused |
| a time in the future | the pause goes on |
| a time in the past | it is over |
| `null` | paused until you resume |

## Read next

- [Tray and start with Windows](tray.md)
- [Settings](settings.md): the table this is stored in
