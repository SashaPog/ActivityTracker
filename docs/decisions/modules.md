# 22. Modules that can be switched off

```admonish abstract title="In short"
- Browser, sound, overlay and others can be switched off while the app runs.
- What is off doesn't run at all. Old data stays.
- **Status:** Decided, not built yet. **Since:** planned for step 5.
```

## Context

Not everyone wants everything. Who doesn't want the microphone to be looked at should be able to rule it out, not only hide the result.

## Options

| Option | For | Against |
| --- | --- | --- |
| **A switch while running** | You see the effect at once | Threads and pipes must be able to stop cleanly |
| A choice at the start | Simple to build | A restart for each try |
| Different installers | Nothing unneeded on the disk | Many versions to test |

```admonish info title="Options added later"
The records name the choice and its reason, but no full list of alternatives. This comparison was made when the page was written.
```

## Decision

Switches at run time, with a table that says which module needs which. Decided by the owner:

- A module that is off writes nothing new. Old data is kept and shown.
- **Privacy** has no switch (session 6.0): it is part of the core, so nothing can reveal a hidden name by switching it off.
- **Sound** and **Microphone** are two switches.

## Consequences

**Good**

- You decide what is watched.
- New features have a clear place.

**The price**

- Each combination has to work. So the function that decides what is on will be tested for all of them.

**Recorded in:** `docs/ARCHITECTURE.md` §10; §2–4 and §9 of `docs/TARGET-ARCHITECTURE.md` (removed in R.19.3, in git history), tasks R.15–R.18.

## Read next

- [Planned: module switches](../guide/planned/modules.md)
- [Kinds and rules of apps](../guide/features/kinds.md)
