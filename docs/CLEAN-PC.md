# Check on a clean PC

The check of task P.4 on a PC that never had the app, run by Claude Code on that PC. It needs a release that is ready, and a Windows with **UAC on**, where programs start without administrator rights (the owner's usual account there is enough, owner, Dec 31): on the owner's PC the app has always run as administrator, so nobody has seen it run as others will.

## Prepare (owner)

1. On the main PC, copy the kit folder `releases/clean-pc/` to a USB stick: installers, the README files, this page.
2. On the laptop, in the usual account, copy the kit to `Documents\clean-pc`.
3. Open PowerShell from the Start menu (**not** as administrator) and run `irm https://claude.ai/install.ps1 | iex`. Git is not needed.
4. Close it, open it again, then: `cd $HOME\Documents\clean-pc` and `claude`. Sign in.
5. Write: "Read CLEAN-PC.md and do the check".

## The check (Claude on that PC)

Reply to the owner in Ukrainian, in simple words. Install nothing but the kit. This is the owner's own account: touch nothing of theirs but the app, its data and its keys; never ask for or type an administrator's password. Take screenshots of the app's own window only. Write each result into `RESULTS.md` in the kit: passed, failed (with the log's lines) or not checked, never a guess. No window titles or addresses in it.

Data folder: `%LOCALAPPDATA%\com.hourprint.app\` (`tracker.db`, `logs\`, `backups\`). Program: `%LOCALAPPDATA%\Hourprint\`.

1. **The PC:** Windows version (`winver`; 1903 or later), `EnableLUA` is 1 (if it is 0, stop and tell the owner: then this PC shows no more than the main one), PowerShell runs not elevated, whether the account is in Administrators (write it down), no Hourprint or Activity Tracker and no data folder of them is there yet (if there is, stop and ask: the check deletes it), whether WebView2 was there, which antivirus runs.
2. **SmartScreen:** the owner double-clicks the installer in Explorer. What is shown, and do the README's words match the buttons? A file from a USB stick may show nothing; then mark it "not shown" and try a copy downloaded in a browser, if there is one.
3. **Install:** no request for administrator rights. The app starts, its process is not elevated, the log has no `WARN` or `ERROR`, the Run key and the native host keys are in HKCU.
4. **First run:** every screen and every page of Settings with an empty database: nothing broken, no error text; the light theme too.
5. **Tracking:** a few minutes in two programs; the rows in `segments` match. Hands off until AFK. A video with sound, hands off: Passive. Pause and resume.
6. **Extension:** follow only the README, in Edge or Chrome. Connected; a site gets its name.
7. **Autostart:** the owner signs out and in: the app is in the tray, no window opens. The session of Claude ends with it; start it again with `claude --continue`.
8. **A program run as administrator** (the owner confirms the Windows prompt): type for 4 minutes in PowerShell run as administrator. The time stays Active, and the program has its name.
9. **Upgrade:** quit, uninstall with "Delete the application data", install the oldest version of the kit, record 5 minutes, then the new one over it. Old rows unchanged, a file in `backups\`, "Start with Windows" as it was. Up to 0.7.0 the app was called Activity Tracker: only Hourprint is left in the list of apps, the Start menu, the Run key and `%LOCALAPPDATA%` (no `com.activitytracker.app` folder, once the browser was closed and the app started again). Do it once from 0.3.0 and once from 0.7.0, with the old app running.
10. **Uninstall without the tick:** the data stays. **With the tick,** with the browser open: no data folder, no program folder, no Run value, no `com.hourprint.host` or `com.activitytracker.host` key in HKCU.
11. **Antivirus:** nothing was reported in any step. If something is, write down the name, the file and the step, and ask the owner: only the owner allows a file, never Claude (Microsoft on VirusTotal took 0.8.0 for `Wacatac.B!ml`).

## Short check of 0.8.1

After the full check of 0.8.0 (Dec 31) only this is left. The same rules; the results go into `RESULTS-0.8.1.md`.

1. Install 0.8.0, record a few minutes, then install 0.8.1 over it with the app running. Old rows unchanged, a file in `backups\`, "Start with Windows" still on, no `WARN` or `ERROR` in the log.
2. Uninstall **without** the tick: the Run value is gone, the data stays, with an empty file `autostart-on` in the data folder. Install 0.8.1 again: "Start with Windows" is on, the file is gone.
3. Turn "Start with Windows" off, uninstall without the tick, install again: it stays off.
4. Dashboard, "Show seconds" off, total over a minute: a state of less than a minute shows its seconds, not "0 s".
5. Uninstall with the tick: no data folder is left.

At the end the owner brings the results back; the results go into `docs/RELEASE.md`.
