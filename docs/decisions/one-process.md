# 3. One process, windows are closed for real

```admonish abstract title="In short"
- Tracking and windows are one program.
- Closing the dashboard destroys its window. Nothing of it stays in memory.
- **Status:** Built. **Since:** 0.3.0.
```

## Context

Tracking runs all day, but the dashboard is open for a few minutes. A window with a browser engine in it needs about 100 MB.

## Options

| Option | For | Against |
| --- | --- | --- |
| **One process, destroy windows** | Simple: one program, one log. Little memory in the tray | Opening the dashboard takes a moment each time |
| One process, hide windows | Opens at once | The 100 MB stay all day |
| A Windows service plus an app | Tracks without a user interface | Needs admin rights, and a service has no access to the windows of the desktop |
| Two programs | A crash of the window can't hurt tracking | They have to talk to each other, be started and updated together |

```admonish info title="Options added later"
The records name the choice and its reason, but no full list of alternatives. This comparison was made when the page was written.
```

## Decision

One process. The trackers run in threads of their own. The window is created when you open it and destroyed when you close it. The overlay does the same.

## Consequences

**Good**

- About 4 MB in the tray, about 105 MB with the dashboard open.
- No messages between two programs, no two versions that have to fit.

**The price**

- The dashboard starts on "Today, Compact" each time.
- If the program crashes, tracking ends, too. So code that can crash on purpose (`unwrap`, `panic!`) is forbidden there.

**Recorded in:** `docs/SPEC.md` §1 and §9.1, `docs/PERF.md`.

## Read next

- [The overlay is made of small, ordinary windows](overlay.md)
- [Threads and messages](../guide/big-picture/threads.md)
