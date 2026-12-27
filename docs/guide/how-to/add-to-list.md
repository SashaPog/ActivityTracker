# Add an app to a built-in list

```admonish abstract title="In short"
- The smallest useful change: one line in one file.
- There are lists of games, music players, tools that are not games, and browsers.
- It helps every user. For yourself alone, the settings are enough.
```

## Do you need this at all?

| You want | Then |
| --- | --- |
| **Your** copy to treat an app differently | *Settings → Passive → Apps and games*. No code |
| **Everyone's** copy to know it | This recipe |

## The lists

All but the last are in `crates/tracker-base/src/model/app.rs`.

| List | Effect |
| --- | --- |
| `GAME_EXES` | Is a game, wherever it is installed |
| `GAME_DIRS` | Everything in such a folder is a game |
| `NON_GAME_EXES`, `NON_GAME_DIRS` | Is **not** a game, although it lies in a game folder |
| `MUSIC_EXES`, `MUSIC_HOSTS` | Counts as "listened", never as "watched" |
| `BROWSERS` in `browsers.rs` | Is a browser. Needs more than a line: the extension must know it, too |

## Example: a music player

Say a music player has the file `nuclear.exe`. Its window is visible on the second monitor and makes sound. Without the list, the app takes that for a video: "watched beside". It should be "listened beside".

1. Find the file's name: *Task Manager → Details*. Upper and lower case don't matter there, but the list is in **lower case**.

2. In `crates/tracker-base/src/model/app.rs`, add a line:

   ```rust
   pub const MUSIC_EXES: &[&str] = &[
       "spotify.exe",
       "nuclear.exe",
       // the others stay
   ```

   `&[&str]` is a fixed list of texts.

3. Test:

   ```text
   cargo test -p tracker-base -p tracker-signals
   ```

   One test looks for entries with capital letters. They would never match anything.

4. Add the name to the list in the spec: music is in `docs/spec/signals.md`, games are in `docs/SPEC.md` §4.2. And a line to `CHANGELOG.md`.

5. `pnpm check:all` in `app/`.

## Does it change old data?

| List | Old rows |
| --- | --- |
| Music | Stay as they were: "watched" was decided back then |
| Games | The **kind** belongs to the app, not to the row. At the next start, apps that were a plain *app* so far are looked up again. A new game then moves to the Games block, with all its old time |

```admonish warning title="Watch out"
A kind that a user has set by hand is never changed by the lists. That is on purpose: the person knows better.
```

## Read next

- [Kinds and rules of apps](../features/kinds.md): in which order the lists are asked
- [Add a setting](add-setting.md): the next larger recipe
