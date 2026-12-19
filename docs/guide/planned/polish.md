# Polish

```admonish info title="Planned"
Nothing on this page is built yet. It repeats what the spec and the task list say on December 19, 2026, and may change.
```

```admonish abstract title="In short"
- After the last large feature, the app is made smooth.
- A light theme, a rich settings page, calm animations, good empty pages.
- And everything that other people need to install it without help.
```

## Animations and empty pages

Bars and numbers move gently when they change. If Windows is set to "no animations", they don't.

Each card gets two more faces: "No data yet" for an empty day, and a placeholder while it loads. So a fresh installation looks intentional.

## Light theme

Today the app is always dark. In future it follows the setting of Windows: switch Windows to light, and the open window changes, too.

All colors are in one file already. So only this file gets a second column:

| Token | Dark | Light |
| --- | --- | --- |
| background | dark grey | to be chosen |
| text | light | to be chosen |
| active, passive, AFK | as today | readable on white |

Both must have enough contrast, and a check makes sure that no color is forgotten.

## Rich settings

Almost everything about the display can be set, with good defaults. Examples from the list:

- What does the large number of a block show: used, active or open?
- Which blocks are visible, and in which order?
- How high is the strip, and from what length is a bar shown?
- When does your day start? How are times written?

With that come a search box and "back to default", for one setting or for all.

**Example.** You type "seconds". Two hits: "Show seconds" for the dashboard, and the one for the extension's popup.

## For other people

- The installer brings along what Windows may lack. There is also a ZIP that needs no installation.
- No admin rights. Windows 10 (1903 or later) and 11.
- Removing the app asks whether the data should go, too. The answer is "no" unless you tick it.
- A text for users: what is recorded, and that nothing leaves the PC.
- Before the first copy is given away, virus scanners are tried on it.
- The extension should come from the Chrome Web Store some day. Today you load it by hand.

New versions are fetched by hand. The app never asks the network.

## What is decided

- Dark stays the default in the design. Windows decides which one is shown.
- All points above as goals.
- The settings page is written by hand. Its limits and defaults come from the [settings table](../../decisions/settings-table.md), so they are written once (a technical choice of December 19; the owner may change it).

## What is open

- The exact list of settings. It is agreed with the owner before the work starts.

**Tasks:** P.1 (animations, empty pages), P.2 (light theme), P.3 (settings), P.4 (distribution).

## Read next

- [After the MVP](after-mvp.md)
- [Settings today](../features/settings.md)
- [Cut a release](../how-to/release.md)
