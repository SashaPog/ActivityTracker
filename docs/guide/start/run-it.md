# Run it on your PC

```admonish abstract title="In short"
- You need Windows, Rust, Node and pnpm.
- `pnpm install` once, then `pnpm tauri dev`, both in the folder `app/`.
- This starts the **dev** version. It has its own data and never touches the app you use daily.
- `pnpm check:all` tells you whether everything still works.
```

## What you need

| Tool | For |
| --- | --- |
| Windows 10 or 11 | The app only runs there |
| [Rust](https://rustup.rs), 1.92 or newer | The app itself. Its installer also asks for Microsoft's C++ build tools |
| [Node](https://nodejs.org) and [pnpm](https://pnpm.io) | The user interface and all scripts |

WebView2, which shows the windows, is part of Windows 11 and of most Windows 10 PCs.

## Start it

1. Open a terminal in the project folder and go to `app/`:

   ```text
   cd app
   ```

2. Get the packages. Only needed once, and after they change:

   ```text
   pnpm install
   ```

3. Start the app:

   ```text
   pnpm tauri dev
   ```

The first start compiles a few hundred packages and takes minutes. Later ones take seconds. The window says **Activity Tracker DEV**, and the tray icon is orange.

## Two flavours

| | prod | dev |
| --- | --- | --- |
| What it is | The installed app | What `pnpm tauri dev` starts |
| Data folder in `%LOCALAPPDATA%` | `com.activitytracker.app` | `com.activitytracker.app.dev` |
| Tray icon | Normal | Orange |

Both can run at the same time.

```admonish warning title="Watch out"
A debug build that would open the prod data refuses to start. If you see that message, you started the program directly instead of with `pnpm tauri dev`.
```

## See sites from your browser

1. Run `pnpm ext:dev`. It writes the folder `browser-extension-dev/`.
2. Open `chrome://extensions` and switch on *Developer mode*.
3. Choose *Load unpacked* and pick that folder.

## Check your changes

```text
pnpm check:fast    # a few seconds
pnpm check:all     # everything; must pass before a task is done
```

## Read this guide as a site

```text
pnpm docs:serve    # live preview, the address is in the output
pnpm docs:build    # builds it once and checks all links
```

The first run compiles the tools for it, which takes a few minutes.

## Read next

- [Where to find what](folders.md)
- [Reading Rust: values](rust-values.md)
