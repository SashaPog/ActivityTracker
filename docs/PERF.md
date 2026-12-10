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
- **Over budget while shown:** with the dashboard closed the overlay alone
  costs about 92 MB, almost all of it WebView2's fixed processes (browser,
  GPU, utilities); the overlay page itself is ~33 MB. Next to the dashboard
  it adds only its renderer (~22–30 MB). SPEC §9.10 names the fallback: a
  native layered Win32 window that draws the few lines itself (no WebView).
  Owner decision pending; to be re-measured on a release build over a game
  session.
