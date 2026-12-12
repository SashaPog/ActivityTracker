# tracker-core

The library with all logic: model, collector, db, stats, overlay, browser protocol, Win32 code. Modules and who uses whom: `docs/ARCHITECTURE.md` §3.

- **Win32 code only in `src/platform/windows/`,** behind `cfg(windows)`. The collector, state machine, privacy, categories and stats take plain structs and a `Clock`.
- **No new dependency cycles** between modules, and nothing new that reads another module's private state (AUDIT A2, D2).
- **`Collector` doesn't grow.** A new signal or rule is its own module with its own state and tests (AUDIT D1).
- **No `unwrap`, `expect`, `panic!` or direct indexing** outside tests and startup: a panic ends tracking. Errors use `thiserror`.
- Every `unsafe` block has a `// SAFETY:` comment.
- **DB:** schema changes only as a new numbered migration; never edit an applied one. Times are UTC epoch ms. A query over a range must not read the whole history: check with `pnpm db:measure`.
- **The sampler tick stays cheap** (~1 ms): cache per pid, no notable allocations. Budget: < 50 MB RAM with the dashboard closed, near-zero CPU.
- **Tests:** `FakeClock` and in-memory SQLite, no real waiting. A large test module goes in its own `tests.rs`, which counts as test code.
- Log ids and lengths, never titles, URLs or patterns.
