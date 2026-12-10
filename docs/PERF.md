# Performance measurements

Budget (SPEC §10): < 50 MB RAM with the dashboard closed, near-zero CPU.
Memory is the private working set (Task Manager's "Memory" column) of the
app process and every WebView2 process under it.

## Overlay (task 3.11, 2026-12-10)

Dev build (`pnpm tauri dev`, debug Rust, Vite dev server), Windows 11, two
monitors, 12 logical cores. Overlay with all items, 85 % opacity.

| Case | Processes | RAM |
| --- | --- | --- |
| Dashboard closed, overlay hidden | app only, no WebView2 | 6 MB |
| Dashboard closed, overlay shown | app + WebView2 (browser 25, GPU 19, utilities 10, renderer 33) | 98 MB |
| Dashboard open, overlay hidden | app + WebView2 with one renderer | 152 MB |
| Dashboard open, overlay shown | app + WebView2 with two renderers (the overlay's is ~28–31 MB) | 174–180 MB |

- **CPU, overlay shown, dashboard closed:** 281 ms over 30 s for the whole
  tree, 0.08 % of the machine.
- **Hidden means gone:** hiding (hotkey, auto-hide, switch off) destroys the
  window; with the dashboard closed no WebView2 process is left.
- **Decision (owner, after 3.11):** the WebView overlay stays. The 50 MB
  budget is for the app with the dashboard and the overlay closed; the
  overlay is opt-in and costs nothing hidden. A native Win32 window stays a
  fallback idea for later.

### Release build (2026-12-10)

`pnpm tauri build --config src-tauri/tauri.dev.conf.json --no-bundle`
(optimized, dev identifier so it uses the dev data), started with
`--minimized`: dashboard closed, overlay shown over a normal app.

| Case | Processes | RAM |
| --- | --- | --- |
| Overlay shown | app 7 + WebView2 (browser 25, GPU 18, utilities 9, renderer 17) | 78 MB |
| Overlay hidden | app only | ~6 MB |

- **CPU, overlay shown:** 828 ms over 60 s for the whole tree, about 1.4 %
  of one core (0.11 % of the machine): mostly the WebView repainting once a
  second.
- **Over a game session:** not measured yet (needs a game run by the owner):
  run a borderless game for ~30 min with the overlay shown and record RAM and
  CPU here, with the app's tree measured as above.
