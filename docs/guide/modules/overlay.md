# tracker-overlay: what floats on top

```admonish abstract title="In short"
- Decides **what** the overlay shows, **where** each panel goes and **whether** it is visible.
- It opens no window. The shell does that and follows the plan.
- So sizes and positions can be tested with made-up monitors.
```

## What is in it

| File | Job |
| --- | --- |
| `table.rs` | One entry per widget |
| `settings.rs`, `settings/` | The twelve settings, and the three widgets with their items |
| `place.rs` | From settings and monitors to a plan: which windows, how large, where |
| `view.rs`, `view/stored.rs` | The numbers for each widget |
| `hotkey.rs` | Reads "Ctrl+Shift+O" and checks it |

## Visible or not?

`crates/tracker-overlay/src/lib.rs`:

```rust
pub fn should_show(s: &OverlaySettings, move_mode: bool, front_is_game: bool) -> bool {
    s.enabled && (move_mode || (s.visible && (s.auto_hide == AutoHide::Off || front_is_game)))
}
```

- It has to be switched on at all (`enabled`).
- While you move panels, they always show.
- Otherwise it mustn't be hidden by the shortcut (`visible`), and with "only over games" a game has to be in front.

| enabled | visible | auto-hide | game in front | shown |
| --- | --- | --- | --- | --- |
| yes | yes | off | no | **yes** |
| yes | yes | games | no | no |
| yes | yes | games | yes | **yes** |
| yes | no | off | yes | no |

## Where a panel goes

**Example.** A monitor of 1920 × 1080, the taskbar takes 48 pixels at the bottom. The Pill is 300 × 34 and sits at the bottom right. The distance to the edge is 16.

```text
x = 1920 − 300 − 16 = 1604
y = (1080 − 48) − 34 − 16 = 982
```

On a screen with 150 % scaling all three sizes are multiplied by 1.5 first. With two widgets in one corner, the second moves up by the height of the first plus 8.

The function gets monitors as plain numbers. A test can have a monitor left of the main one, with negative coordinates, without owning one.

## Numbers once a second

The overlay may run for hours over a game, so it must cost next to nothing. Stored time only changes when the collector writes, every 10 seconds. `StoredCache` keeps the sums of it until then. Each second, only the live part is added.

```admonish question title="Why no window code here?"
Windows can only be opened in a running app. With the plan apart, the difficult part is tested and the shell's part is simple: open what is in the plan, close the rest.
```

## Who uses it

Only the shell. It uses `tracker-stats`, `tracker-store` and `tracker-base`.

## The widget table

`table.rs` is the one place that names the widgets: for each its items, how much room they take, its default corner and the module it needs. Settings, placing and content are read from it. A new widget is one entry here and one component in `app/src/overlay/widgets/`.

## Read next

- [The overlay](../features/overlay.md) from the user's side
- [The shell](shell.md): who opens the windows
- [API docs of tracker-overlay](../../api/tracker_overlay/index.html)
