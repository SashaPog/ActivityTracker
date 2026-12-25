# Tray and start with Windows

```admonish abstract title="In short"
- The app lives in the tray, the small icons beside the clock.
- Closing the dashboard doesn't end the app. Only *Quit* does.
- The tooltip shows today's time and what is in front, never a title.
- A new installation starts with Windows. You can switch that off.
```

## The icon

| You do | It does |
| --- | --- |
| Point at it | "Today: 5 h 12 min used · now: Chrome" |
| Left-click | Opens the dashboard |
| Right-click | Menu: *Open dashboard*, *Pause ▸*, *Resume*, *Private mode*, *Hide current app…*, *Quit* |

While [paused](pause.md) the icon is grey, with a pause sign. *Private mode* and *Hide current app…* are explained with [privacy](private.md).

## The tooltip calculates when you look

There is no need to refresh it all day. When the mouse reaches the icon, the app calculates the text anew.

`app/src-tauri/src/tray.rs`:

```rust
    if REFRESHING.swap(true, Ordering::AcqRel) {
        return;
    }
```

- `REFRESHING` is a yes/no that several threads may use.
- `swap(true, …)` sets it to yes and returns what it was **before**.
- If it was yes already, a calculation is running and this one isn't needed.

Moving the mouse over the icon back and forth so starts one calculation, not twenty. It runs on its own thread, because the [main thread must never wait](../big-picture/threads.md#the-main-thread-must-never-wait).

```admonish tip title="If you know Java"
`REFRESHING` is an `AtomicBoolean`, and `swap` is its `getAndSet`.
```

## Start with Windows

Windows has a list in the registry of what to start when you log in. The app puts itself there with the addition `--minimized`:

```text
activity-tracker.exe --minimized
```

With it, tracking starts but no window opens.

**Example: three ways to start**

| How | Dashboard opens? |
| --- | --- |
| Windows starts it at log-in | no, only the tray |
| You click the app | yes |
| You click it while it already runs | yes, from the running app. The second one ends |

`app/src-tauri/src/autostart.rs`:

```rust
    if had_database || !flavour.allows_autostart() {
        return;
    }
```

This decides at each start whether to switch it on. If there is a database already, this isn't a new installation. Then your choice stays as it is, so an update never switches it on again.

```admonish question title="Why on by default?"
A tracker that you have to think of starting misses half the days. And it is easy to see and to change, in *Settings → General*.
```

The dev version never starts with Windows.

## Read next

- [Start and stop](../big-picture/start-and-stop.md): what happens inside
- [Settings](settings.md)
