# After the MVP

```admonish info title="Planned"
Nothing on this page is built yet. It repeats what the spec and the task list say on December 13, 2026, and may change.
```

```admonish abstract title="In short"
- A list of wishes for the time when the main thing is finished.
- None is designed yet. Each gets its own description before work starts.
- What is known: where it plugs in, and that privacy rules apply to it, too.
```

## Use the numbers

| Wish | Example | Task |
| --- | --- | --- |
| **Goals and limits** | "At most 1 h of games per day", with a message from your own PC | 8.1 |
| **Focus mode** | 25 minutes of work, 5 minutes of rest (*Pomodoro*) | 8.2 |
| **Search** | "When did I read the page about pipes?" Only normal names; an alias by its alias, or if you type the real address | 8.3 |
| **Export** | A CSV file for a spreadsheet. Needs the PIN, and aliases stay aliases | 8.6 |

## Know more

| Wish | Example | Task |
| --- | --- | --- |
| **Projects** | The title "main.rs - activity-tracker" says which project it is | 8.4 |
| **Steam and Spotify** | The name of the game, the title of the song. Read on this PC, without network | 8.5 |
| **Background analytics** | "While you play CS2, you mostly watch YouTube" | 8.9 |
| **Firefox** | Sites there, too, with an extension for it | 8.11 |
| **Real icons of sites** | Instead of a colored letter | 8.12 |
| **More controllers** | Also those that don't speak Xbox's language | 8.8 |

## Protect and tidy up

| Wish | Example | Task |
| --- | --- | --- |
| **Encrypted database** | Without the key, the file is unreadable. Optional | 8.7 |
| **Delete old data** | "Keep two years" | 8.8 |

## A widget in the Xbox Game Bar

The [overlay](../features/overlay.md) can't be seen over games in exclusive fullscreen. A widget in Windows' own Game Bar could (8.10). It would be a separate, packaged app.

## Three in more detail

**Icons of sites.** The app never asks the network. But the browser already has the icon, and the extension could pass it on. It would be stored once per site, small. For ignored sites, aliases and private time there is none: an icon would give the name away.

**Firefox.** Messages and helper are [neutral](../../decisions/chromium-only.md). What differs is how the helper is registered and how the extension is built. Until then no Firefox titles are stored ([Firefox today](../features/private.md#firefox)); how its private windows are recognized is worked out with this task.

**Plugins.** Parts by other people, locked in (*WASM*): no network, a time limit, and before the [privacy gate](../../decisions/privacy-gate.md), so the rules apply. There is no task for it. The code is only prepared: see [UI modules and the grid](dashboard-grid.md).

Linux and macOS are also named in the spec as "later", without a task.

## What is decided

- All of it works without network.
- Whatever adds names does so before the gate. Whatever counts uses the one definition of counted time.
- New features are modules with a switch, where that makes sense.

## What is open

- Which of these do you want at all, and in which order? The numbers are no ranking.
- Search shows [Hidden](../features/privacy-rules.md) time only with the PIN.
- For encryption: does the key come from Windows or from the PIN? Both are named.

**Tasks:** 8.1–8.12.

## Read next

- [What is planned](overview.md): back to the overview
- [What the app does](../start/what-it-does.md) today
