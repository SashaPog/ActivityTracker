# Categories

```admonish info title="Planned"
Nothing on this page is built yet. It repeats what the spec and the task list say on December 18, 2026, after the categories design session (7.0, December 17–19).
```

```admonish abstract title="In short"
- Each piece of time gets two labels: a **category** (*what* was it: Work, Video, Games…) and a **productivity** (how useful was it *to you*: five levels).
- Rules decide, for example "youtube.com → Video". To change one thing, you make a narrower rule.
- The app decides once per *activity* (app + site + address + title), not per row. So a changed rule sorts the whole past anew in a moment.
- How the session got there: [Categories: decisions](categories-options.md).
```

## Two labels

| | Answers | Example |
| --- | --- | --- |
| **Category** | *What* was it? | Programming, Video, Music |
| **Productivity** | How useful was it *to me*? | Focus work, Other work, Neutral, Personal, Distracting |

There are always these five productivity levels, in this order. You can rename them, not add or remove any.

Each category has a default productivity. A rule can override it. Example day:

| Time | What | Category | Productivity | From |
| --- | --- | --- | --- | --- |
| 09:00–11:00 | VS Code | Programming | Focus work | the category |
| 11:00–11:30 | YouTube, cats | Video | Distracting | the category |
| 11:30–12:30 | YouTube, an MIT lecture | Video | **Focus work** | a rule for that channel |

The dashboard then shows *Programming 2 h, Video 1.5 h* in the category ring, and *Focus work 3 h, Distracting 0.5 h* in the productivity block. The lecture stays "video", but useful video.

## The tree the app starts with

You can change or delete all of it.

| Category | Below it | Default productivity |
| --- | --- | --- |
| Work | Programming, Office | Other work (Programming: Focus work) |
| Communication | | Neutral |
| Learning | | Other work |
| Entertainment | Video, Social, Music | Distracting (Music: Personal) |
| Games | | Personal |
| System | | Neutral |

What is below counts for the one above: Programming is part of Work. Every game lands in Games by itself, through a built-in rule "app kind = game → Games" that any rule of yours beats.

## One activity, one decision

The tracker writes many rows a day. Most repeat the same thing: the same app, site, address and title. That combination is an **activity**. The app decides an activity's category once and keeps it in a small table. Each row only points to its activity.

```text
 row 10:00–10:12  ─┐
 row 10:40–10:55  ─┼─►  activity #57: chrome, youtube.com, /watch?v=abc, "Lo-fi beats"  ─►  Music, Personal
 row 14:02–14:30  ─┘
```

```admonish tip title="If you know Java"
Instead of a `category` field in every row object, there is a `Map<Long, Result>` by activity id. Privacy keeps a map of its own with the same keys. A new rule rebuilds the map; the rows stay as they are.
```

So:

- **A changed rule changes the past too.** Categories mean the same on every day.
- Before a rule is saved you see a **preview**: what moves where, in hours. After it, **Undo**.

## Which rule wins?

1. The category of an [alias](../features/privacy-rules.md).
2. Rules, in this order:
   1. a rule you **moved up** (in a conflict, "Move this rule up");
   2. the narrower one: beginning of an address, then genre, then domain, then a word in the title, then app, then app kind; a rule with an extra "title contains" beats the same rule without;
   3. the older rule.
3. Nothing fits: "Uncategorized".

**Example.** Rules: `youtube.com` → Video, genre `Music` → Music, title contains `Jira` → Work, `chrome.exe` → System.

| Time with | Category | Because |
| --- | --- | --- |
| youtube.com, a film review | Video | Domain |
| youtube.com, a music video | **Music** | Genre beats domain |
| youtube.com, "How we use Jira" | Video | Domain beats title |
| `code.exe`, "JIRA-12 fix.rs" | Work | Title, upper and lower case don't matter |
| some.page in Chrome | System | Only the app fits |

A rule's productivity counts only if the rule is at least as narrow as the one that gave the category. A broad "`chrome.exe` → Distracting" does not make GitHub (domain rule → Programming) distracting.

## No corrections by hand

You cannot set the category of a single stretch of time by hand. That keeps it simple: the same thing has the same category on every day. To change one thing, make a narrower rule. On the [timeline](timeline.md) you click a bar and choose *Make a rule of this*.

Example: one lecture on YouTube should be *Learning*, not *Video*. A rule for its address (or its channel) does it, and you see in hours what moves before you save.

## Uncategorized

What no rule fits lands in a list, most time first. You assign items one by one or several at once, or drag them onto a category: each makes a rule. An item stays in the list until something gives it a category.

## Deleting

Categories are kept light: there is no archive. To rework the tree, make new categories and move the time into them.

**Delete** asks one thing: where its time goes, to another category or to none. You see in hours what moves before you confirm. With none, its rules are deleted and the other rules decide again. The categories below it move one level up.

## What is counted

The ring and the productivity block count the time you spent *in front of* something, as the totals on the dashboard do: always 100 %. Music in a background tab has a category, but it is shown in the background block, not added to the ring.

## The genre from YouTube

Music and a lecture are on the same site. YouTube itself knows the difference: each video has a genre like "Music", "Gaming" or "Education".

The extension would read it on the page and send it along. The app stores it with the **address**, not with the time. So if it comes a second late, the row isn't split; the activities of that address are just sorted again.

```admonish warning title="Watch out"
The genre comes from the inner workings of YouTube, which can change at any time. So it has to be tried on the real site first. If it is missing, the domain rule counts, and nothing breaks.
```

## The Categories screen

- The tree: add, rename, move, color, default productivity, delete.
- The rules, with a box for trying out: type an address, and it says which rule wins and which others fit.
- Preview and Undo, the Uncategorized list, drag and drop.

## What is decided

All of the above (sessions of Dec 17 and 18). Categories are a [module](../features/modules.md) with a switch: off, nothing is sorted and nothing shown; on again, what was recorded meanwhile is sorted too.

## What is open

Nothing. A visible music video counts as "watched" (December 19); its genre only gives it the category Music.

**Tasks:** 7.1 (core), 7.2 (screen), 7.3 (timeline), 7.10 (YouTube genre).

## Read next

- [Categories: decisions](categories-options.md)
- [Timeline](timeline.md)
