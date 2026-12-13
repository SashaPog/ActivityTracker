# Intermediate and full Detailed

```admonish info title="Planned"
Nothing on this page is built yet. It repeats what the spec and the task list say on December 13, 2026, and may change.
```

```admonish abstract title="In short"
- Three levels: *Compact* and a first *Detailed* exist. *Intermediate* is missing between them.
- The full *Detailed* gets game sessions, a heatmap, focus sessions and context switches.
- Each block can have its own level: games always in detail, browser always compact.
- If you want, *Detailed* opens only with the PIN.
```

## The levels

| Level | Browser block shows | State |
| --- | --- | --- |
| Compact | One number, the top 4 sites | built |
| **Intermediate** | The top 5 with bars, no titles | planned |
| Detailed | All sites, pages inside them | built, gets more |

In *Compact*, a click on a block will open **only that block** by one level. With "⋯ → Always show as …" it stays that way, also after a restart.

## Game sessions

A session is one game with breaks of less than 5 minutes.

| Time | In front |
| --- | --- |
| 20:00–20:40 | Aion 2, played |
| 20:40–20:43 | Browser |
| 20:43–21:10 | Aion 2, of which 10 min AFK |
| 21:10–21:40 | Dinner, PC locked |
| 21:40–22:00 | Aion 2, played |

The list shows two sessions:

| Session | Open | Played | AFK |
| --- | --- | --- | --- |
| 20:00–21:10 | 1 h 7 min | 57 min | 10 min |
| 21:40–22:00 | 20 min | 20 min | – |

## Heatmap

A grid of 7 days and 24 hours. Each field: how many minutes on average you used the PC in that hour. You see at a glance that Tuesday evenings are always full.

## Focus sessions

How long did you stay with one thing? "One thing" is one category, or one app if there are no categories. Interruptions of up to 30 seconds don't count.

| Time | App | Category |
| --- | --- | --- |
| 10:00–10:30 | Editor | Programming |
| 10:30:00–10:30:20 | Chat | Communication |
| 10:30:20–11:00 | Editor | Programming |

**One** focus session from 10:00 to 11:00: 20 seconds of chat don't end it. Shown are the longest one, how many had at least 25 minutes, and the average.

## Context switches

How often did you change to something else? Only changes to something that lasts at least 5 seconds count. In the example above there are two: to the chat and back. In one hour of used time, that is "2 per hour".

## What is decided

- The definitions above.
- The existing *Detailed* is extended, not replaced. Each new part is a card with its own query.
- The ring of category shares belongs to categories and disappears with them.
- Entries with an alias can't be opened. There is nothing below them.

## What is open

How the cards look and in which order is for the page design session (DS.1).

```admonish question title="Noticed while writing"
A focus session should also survive **AFK of up to 2 minutes**. But AFK always lasts at least as long as its limit: 3 minutes for apps, 5 for browsers. So this would only ever happen in games (1 minute) or with lower limits. Is that meant, or should it be a larger number?
```

**Tasks:** 7.4 (Intermediate), 7.5 (Detailed), 7.6 (level per block).

## Read next

- [Weekly report](weekly-report.md)
- [The dashboard today](../features/dashboard.md)
