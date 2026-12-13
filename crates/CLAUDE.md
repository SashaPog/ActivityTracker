# crates

The libraries with all logic. What each holds and may use: `docs/ARCHITECTURE.md` §2, `docs/TARGET-ARCHITECTURE.md` §5.

- **The walls are the manifests.** A new dependency between our crates needs the owner's OK. The engine knows no Win32 and no statistics; `native-host` uses only `tracker-browser`.
- **Win32 and `unsafe` only in `tracker-win`;** the other crates forbid `unsafe`. What a value means is decided in `tracker-signals` or the engine, from plain structs and a `Clock`.
- **Nothing new that reads another module's private state** (AUDIT D2).
- **`Collector` doesn't grow.** It only orders the calls of its parts. What a module knows about a sample comes from a `Stage` that the shell passes in, with its own state and tests; the engine names no module.
- **Names reach the database only through the privacy gate** (`gate::clear` → `Dictionary`).
- **No `unwrap`, `expect`, `panic!` or direct indexing** outside tests and startup: a panic ends tracking. Errors use `thiserror`.
- Every `unsafe` block has a `// SAFETY:` comment.
- **DB:** schema changes only as a new numbered migration; never edit an applied one. Times are UTC epoch ms. A query over a range must not read the whole history: check with `pnpm db:measure`.
- **The sampler tick stays cheap** (~1 ms): cache per pid, no notable allocations. Budget: < 50 MB RAM with the dashboard closed, near-zero CPU.
- **Tests:** `FakeClock` and in-memory SQLite, no real waiting. A large test module goes in its own `tests.rs`, which counts as test code. Helpers for several crates: `tracker_base::test_support`.
- Log ids and lengths, never titles, URLs or patterns.
