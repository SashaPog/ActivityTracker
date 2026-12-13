# Privacy: incognito and other questions

```admonish info title="Planned"
Nothing on this page is built yet. It repeats what the spec and the task list say on December 13, 2026, and may change.
```

```admonish abstract title="In short"
- What happens to incognito windows is fixed today. It may become a setting.
- Three more questions belong to the same design session: browsers without the extension, Firefox, and private mode.
- For each, this page shows how it is today and which options were named.
```

## 1. Incognito windows

**Today:** the extension says "incognito", and nothing else. Stored is the browser with "Private browsing": no title, no address.

**Open: a setting with three choices.**

| Choice | 21:00–21:20 in an incognito window |
| --- | --- |
| Not tracked | No row |
| Time only | 20 min "Private browsing". As today |
| Full | Like a normal window, with title and address |

*Full* would need a change in the extension, which sends nothing but "incognito" today.

## 2. Browser titles without the extension

**Today:** without the extension, the app can't know whether a window is private. So the title is never stored, only "Chrome".

| Option | For example |
| --- | --- |
| Keep it so | "Chrome, 2 h" and nothing more |
| The owner can allow titles | "Pull requests - Google Chrome", but also titles of incognito windows |

Planned in any case: a note "Extension not connected: browser titles not recorded".

## 3. Firefox private windows

**Today:** Firefox isn't known as a browser. It is an app like any other, and the titles of its windows are stored. **Those of private windows, too.**

| Option | Effect |
| --- | --- |
| Store no Firefox titles | Safe. "Firefox, 1 h" |
| Recognize private windows | Normal titles stay. How to recognize them isn't described |
| Leave it | As today |

```admonish warning title="Watch out"
This is the only place where a private title can be stored today. If you use Firefox for private things, that matters now and not only in phase 6.
```

## 4. Private mode with the module off

You start [private mode](privacy-pin.md) and then switch the privacy module off. What now?

**Proposed:** it goes on, and its switch stays in the tray until it ends. The reason: switching a module off must never reveal anything.

## What is decided

- Nothing of an incognito window is ever guessed. Only the extension's word counts.
- Firefox gets real support later ([task 8.11](after-mvp.md)). What is decided here then applies to it.

## What is open

The four questions above, and the two about the level [Hidden](privacy.md).

**Tasks:** 6.0 decides. Built in 6.2 and 6.3.

## Read next

- [Categories](categories.md)
- [Privacy by design](../big-picture/privacy.md): what holds today
- [Titles only from confirmed tabs](../../decisions/confirmed-tabs.md)
