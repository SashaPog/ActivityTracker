# Incognito, Firefox and private mode

```admonish abstract title="In short"
- Incognito windows: the time only, or nothing at all. You choose.
- Without the extension, browser titles are not recorded. Firefox titles never.
- Private mode turns everything into "Private time", also what plays in the background.
```

## Incognito windows

The extension says "incognito", and nothing else. On the *Privacy* screen you choose what that records:

| Choice | 21:00–21:20 in an incognito window |
| --- | --- |
| Time only (default) | 20 min "Private browsing": no title, no address |
| Not tracked | No row |

## Browser titles without the extension

Without the extension, the app can't know whether a window is private. So the title is never stored, only "Chrome".

## Firefox

Firefox has no extension here yet. No window title of Firefox or its relatives (LibreWolf, Waterfox, Zen) is stored, only "Firefox, 1 h".

## Private mode

You switch it on in the tray or on the *Privacy* screen. On at 21:00, off at 22:00, you play and write mails, and music runs:

| start | end | app | title | private | state |
| --- | --- | --- | --- | --- | --- |
| 21:00 | 21:50 | – | – | 1 | active |
| 21:50 | 22:00 | – | – | 1 | afk |

The day keeps its full length, but nobody can see with what. It differs from a [pause](pause.md), in which nothing is recorded at all.

Switching it on needs no PIN. Switching it off does, if one is set. The extension's popup says that it is on.

```admonish question title="How does the tray know the app to hide, in private mode?"
It doesn't read the history, where nothing has a name then. It asks Windows which window is nearest the front, leaving out the taskbar, floating windows and the tracker itself.
```

## Read next

- [Privacy rules](privacy-rules.md)
- [Privacy by design](../big-picture/privacy.md)
