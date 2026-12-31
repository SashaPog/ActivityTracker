# Settings

```admonish abstract title="In short"
- All settings are rows in one table: a name and a value.
- Each is described in one place: name, default, limits.
- There is one way to change them, and it checks the limits.
- A change counts from the next second. The past stays as it was.
```

## The table

| key | value |
| --- | --- |
| `afk.browser_s` | `600` |
| `dashboard.show_seconds` | `false` |
| `tracking.paused_until_ms` | `1797261300000` |

Only what was changed is there. A missing row means "the default".

```admonish question title="Why not store the defaults, too?"
If a later version has a better default, it should reach everyone who never touched the setting. With a stored copy nobody could tell "chosen" from "never looked at".
```

## Finding and resetting

The search at the top of the Settings page looks through all its pages, and the rows it finds work right there. A setting you changed has *Reset* on its row; *Reset all…* first names what would change. Your history, categories, rules, lists and privacy stay.

## One setting, one description

`crates/tracker-store/src/settings.rs`:

```rust
pub static PASSIVE_CAP_H: Setting<u32> = Setting {
    key: "afk.passive_cap_h",
    module: CORE,
    writer: Writer::Ui,
    default: || DEFAULT_PASSIVE_CAP_H,
    check: |h| within(h, 1..=24, "must be 1-24"),
};
```

- `Setting<u32>`: its value is a whole number that isn't negative.
- `key`: the name in the table.
- `module`: the part of the app it belongs to.
- `writer`: you may change it. `Writer::App` would mean: only the app itself.
- `default`: what counts if there is no row.
- `check`: 1 to 24, or an error with this text.

Reading, writing, checking and resetting are written once, for all settings.

```admonish tip title="If you know Java"
`Setting<T>` is a generic class and this is a constant of it. `|h| within(…)` is the lambda `h -> within(…)`.
```

## Example: you change the browser limit

At 16:00:00 you change it from 300 to 600 seconds.

```mermaid
sequenceDiagram
  participant P as Settings page
  participant T as Tracker
  participant D as Database
  participant C as Collector
  P->>T: afk.browser_s = 600
  T->>T: within 30 to 1800?
  T->>D: store
  T->>C: new configuration
  Note over C: from the next heartbeat on
```

1. The page calls the command `settings_set`.
2. The value is checked. With 5 instead of 600 it would end here, and nothing would be stored.
3. It is stored.
4. The collector gets a message and looks up the limits again.

This is the middle part:

`app/src-tauri/src/tracker.rs`:

```rust
        let mut conn = self.writer()?;
        let done = change(&mut conn)?;
        let config = Config::read(&conn)?;
        if let Some(rt) = lock(&self.runtime)?.as_ref() {
            rt.configure(config);
        }
```

- `writer()` locks the connection that may write.
- `change` does the actual change. It is passed in, so this function works for each kind.
- The configuration is read again and sent. Only then the lock ends.

If two changes come at once, the second waits. So the collector always ends up with what is in the database.

```admonish warning title="Watch out"
A changed limit doesn't change the past. This morning's AFK times were decided with the old one and stay.
```

<details>
<summary>And if a value in the table is broken?</summary>

Then the default counts, and the log gets a line with the name of the setting and the **length** of the value, not the value itself. The app never fails to start because of a bad setting.

</details>

## Module switches

Whole parts of the app have switches of their own, under *Settings → Modules*. They are stored like other settings, but they also start and stop things: [Module switches](modules.md).

## Read next

- [Kinds and rules](kinds.md): settings for a single app
- [Backups and upgrades](backups.md)
