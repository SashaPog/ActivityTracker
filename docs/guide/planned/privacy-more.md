# Privacy: incognito, Firefox and private mode

```admonish info title="Planned"
Nothing on this page is built yet, except where it says *today*. It repeats what the spec and the task list say on December 18, 2026, after the privacy design session (6.0), and may change.
```

```admonish abstract title="In short"
- Incognito windows get a setting: not tracked, or time only.
- Without the extension, browser titles stay unrecorded. Firefox titles will not be recorded either.
- Private mode turns everything into "Private time", also what plays in the background.
```

## 1. Incognito windows

**Today:** the extension says "incognito", and nothing else. Stored is the browser with "Private browsing": no title, no address.

**Planned: a setting with two choices.**

| Choice | 21:00–21:20 in an incognito window |
| --- | --- |
| Time only (default) | 20 min "Private browsing". As today |
| Not tracked | No row |

A third choice, tracking incognito windows like normal ones, was dropped in 6.0: it would undo what incognito is for.

## 2. Browser titles without the extension

**Today and planned:** without the extension, the app can't know whether a window is private. So the title is never stored, only "Chrome". A note "Extension not connected: browser titles not recorded" is planned.

## 3. Firefox

**Today:** Firefox isn't known as a browser. It is an app like any other, and the titles of its windows are stored, those of private windows too.

**Planned (6.3):** no Firefox window titles are stored, only "Firefox, 1 h", until Firefox gets real support ([task 8.11](after-mvp.md)).

## 4. Private mode

On at 21:00, off at 22:00. In between you play, write mails and listen to music. Everything in that hour, the background too, becomes "Private time" with its state, without names. Details are on [the PIN page](privacy-pin.md#example-private-mode).

## What is decided

- Nothing of an incognito window is ever guessed. Only the extension's word counts.
- Privacy has no switch, so private mode can't be ended by switching something off.

**Tasks:** 6.3 (incognito setting, Firefox), 6.6 (private mode).

## Read next

- [Categories](categories.md)
- [Privacy by design](../big-picture/privacy.md): what holds today
- [Titles only from confirmed tabs](../../decisions/confirmed-tabs.md)
