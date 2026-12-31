# The dashboard

```admonish abstract title="In short"
- The window with your numbers: a day, a week, a month, or your own period (**Custom**): click its first and last day in the calendar, or take the last 7, 14, 30 or 90 days. The mouse wheel scrolls the calendar.
- One total, *used time*, split into the blocks Browser, Games and Apps.
- Today it ticks every second.
- *Compact* shows the overview, *Detailed* opens sites, pages and window titles.
```

## Two designs

**Ledger** keeps your day on the left and scrolls the numbers on the right. The day runs from morning to night, with a note for each longer stretch; click one to see what was in it. For a week or a month the left side lists the days, and a click opens a day. **Classic** (the default) is one flow from top to bottom, with the day strip. Both show the same numbers.

In *Settings → Dashboard* you choose which blocks are shown and in which order, whether their big number counts all used time or only the active part, and how the day strip starts. A hidden block only leaves the page: its time is still recorded.

You choose in *Settings → General → Look*. There is also the **calm mode**, off by default: it hides short explanations and small decorations, never a time. The **theme** can be dark (the default), light, or as in Windows; the overlay stays dark. **Animations** can be on (the default), off, or as in Windows.

## What is on the page

In Ledger the order is: Summary, Now bar, Browser, Apps, Games, In the background. In Classic:

| Part | Shows |
| --- | --- |
| Now bar | What is in front, since when, and its state |
| Summary | Used time, split into active, passive, AFK and pending. Away and desktop beside it, "not counted" |
| Timeline | The [day strip](day-strip.md) |
| Blocks | Browser with its top 3 sites, Games, Apps |
| In the background | On screen and sound only, [not counted](background.md) |

In *Detailed* each block shows the start of its list; "+ N more" opens all of it in a window. Sites open to pages, apps to window titles, games to their sessions.

## Example: how the numbers fit together

Your day so far:

| What | State | Time |
| --- | --- | --- |
| Editor | active | 2 h 00 min |
| Editor | AFK | 10 min |
| YouTube | passive | 40 min |
| GitHub | active | 20 min |
| A game | active | 30 min |
| A game | AFK | 5 min |
| Desktop | – | 3 min |
| PC locked | away | 45 min |

The dashboard says:

- **At the PC today: 3 h 45 min.** That is everything except desktop and away.
- Active 2 h 50 min, passive 40 min, AFK 15 min. Together again 3 h 45 min.
- Blocks: Apps 2 h 10 min, Browser 1 h 00 min, Games 35 min. Together again 3 h 45 min.
- Games shows its whole time as the big number, like the others, and below it how much was played, passive and AFK.

Each way of splitting gives the same total. That is a rule for the whole app, and tests check it.

```admonish question title="Why is AFK part of used time?"
The app was in front and you had it open. Hiding the time would leave holes in the day. So it is counted but always shown apart, and you can judge for yourself.
```

## Small sums that add up

With *Show seconds* off, times are whole minutes. Rounding each part alone gives wrong sums: 1.4 + 1.4 + 1.2 minutes are 4.0, but 1 + 1 + 1 is 3.

So the parts are rounded together. First all are rounded down, then the missing minutes go to those that lost the most. Here that gives 2 + 1 + 1 = 4. The same is done for percentages.

## How it stays current

Each second the page gets an event with the live time and adds it to the stored numbers. The whole way is described in [From the database to the screen](../big-picture/to-the-screen.md).

The row of the site or app in front is marked "Now", and only this one moves.

```admonish warning title="Watch out"
The browser block counts incognito time as "Private time" and unconfirmed time as "No site data". So its sites alone can add up to less than the block, but its rows always add up to all of it.
```

```admonish info title="Planned"
[Categories](../planned/categories.md), month calendar and year heatmap, and [more in *Detailed*](../planned/detailed.md). Arranging the cards in a [grid](../planned/dashboard-grid.md) is an idea without a task.
```

Each card comes from a [module](modules.md) and asks for its own numbers. If its module is off, the card stays only for a range that holds its time.

## Read next

- [The day strip](day-strip.md)
- [What is stored](../big-picture/what-is-stored.md)
