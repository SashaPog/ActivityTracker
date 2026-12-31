# Signals

Sound, microphone, fullscreen, gamepad and background layers. Crate `tracker-signals`; the Win32 calls are in §2.2. Part of the [specification](../SPEC.md).

### 2.4 Audio attribution

Chromium (and others) play audio from a child "audio service" process, not the window's pid. A session counts for process `P` when its pid equals `P`, **or** its image path equals `P`'s image path, **or** `P` is among its ancestors (walk `th32ParentProcessID` via a Toolhelp snapshot, max depth 4; the snapshot is kept for 60 s, or 10 s once a process that sounds or records is not in it, because taking one walks every process of the PC). `explorer.exe` never counts as an ancestor: it starts most apps, so an Explorer window in front would own the music player started from it. System sounds are ignored.

`audible` = the peak value > 0.001 at any read within the last 5 s (5 s hysteresis bridges quiet moments in speech).

For browsers with a connected extension, the **active tab's `audible` flag** replaces process-level audio for the focused window (a background tab playing music does not make the focused tab "passive"). A browser window without extension data (none connected, unreported, incognito) uses process audio.

### 3.3 Layers

| Layer | Content | Affects main state? |
| --- | --- | --- |
| `main` | focused window, one state each | it *is* the main state |
| `bg_watch` ("On screen") | a video that can be seen beside the window in front: a tab in which the extension reports a visible playing video (any monitor, §4.2.1), or a visible window of another audible non-browser app on a **different monitor** than the foreground window. Never a music app or music site. | no |
| `bg_audio` ("Sound only") | sound without a visible video: a tab that is audible in a background tab or a covered or minimized window, or without a video; music apps and music sites whether visible or not; minimized, covered or same-monitor players. | no |

**Games are never recorded beside** the window in front, on either layer (owner, Dec 27): a game's time is the time it is played.

Every other source that plays is recorded (owner, Dec 27): music and a call at once are two rows on `bg_audio`. A layer's total counts the time its sources share once, so neither exceeds the clock; the time of one source (a site or app) counts once too, however many tabs of it play. A source with the same names twice is one, with both reasons. `main` is never overlapped; a background layer's segments may be.

Background layers are recorded while the main state is `active`, `passive` or `afk`, **pending time included**; only `away` and a pause stop them. They have `state = 'passive'` and `passive_reason` 1 (sound), 8 (a visible silent video) or 9 (both). Privacy rules apply to them the same way.

Details:

- **Source.** While something is audible (§2.4, 5 s hold), the sampler lists the audible apps with their top-level windows every 2 s and on a focus change (~0.3 ms; nothing is listed in silence). A sound belongs to the app whose window's process family it is in, else to its own process. Hidden, cloaked (another virtual desktop), shell and tool windows do not count. With nothing in front (the desktop) every monitor counts as another one.
- **Browsers with the extension:** the tabs of its `audible` message (§7.3) decide, not process audio, so each has its site, URL and title. Never the tab in front. `video: true` (its own video plays and can be seen) → `bg_watch`, and for 5 s more while the tab goes on (the next video loads); else, if `audible`, `bg_audio`. A muted tab with a visible video is watched (large videos only, §4.2.1). Browser sound no tab explains (an incognito window, another profile) is not recorded.
- **Browsers without the extension:** always `bg_audio`: nothing says whether a video plays.
- **Music** (`MUSIC_EXES`, `MUSIC_HOSTS` in `model/app.rs`): Spotify, foobar2000, AIMP, Apple Music, iTunes, YouTube Music desktop apps, MusicBee, Winamp, TIDAL, Deezer, …; music.youtube.com, open.spotify.com, soundcloud.com, … are `bg_audio` even while visible. A music video on youtube.com that is visible counts as watched (owner, Dec 19).
- **Task switcher:** for 3 s after an app is left for a window of the shell (`explorer.exe`, which the Alt+Tab switcher is), that app is not recorded: the switcher covers it for a moment.
- **Covered windows:** a non-browser window counts as visible while at least 10 % of it shows under the windows above it (`cover.rs` in `tracker-signals`); see-through (layered) overlays cover nothing. Chrome itself reports a fully covered page as hidden.
- **Stored:** the app; for tabs also title, URL and site; for other `bg_watch` windows the window title; for other `bg_audio` no title.
- Segments merge as in §3.2 (quiet for up to 3 s after the hold does not split) and are written by the same flush. They end when the user goes away, on a pause and on a clock jump.
- **Live:** the `live` event carries the background time since `settled_ms` per day (kept in the collector), so the totals tick every second, also while time is pending.
- Limit: only the default output device is heard (browser tabs are heard on any).
