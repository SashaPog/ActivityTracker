# Categories

```admonish info title="Planned"
Nothing on this page is built yet. It repeats what the spec and the task list say on December 13, 2026, and may change.
```

```admonish abstract title="In short"
- Each time gets a category: Work, Learning, Entertainment, Games…
- Rules decide, for example "youtube.com → Video". You can always correct by hand.
- If you change a rule, the past is sorted anew.
- This page shows the base plan. How far you can change categories is [still open](categories-options.md).
```

## A tree of categories

The app would start with these. You can change or delete all of them.

| Category | Below it | Rating |
| --- | --- | --- |
| Work | Programming, Office, Project X | productive |
| Communication | | neutral |
| Learning | | productive |
| Entertainment | Video, Social, Music | wasting |
| Games | | wasting |
| System | | neutral |

A category has a color. The dashboard shows the shares as a ring: "Work 52 %, Entertainment 30 %…". What is below counts for the one above: Programming is part of Work.

## Which rule wins?

From strong to weak:

1. What you set by hand.
2. The category of the [alias](privacy.md).
3. Rules: beginning of an address, then genre, then domain, then word in the title, then app.
4. Nothing fits: "Uncategorized".

**Example.** Rules: `youtube.com` → Video, genre `Music` → Music, title contains `Jira` → Work, `chrome.exe` → System.

| Time with | Category | Because |
| --- | --- | --- |
| youtube.com, a film review | Video | Domain |
| youtube.com, a music video | **Music** | Genre beats domain |
| youtube.com, "How we use Jira" | Video | Domain beats title |
| `code.exe`, "JIRA-12 fix.rs" | Work | Title, upper and lower case don't matter |
| some.page in Chrome | System | Only the app fits |

## Example: a new rule changes the past

At noon you add "title contains Jira → Work". This morning's rows:

| start | end | title | before | after |
| --- | --- | --- | --- | --- |
| 09:00 | 09:40 | Jira - Board | – | **Work** |
| 09:40 | 10:00 | Pull requests | Programming | Programming |
| 10:00 | 10:15 | Jira - Login bug | *Learning, by hand* | *Learning, by hand* |

This runs in the background, in portions of 5,000 rows, and shows its progress. Times set by hand and alias times are left alone.

## The genre from YouTube

Music and a lecture are on the same site. YouTube itself knows the difference: each video has a genre like "Music", "Gaming" or "Education".

The extension would read it on the page and send it along. The app stores it with the **address**, not with the time. So if it comes a second late, the row isn't split.

```admonish warning title="Watch out"
The genre comes from the inner workings of YouTube, which can change at any time. So it has to be tried on the real site first. If it is missing, the domain rule counts, and nothing breaks.
```

## The Categories screen

- The tree: add, rename, move, color, rating.
- The rules of each category.
- A box for trying out: type an address, and it says which rule wins.

## What is decided

- The order in which rules win, and that corrections by hand stay.
- Categories are a [module](modules.md) with a switch. Off: the data is kept but not shown.
- An alias has a category of its own. Ignored time has none.

## What is open

The large questions have [a page of their own](categories-options.md). One small one is for later: should a *visible* music video count as "listened" instead of "watched"? It is marked as optional.

```admonish question title="Noticed while writing"
The rules at the start contain `steam.exe` → Games, but none for the games themselves. As written, a game like Aion 2 would be in the **block** Games but in the **category** "Uncategorized". Shouldn't apps of the kind *game* go there by themselves?
```

**Tasks:** 7.0 (design session), 7.1 (rules), 7.2 (screen), 7.10 (YouTube genre).

## Read next

- [Categories: what is open](categories-options.md)
- [Timeline and manual fixes](timeline.md)
