# Privacy: PIN and quick hiding

```admonish info title="Planned"
Nothing on this page is built yet. It repeats what the spec and the task list say on December 18, 2026, after the privacy design session (6.0), and may change.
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
| Apply a new rule to past data | See the real names of *Hidden* time |
| Pause | Change or remove the PIN |
| Start private mode | End private mode early |
| | Open *Detailed*, if you want it so |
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

A rule for this domain is made. From the next second on it counts. What was recorded before stays, until you choose "Also apply to past data" on the rules page. That clears the names and keeps the time; it needs no PIN, because it only hides more.

In the tray, *Hide current app* does the same for the app that was in front before you clicked: it is ignored from then on.

## Example: private mode

On at 21:00, off at 22:00. In between you play and write mails. Music in the background becomes "Private time" too.

| start | end | app | title | private | state |
| --- | --- | --- | --- | --- | --- |
| 21:00 | 21:50 | – | – | 1 | active |
| 21:50 | 22:00 | – | – | 1 | afk |

The day still has its full length, but nobody can see with what. It differs from a [pause](../features/pause.md), in which nothing is recorded at all.

## The Privacy screen

- The rules: type, pattern, level, alias, and a test box that shows which rule wins.
- The aliases, with their [category](categories.md).
- The apps that are never recorded: the *Ignore* rules for apps, shown apart.
- Incognito: time only, or not tracked.
- The PIN (set, change, remove, reset), and the switch "Detailed needs the PIN".
- A text that says honestly what all this protects against, and what not.

When you type an alias, the app suggests neutral names like "Project B". If the name contains "secret" or "private", it warns: such a name attracts attention.

## What is decided

All of the above is in the spec. The PIN is stored only as a fingerprint (Argon2id), and the overlay's window can't call any of these functions.

## Forgotten PIN

There is no recovery by email or online: the app never connects (see [No network](../../decisions/no-network.md)). Instead, *Reset PIN* removes the PIN **and all rules**:

- What was recorded before keeps its time and shows no real names: alias time stays "Reading", Hidden time becomes its alias or "Private time".
- From then on, everything is recorded as usual, because no rules are left.

Resetting with an authenticator app on the phone, so that the rules could stay, is an idea for later.

**Tasks:** 6.4 (PIN), 6.5 (screen), 6.6 (quick hiding and private mode).

## Read next

- [Privacy: incognito, Firefox and private mode](privacy-more.md)
- [Intermediate and full Detailed](detailed.md): where the PIN can stand in front
