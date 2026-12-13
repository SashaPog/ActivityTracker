# Privacy: PIN and quick hiding

```admonish info title="Planned"
Nothing on this page is built yet. It repeats what the spec and the task list say on December 13, 2026, and may change.
```

```admonish abstract title="In short"
- **Hiding more** never needs the PIN. **Seeing more** always does.
- Hiding takes two clicks: in the extension or in the tray.
- *Private mode* turns everything into "Private time" until you end it.
- A PIN is optional.
```

## The one rule

| Without PIN | With PIN |
| --- | --- |
| Add a rule | See, change or delete rules |
| Pause | Change or remove the PIN |
| Start private mode | End private mode early |
| | Open *Detailed*, if you want it so |
| | Remove old data of a rule |
| | Export (later) |

Without a PIN set, everything is open, and the app suggests setting one.

## Example: unlocking

1. You open *Privacy*. The form "add a rule" is there, the list isn't.
2. You enter the PIN: 4 to 8 digits. The list appears.
3. It stays open until you close the window, or don't touch it for 5 minutes.

Somebody tries to guess it:

| Wrong attempt | Wait |
| --- | --- |
| 1 to 4 | none |
| 5 | 60 s |
| 6 | 2 min |
| 7 | 4 min |
| … | doubled, at most 1 h |

Closing the app doesn't help: the waiting time is stored.

## Example: hide a site while you are on it

You click on the extension's icon and then *Hide this site*.

```text
  example.com
  ( ) Ignore
  ( ) Alias…   [ Reading       v ]
```

A rule for this domain is made. From the next second on it counts. What was recorded before stays, until you choose "Also remove past data for this rule" in the rules. That deletes rows and needs the PIN.

In the tray, *Hide current app* does the same for the app that was in front before you clicked: it is ignored from then on.

## Example: private mode

On at 21:00, off at 22:00. In between you play and write mails.

| start | end | app | title | private | state |
| --- | --- | --- | --- | --- | --- |
| 21:00 | 21:50 | – | – | 1 | active |
| 21:50 | 22:00 | – | – | 1 | afk |

The day still has its full length, but nobody can see with what. It differs from a [pause](../features/pause.md), in which nothing is recorded at all.

## The Privacy screen

- The rules: type, pattern, level, alias.
- The aliases, with their [category](categories.md).
- A list of apps that are never recorded (*blacklist*).
- The PIN, and the switch "Detailed needs the PIN".
- A text that says honestly what all this protects against, and what not.

When you type an alias, the app suggests neutral names like "Project B". If the name contains "secret" or "private", it warns: such a name attracts attention.

## What is decided

All of the above is in the spec. The PIN is stored only as a fingerprint (Argon2id), and the overlay's window can't call any of these functions.

## What is open

- **Private mode while the privacy module is off.** Proposed: it goes on, and its switch in the tray stays visible until it ends.

```admonish question title="Noticed while writing"
The documents don't answer these yet:

- What if you **forget the PIN**?
- Private mode is described for what is in front. What happens to music and videos **in the background** meanwhile?
- The blacklist does the same as an *Ignore* rule for an app. Are two lists needed?
```

**Tasks:** 6.4 (PIN), 6.5 (screen), 6.6 (quick hiding and private mode).

## Read next

- [Privacy: incognito and other questions](privacy-more.md)
- [Intermediate and full Detailed](detailed.md): where the PIN can stand in front
