# 16. Eight crates, enforced by the compiler

```admonish abstract title="In short"
- The logic is split into eight crates. Who may use whom is fixed.
- Three ways were compared, the one in the middle was chosen.
- **Status:** Built. **Since:** 0.5.1.
```

## Context

All logic was in one crate. An audit found circles: the engine knew Windows, the statistics knew the collector, and the tiny helper brought the database along. Privacy and categories would have been built on top of that.

## Options

| Option | For | Against |
| --- | --- | --- |
| A: folders in one crate | Least moving | The rules would be checked by our own script, and that can be fooled |
| B: one crate per feature | The strictest walls | Some features have a few hundred lines. What two of them share ends up in the base crate |
| **C: eight crates** | The walls that were broken are checked by the compiler | In `tracker-signals`, the features are only separated by folders |

## Decision

Option C (owner, Dec 12). Only the program around them knows all crates.

Build time was no reason for or against: after a change in the collector, checking takes 1.9 s. And at run time, crates cost nothing.

## Consequences

**Good**

- The engine can be tested without Windows.
- Dangerous code (`unsafe`) is possible in one crate only.
- The helper no longer contains a database.

**The price**

- More files that describe packages.
- A new connection between two crates needs the owner's OK.

**Recorded in:** `docs/ARCHITECTURE.md` §2; the options compared: §5, §6 and §9 of `docs/TARGET-ARCHITECTURE.md` (removed in R.19.3, in git history).

## Read next

- [The collector in ten parts, proven by recorded days](collector.md)
- [Eight crates and their walls](../guide/big-picture/crates.md)
