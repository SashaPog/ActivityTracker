# 6. Only real input counts

```admonish abstract title="In short"
- Input is read from the devices themselves, not from Windows' simple clock.
- Reason: some games fake input.
- **Status:** Built. **Since:** 0.3.0.
```

## Context

Windows has a function that tells when the last input was. It was the first plan. But the game Aion 2 sends itself a mouse event about every 50 seconds, so that its own idle check never fires. With the simple clock, a player who had left was never AFK.

## Options

| Option | For | Against |
| --- | --- | --- |
| **Raw Input** | Tells which device the input came from. Faked input has none | More code. May not arrive while a program with admin rights is in front |
| The simple clock, `GetLastInputInfo` | One call, always works | Counts faked input as you |
| The simple clock plus a list of such games | Little work | The list would never be complete |
| A keyboard hook | Sees everything first | Sees everything, also passwords. Slows down input, and anti-cheat systems may object |

```admonish info title="Options added later"
The records name the choice and its reason, but no full list of alternatives. This comparison was made when the page was written.
```

## Decision

Raw Input is the source. Only input from a real device counts. The simple clock stays as a fallback, if Raw Input isn't available or a program with admin rights is in front.

## Consequences

**Good**

- Idle players are AFK.
- Only "there was input" is read, never which key.

**The price**

- Remote control (TeamViewer and others) and the on-screen keyboard don't count as you. A setting for that is [planned](../guide/planned/trust-input.md).
- Touch and pen aren't registered.

**Recorded in:** `docs/SPEC.md` §2.2.1, tasks 2.7–2.10.

## Read next

- [Watching counts, but not everywhere](passive.md)
- [Real input](../guide/features/input.md)
