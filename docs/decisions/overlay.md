# 13. The overlay is made of small, ordinary windows

```admonish abstract title="In short"
- The overlay never enters a game. It lies above it.
- Each panel is its own small window, not one large one over the whole screen.
- **Status:** Built. **Since:** 0.3.1.
```

## Context

The overlay should show times above a running game. It must not slow the game down, not be mistaken for a cheat, and never catch a click.

## Options

| Option | For | Against |
| --- | --- | --- |
| **One small window per panel** | Covers only what it shows | 17–20 MB more for each further panel |
| One transparent window over the whole screen | All panels in one, saves that memory | Windows has to blend the whole screen in each picture. One per monitor is needed. If clicks ever stop going through, the whole screen is blocked |
| Draw inside the game | Works in exclusive fullscreen, too | Foreign code in the game. Anti-cheat systems may ban the player |

## Decision

Small windows. Measured on Dec 10, with the dashboard closed:

| Variant | Memory |
| --- | --- |
| 1 small window | 77 MB |
| 3 small windows | 110–112 MB |
| 1 window over the whole screen | 76 MB |

The extra memory only matters in the layout *Separate*. In the normal one, all widgets are in **one** panel.

## Consequences

**Good**

- It never touches the game: no foreign code, no hooks.
- Hidden means closed, and costs nothing.

**The price**

- It can't be seen in exclusive fullscreen. "Borderless" is needed.
- A browser engine for a few numbers is a lot. The owner accepted that: while the overlay is shown, the limit of 50 MB doesn't apply.

**Recorded in:** `docs/spec/overlay.md` §9.10, `docs/PERF.md`.

## Read next

- [Two flavours: prod and dev](flavours.md)
- [The overlay](../guide/features/overlay.md)
