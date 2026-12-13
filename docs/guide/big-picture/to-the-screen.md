# From the database to the screen

```admonish abstract title="In short"
- What you see is **stored time + live time**.
- Stored time comes from the database, live time from the collector's memory.
- A moment called *settled* separates them, so that no second is counted twice or lost.
```

## Why two parts?

The database is written every 10 seconds. If the dashboard only read that, its numbers would jump every 10 seconds. And the pending time in it may still change. So the collector also hands out a *live snapshot*, each second.

```mermaid
flowchart LR
  DB[("Database")] -- "time before<br/>settled" --> ADD(("+"))
  C["Collector's memory"] -- "time after<br/>settled" --> ADD
  ADD --> UI["2 h 14 min 07 s"]
```

## An example

Back to [leaving the desk](leaving-the-desk.md), at 14:02:59. Your last input was at 14:00:00, and the last write was at 14:02:50.

| | Until |
| --- | --- |
| Written to the database | 14:02:51 |
| **Settled** | **14:00:00** |
| Now | 14:03:00 |

*Settled* means: stored, and it won't change any more. The time since 14:00:00 is stored too, but it is pending and may turn into AFK. So the settled point stays at 14:00:00.

| Part | From | To | Source |
| --- | --- | --- | --- |
| Stored | start of the day | 14:00:00 | Database |
| Live, pending | 14:00:00 | 14:03:00 | Snapshot |

One second later the time has become AFK and is written. Settled jumps to 14:03:01, and the live part is empty.

## How the dashboard keeps up

1. Each second Rust sends an *event* named `live` to the page, with the live time already added up per block and site.
2. The page adds it to the stored numbers it has.
3. When the settled point has moved, the page asks for the stored numbers again, up to exactly that point.

For a moment the two don't fit: the live part is new, and the stored part is still the old one. This function notices:

`app/src/dashboard/live.ts`:

```ts
export function fitsUntil(
  untilMs: number | null,
  rangeToMs: number,
  live: Live | null,
): boolean {
  if (live === null) return untilMs === null;
  if (untilMs === live.settled_ms) return true;
  // A range that ended before the settled point holds no live time.
  return untilMs === null && rangeToMs <= live.settled_ms;
}
```

- No live data: fine, if the stored part wasn't cut either.
- The stored part ends exactly where the live part begins: they fit.
- A past range, like last week, has no live time at all: that fits too.

As long as they don't fit, the last good result stays on the screen.

```admonish question title="Why not just write every second?"
It would work, but keep the disk busy all day for nothing. Ten seconds is a good middle: after a crash at most ten seconds are missing.
```

## Who else uses this

The tray, the extension's popup and the overlay show "today" as well. They use one function in Rust for it. The dashboard does its own addition in TypeScript, and a test makes sure that both get the same result.

## Read next

- [Threads and messages](threads.md)
