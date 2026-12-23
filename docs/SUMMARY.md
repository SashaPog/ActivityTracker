# Summary

[Welcome](index.md)

# Start here

- [What the app does](guide/start/what-it-does.md)
- [Five ideas to know first](guide/start/five-ideas.md)
- [Run it on your PC](guide/start/run-it.md)
- [Where to find what](guide/start/folders.md)
- [Reading Rust: values](guide/start/rust-values.md)
- [Reading Rust: behavior](guide/start/rust-behavior.md)

# Big picture

- [The parts](guide/big-picture/parts.md)
- [One second, step by step](guide/big-picture/one-second.md)
- [Example: you leave the desk](guide/big-picture/leaving-the-desk.md)
- [What is stored](guide/big-picture/what-is-stored.md)
- [From the database to the screen](guide/big-picture/to-the-screen.md)
- [Threads and messages](guide/big-picture/threads.md)
- [Eight crates and their walls](guide/big-picture/crates.md)
- [Start and stop](guide/big-picture/start-and-stop.md)
- [Privacy by design](guide/big-picture/privacy.md)

# Features

- [AFK: are you still there?](guide/features/afk.md)
- [Kinds and rules of apps](guide/features/kinds.md)
- [Passive: you watch or listen](guide/features/passive.md)
- [When signals don't count](guide/features/passive-limits.md)
- [Real input](guide/features/input.md)
- [Away: locked, asleep, off](guide/features/away.md)
- [Gaps and clock changes](guide/features/gaps.md)
- [Pause](guide/features/pause.md)
- [Sites: which tab is this?](guide/features/sites.md)
- [What is stored of an address](guide/features/addresses.md)
- [How the extension connects](guide/features/extension.md)
- [Video in the browser](guide/features/video.md)
- [What plays in the background](guide/features/background.md)
- [The dashboard](guide/features/dashboard.md)
- [The day strip](guide/features/day-strip.md)
- [The overlay](guide/features/overlay.md)
- [Tray and start with Windows](guide/features/tray.md)
- [Settings](guide/features/settings.md)
- [Module switches](guide/features/modules.md)
- [Backups and upgrades](guide/features/backups.md)

# Modules

- [tracker-base: the shared words](guide/modules/base.md)
- [tracker-win: questions to Windows](guide/modules/win.md)
- [tracker-signals: what they mean](guide/modules/signals.md)
- [tracker-engine: the heart](guide/modules/engine.md)
- [The collector's ten parts](guide/modules/collector.md)
- [tracker-store: the database](guide/modules/store.md)
- [tracker-stats: adding it up](guide/modules/stats.md)
- [tracker-browser: the extension's partner](guide/modules/browser.md)
- [tracker-overlay: what floats on top](guide/modules/overlay.md)
- [native-host: the messenger](guide/modules/native-host.md)
- [The shell: app/src-tauri](guide/modules/shell.md)
- [The user interface: app/src](guide/modules/ui.md)
- [The browser extension](guide/modules/extension.md)
- [Tools and checks](guide/modules/tools.md)

# How-to

- [Add an app to a built-in list](guide/how-to/add-to-list.md)
- [Add a setting](guide/how-to/add-setting.md)
- [Add a signal](guide/how-to/add-signal.md)
- [Add a statistics query](guide/how-to/add-statistic.md)
- [Change the database tables](guide/how-to/change-tables.md)
- [Find out why a time is wrong](guide/how-to/wrong-time.md)
- [Cut a release](guide/how-to/release.md)
- [Write a page of this guide](guide/how-to/guide-page.md)

# Decisions

- [Why it is built this way](decisions/overview.md)
- [1. Rust and Tauri](decisions/rust-tauri.md)
- [2. One SQLite file](decisions/sqlite.md)
- [3. One process, windows are closed for real](decisions/one-process.md)
- [4. Segments instead of samples](decisions/segments.md)
- [5. AFK changes the past](decisions/retroactive-afk.md)
- [6. Only real input counts](decisions/raw-input.md)
- [7. Watching counts, but not everywhere](decisions/passive.md)
- [8. The extension talks through a helper](decisions/native-messaging.md)
- [9. Titles only from confirmed tabs](decisions/confirmed-tabs.md)
- [10. One gate before the database](decisions/privacy-gate.md)
- [11. No network, at all](decisions/no-network.md)
- [12. Only Chromium browsers for now](decisions/chromium-only.md)
- [13. The overlay is made of small, ordinary windows](decisions/overlay.md)
- [14. Two flavours: prod and dev](decisions/flavours.md)
- [15. Only steps forward, with a backup](decisions/migrations.md)
- [16. Eight crates, enforced by the compiler](decisions/crates.md)
- [17. The collector in ten parts, proven by recorded days](decisions/collector.md)
- [18. One description per setting](decisions/settings-table.md)
- [19. One definition of counted time](decisions/counted-time.md)
- [20. Types are generated, rights are per window](decisions/types.md)
- [21. The list that only gets shorter](decisions/ratchet.md)
- [22. Modules that can be switched off](decisions/modules.md)
- [23. A category per activity](decisions/activities.md)

# Planned

- [What is planned](guide/planned/overview.md)
- [UI modules and the dashboard as a grid](guide/planned/dashboard-grid.md)
- [Privacy: rules and levels](guide/planned/privacy.md)
- [Privacy: PIN and quick hiding](guide/planned/privacy-pin.md)
- [Privacy: incognito, Firefox and private mode](guide/planned/privacy-more.md)
- [Categories](guide/planned/categories.md)
- [Categories: decisions](guide/planned/categories-options.md)
- [Timeline](guide/planned/timeline.md)
- [Intermediate and full Detailed](guide/planned/detailed.md)
- [Weekly report](guide/planned/weekly-report.md)
- [Overlay widget D and the tray widget](guide/planned/overlay-widgets.md)
- [Trust synthetic input](guide/planned/trust-input.md)
- [Polish](guide/planned/polish.md)
- [After the MVP](guide/planned/after-mvp.md)

# Glossary

- [Words of tracking](guide/glossary/tracking.md)
- [Words of the code](guide/glossary/code.md)
