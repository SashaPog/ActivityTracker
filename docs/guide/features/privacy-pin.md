# The PIN

```admonish abstract title="In short"
- **Hiding more** never needs the PIN. **Seeing more** does.
- A PIN is optional: 4 to 8 digits.
- An unlocked dashboard locks again when you close it, or after 5 minutes without use.
- A forgotten PIN can only be reset, and that removes all rules.
```

## The one rule

| Without PIN | With PIN |
| --- | --- |
| Add a rule | See, change or delete rules |
| Apply a new rule to past data | See the real names of *Hidden* time |
| Pause | Change or remove the PIN |
| Start private mode | End private mode |
| | Open *Detailed*, if you want it so |

Without a PIN set, everything is open, and the app suggests setting one.

## Example: unlocking

1. You open *Privacy*. The rules are hidden. *Add a rule* is there.
2. You enter the PIN. The list appears, and the dashboard shows Hidden names.
3. It stays open until you close the window, or don't touch it for 5 minutes.

Somebody tries to guess it:

| Wrong attempt | Wait |
| --- | --- |
| 1 to 4 | none |
| 5 | 60 s |
| 6 | 2 min |
| 7 | 4 min |
| … | doubled, at most 1 h |

Closing the app doesn't help: the waiting time is stored. The PIN itself is stored only as a fingerprint (Argon2id).

## Where the lock is

The lock is in Rust, not in the screen. A command that needs it answers "the PIN is needed", whatever the screen shows. The overlay's window can't call any of these commands.

The tray, the overlay and the popup never show Hidden names, unlocked or not.

## Forgotten PIN

There is no recovery by email: the app never connects (see [No network](../../decisions/no-network.md)). Instead, *Reset* removes the PIN **and all rules**:

- What was recorded before keeps its time. Alias time stays "Reading". Hidden time becomes its cover name or "Private time", and its real names are gone for good.
- From then on, everything is recorded as usual, because no rules are left.

## Read next

- [Privacy rules](privacy-rules.md)
- [Incognito, Firefox and private mode](private.md)
