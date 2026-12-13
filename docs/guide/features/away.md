# Away: locked, asleep, off

```admonish abstract title="In short"
- If the PC is locked, sleeps, shuts down or another user takes over, you are *away*.
- Windows reports this, so the app doesn't have to guess. It counts from that moment.
- Away time is not part of used time.
- Coming back counts as input.
```

## How it works

Windows sends a message when you lock the PC, put it to sleep or log off. The thread `tracker-system-events` receives it and puts it into the collector's [queue](../big-picture/threads.md), with the exact time.

The collector then:

1. ends the open segment at that moment,
2. forgets the pending time, so it stays active,
3. starts an *away* segment with the reason,
4. writes it at once, because the PC may be off in a second.

## Example: lunch

- 11:59:20: last input in the editor.
- **12:00:00.4: you lock the PC.**
- 12:05:00: it goes to sleep.
- 12:45:00: you wake it. The lock screen shows.
- 12:45:20: you unlock it.

| start | end | state | reason | app |
| --- | --- | --- | --- | --- |
| 11:50:00 | 12:00:00.400 | active | | code.exe |
| 12:00:00.400 | 12:05:00 | away | lock | – |
| 12:05:00 | 12:45:00 | away | sleep | – |
| 12:45:00 | 12:45:20 | away | lock | – |
| 12:45:20 | … | active | | code.exe |

Three things to notice:

- The boundary is 12:00:00.4, between two heartbeats. The time comes from the event.
- The 40 seconds before the lock are active and stay so. You locked the PC, so you were there.
- Waking it up didn't end away. It was still locked.

## Several reasons at once

In the example the PC was locked **and** asleep. So the app keeps a small note for each reason, and only the matching event removes it. If several are set, the strongest is stored:

`crates/tracker-engine/src/collector/away.rs`:

```rust
        if self.ended {
            Some(AwayReason::Shutdown)
        } else if self.asleep {
            Some(AwayReason::Sleep)
        } else if self.disconnected {
            Some(AwayReason::Disconnect)
        } else if self.locked {
            Some(AwayReason::Lock)
        } else {
            None
        }
```

`None` means that you are present.

```admonish question title="Why does coming back count as input?"
You unlocked the PC, so you are there. Without this rule the last input would be 46 minutes ago, and the first second would be AFK.
```

```admonish warning title="Watch out"
AFK and away look alike but aren't. AFK is a guess from missing input and is part of used time. Away is a fact from Windows and isn't.
```

## Read next

- [Gaps and clock changes](gaps.md): when Windows said nothing
- [Pause](pause.md)
