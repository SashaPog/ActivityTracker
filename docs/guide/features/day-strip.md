# The day strip

```admonish abstract title="In short"
- One bar for the whole day, colored by state.
- It is drawn a little coarser than the data, so that it stays readable.
- The tooltip always shows the exact times.
- Smoothing is only for the eye: no number comes from it.
```

## The colors

Active, passive, AFK, away and desktop each have one. Hatched means "no data": the app wasn't running, or was paused. The paler end of today is pending.

A day begins at 4 a.m., so a late evening belongs to the day before.

## Why smoothing?

A strip is about 1,000 pixels wide, so one pixel is more than a minute. A day has hundreds of short segments. Drawn exactly, they would flicker in all colors.

Two steps make it calm:

1. **Gaps** under 1 minute are closed.
2. **Bars** under 1 minute are taken over by the longer neighbor that touches them, the shortest first.

## Example

| | Stored | Drawn |
| --- | --- | --- |
| 10:00:00 – 10:20:00 | active | active |
| 10:20:00 – 10:20:40 | AFK | *active* |
| 10:20:40 – 11:00:00 | active | active |
| 11:00:00 – 11:00:30 | no data | *active* |
| 11:00:30 – 11:30:00 | active | active |

You see one bar from 10:00 to 11:30. Point at 10:20:20 and the tooltip says "AFK, 40 s". The 40 seconds are also in the AFK total.

`app/src/dashboard/smooth.ts`:

```ts
    if (
      next &&
      next.start_ms > cur.end_ms &&
      next.start_ms - cur.end_ms < gapMs
    )
      cur.end_ms = next.start_ms;
```

- Is there a next bar, and a gap before it, and is the gap short enough?
- Then the current bar is stretched to where the next one begins.

It works on copies. The exact bars stay as they are, for the tooltip.

```admonish warning title="Watch out"
Pending bars are never taken over, however short. Otherwise the last seconds of today would disappear as soon as you stop typing.
```

## Whole day or active hours

*Active hours* cuts the empty ends off.

**Example.** The first activity is at 8:50, the last at 17:20. The strip takes 15 minutes more on both sides, 8:35 to 17:35, and rounds to full hours: **8:00 to 18:00**.

In the week, all seven days get the same span. So 10 o'clock is at the same place in each, and you can compare them.

```admonish question title="Why is this done in TypeScript and not in Rust?"
It only concerns how something looks. Rust delivers exact bars. Whoever wants to draw them differently changes nothing about the numbers.
```

## With the keyboard

Press <kbd>Tab</kbd> until the strip has the focus, then walk through it with <kbd>←</kbd> and <kbd>→</kbd>. The details appear as with the mouse.

## Read next

- [The dashboard](dashboard.md)
- [Gaps and clock changes](gaps.md): where "no data" comes from
