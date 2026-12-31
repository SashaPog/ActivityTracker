# Hourprint

[Українською](README.uk.md) · [Privacy](PRIVACY.md) · [What changed](CHANGELOG.md)

See where your time at the PC goes: which apps, sites and games you were really in, and when you only watched or walked away. For Windows 10 (1903 or later) and Windows 11.

**Everything stays on your PC.** No account, no cloud, no statistics sent to anyone.

![The dashboard, with made-up data](docs/img/dashboard.png)

## What it does

- Counts the time of the window **in front**, not of everything that is open.
- Tells apart **Active** (you type or use the mouse or a gamepad), **Passive** (a video or a call, hands off) and **AFK** (left open, nobody there).
- With the browser extension: time per site and page, not only "Chrome".
- A timeline of the day, categories, a weekly report, a small overlay over games.
- Privacy rules: a site, an app or a word in a title can be hidden, renamed or never recorded.

## Install

1. Run `Hourprint_<version>_x64-setup.exe`. It needs no administrator rights. If Windows asks for an administrator password, stop: that is not our installer.
2. **Windows may show "Windows protected your PC".** The app is not signed yet (a certificate costs money every year), so Windows does not know it. If you got the file from someone you trust, click **More info**, then **Run anyway**.
3. The app opens its window. Closed, it goes on in the tray, beside the clock. It starts with Windows; you can turn that off in Settings → General.

If your PC has no Microsoft WebView2 (some Windows 10 PCs), the installer downloads it from Microsoft. This is the only time anything uses the internet.

## Add the browser extension

Without it the app works, but a browser counts as one app. For Chrome, Edge, Brave, Vivaldi and Opera:

1. Open Settings → Tracking in the app. It shows the path of a folder; copy it.
2. In the browser open `chrome://extensions` (in Edge `edge://extensions`) and turn on **Developer mode**.
3. Click **Load unpacked** and choose that folder.
4. In a few seconds Settings → Tracking says **Connected**.

The browser warns that the extension can read data on all websites. It uses that to see which site is in front and whether a video plays; the text of pages is never read. Do this in each browser profile you use.

## Update

Run the new installer over the old version. Your data stays, and a copy of the database is made first. Then open the extensions page of the browser and click reload (↻) on Hourprint.

Up to 0.7.0 the app was called Activity Tracker, and the folder of the extension has moved with the name. After an update from such a version reload does not work: remove "Activity Tracker" on the extensions page and add the extension again, as above.

## Uninstall

Windows Settings → Apps → Hourprint → Uninstall. Your data is kept unless you tick **Delete the application data**. With the tick, everything recorded is gone for good. Remove the extension on the browser's extensions page.

## Questions

- **Does it record what I type?** No. It sees only that a key was pressed, never which one.
- **Does it take screenshots?** No.
- **Where is my data?** In `%LOCALAPPDATA%\com.hourprint.app\`. Paste that into the address bar of Explorer.
- **How do I stop it for a while?** Right-click the icon in the tray → Pause, or Private mode.
- **An antivirus complains.** It may not know the program, as it is new and not signed. Please [tell us](https://github.com/SashaPog/ActivityTracker/issues) which antivirus and what it said.

## For developers

Rust, Tauri 2, React. Start with [the guide](docs/index.md) and [the specification](docs/SPEC.md). License: [MIT](LICENSE).
