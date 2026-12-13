# 4. Segments instead of samples

```admonish abstract title="In short"
- The app looks once a second, but it stores stretches of time.
- "Word, 10:00–10:42" is one row and not 2,520.
- **Status:** Built. **Since:** 0.3.0.
```

## Context

Every second there is a new heartbeat. Most of them say the same as the one before.

## Options

| Option | For | Against |
| --- | --- | --- |
| **Join equal seconds** | Few rows, and each makes sense by itself | Joining needs rules: how large may a gap be? |
| Store each second | Nothing can go wrong when recording | 86,400 rows a day. Every question has to join them again |
| Store only changes | Even simpler rows | After a crash nobody knows how long the last one lasted |

```admonish info title="Options added later"
The records name the choice and its reason, but no full list of alternatives. This comparison was made when the page was written.
```

## Decision

Equal seconds next to each other become one segment, also over a gap of up to 3 seconds. If app, title, page or state changes, a new one starts. The open segment is written about every 10 seconds.

## Consequences

**Good**

- Small file, fast questions.
- You can read the table and understand the day.

**The price**

- A crash costs up to 10 seconds.
- Boundaries are exact to about one second.

**Recorded in:** `docs/SPEC.md` §3.

## Read next

- [AFK changes the past](retroactive-afk.md)
- [One second, step by step](../guide/big-picture/one-second.md)
